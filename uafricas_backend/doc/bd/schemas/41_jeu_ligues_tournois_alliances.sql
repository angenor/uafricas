-- ════════════════════════════════════════════════════════════════════════════
-- AFRICANS-WORLD — Jeu : ligues, séries, tournois et Bataille des alliances
-- ════════════════════════════════════════════════════════════════════════════
-- Feature 017. Additive ; suppose 37 (jeu), 38 (concours) et 40 (fil).
-- Idempotente. Aucune tâche de fond : semaines, tours et manches se résolvent
-- à la lecture (services jeu_ligue, jeu_tournoi, jeu_alliance).
-- ════════════════════════════════════════════════════════════════════════════

BEGIN;

-- ── 1. LIGUES ───────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.division (
    code     VARCHAR(20)  PRIMARY KEY,
    libelle  VARCHAR(40)  NOT NULL,
    rang     SMALLINT     NOT NULL UNIQUE CHECK (rang >= 1)
);

INSERT INTO jeu.division (code, libelle, rang) VALUES
    ('baobab', 'Baobab', 1),
    ('niger', 'Niger', 2),
    ('zambeze', 'Zambèze', 3),
    ('sahara', 'Sahara', 4),
    ('kilimandjaro', 'Kilimandjaro', 5)
ON CONFLICT (code) DO NOTHING;

CREATE TABLE IF NOT EXISTS jeu.ligue (
    id             UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    semaine        DATE         NOT NULL,
    division_rang  SMALLINT     NOT NULL REFERENCES jeu.division(rang),
    numero         INT          NOT NULL,
    created_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),

    CONSTRAINT ck_ligue_lundi  CHECK (EXTRACT(ISODOW FROM semaine) = 1),
    CONSTRAINT uq_ligue_numero UNIQUE (semaine, division_rang, numero)
);

CREATE TABLE IF NOT EXISTS jeu.membre_ligue (
    ligue_id        UUID         NOT NULL REFERENCES jeu.ligue(id) ON DELETE CASCADE,
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    semaine         DATE         NOT NULL,
    division_rang   SMALLINT     NOT NULL,
    -- Figé au placement SUIVANT (research R2) : l'affichage de la semaine
    -- passée relit toujours la même valeur.
    resultat        VARCHAR(10),
    place_at        TIMESTAMPTZ  NOT NULL DEFAULT NOW(),

    PRIMARY KEY (ligue_id, utilisateur_id),
    CONSTRAINT uq_membre_ligue_semaine UNIQUE (utilisateur_id, semaine),
    CONSTRAINT ck_membre_ligue_resultat CHECK (resultat IS NULL OR resultat IN ('montee', 'maintien', 'descente'))
);

CREATE INDEX IF NOT EXISTS idx_membre_ligue_ligue ON jeu.membre_ligue (ligue_id);
CREATE INDEX IF NOT EXISTS idx_membre_ligue_utilisateur ON jeu.membre_ligue (utilisateur_id, semaine DESC);

-- ── 2. SÉRIE D'ACTIVITÉ ─────────────────────────────────────────────────────
-- Distincte de `serie_jours` (défis du jour, badge « Assidu »).
ALTER TABLE jeu.joueur ADD COLUMN IF NOT EXISTS serie_activite        SMALLINT NOT NULL DEFAULT 0;
ALTER TABLE jeu.joueur ADD COLUMN IF NOT EXISTS serie_activite_max    SMALLINT NOT NULL DEFAULT 0;
ALTER TABLE jeu.joueur ADD COLUMN IF NOT EXISTS gels                  SMALLINT NOT NULL DEFAULT 0;
ALTER TABLE jeu.joueur ADD COLUMN IF NOT EXISTS dernier_jour_activite DATE;
DO $$ BEGIN
    ALTER TABLE jeu.joueur ADD CONSTRAINT ck_joueur_gels CHECK (gels BETWEEN 0 AND 2);
EXCEPTION WHEN duplicate_object THEN NULL;
END $$;

-- Note une activité du jour (research R4). Atomique : la ligne du joueur est
-- verrouillée, deux activités simultanées ne comptent le jour qu'une fois.
-- Un gel gagné tous les 7 jours de série, deux au plus ; N jours manqués
-- consomment N gels si la réserve suffit, sinon la série repart à 1.
CREATE OR REPLACE FUNCTION jeu.noter_activite(p_uid UUID) RETURNS VOID
LANGUAGE plpgsql AS $$
DECLARE
    v_jour  DATE := (NOW() AT TIME ZONE 'UTC')::date;
    v_serie SMALLINT;
    v_gels  SMALLINT;
    v_der   DATE;
    v_ecart INT;
BEGIN
    INSERT INTO jeu.joueur (utilisateur_id) VALUES (p_uid) ON CONFLICT DO NOTHING;
    SELECT serie_activite, gels, dernier_jour_activite INTO v_serie, v_gels, v_der
      FROM jeu.joueur WHERE utilisateur_id = p_uid FOR UPDATE;

    IF v_der IS NOT NULL AND v_der >= v_jour THEN
        RETURN;
    END IF;

    v_ecart := CASE WHEN v_der IS NULL THEN NULL ELSE v_jour - v_der END;
    IF v_ecart IS NULL THEN
        v_serie := 1;
    ELSIF v_ecart = 1 OR v_gels >= v_ecart - 1 THEN
        IF v_ecart > 1 THEN
            v_gels := v_gels - (v_ecart - 1);
        END IF;
        v_serie := v_serie + 1;
        IF v_serie % 7 = 0 THEN
            v_gels := LEAST(v_gels + 1, 2);
        END IF;
    ELSE
        v_serie := 1;
    END IF;

    UPDATE jeu.joueur
       SET serie_activite = v_serie,
           serie_activite_max = GREATEST(serie_activite_max, v_serie),
           gels = v_gels,
           dernier_jour_activite = v_jour,
           updated_at = NOW()
     WHERE utilisateur_id = p_uid;
END $$;

-- ── 3. TOURNOIS : mode du concours ──────────────────────────────────────────
ALTER TABLE jeu.concours ADD COLUMN IF NOT EXISTS mode              VARCHAR(10) NOT NULL DEFAULT 'aveugle';
ALTER TABLE jeu.concours ADD COLUMN IF NOT EXISTS taille_tableau    SMALLINT;
ALTER TABLE jeu.concours ADD COLUMN IF NOT EXISTS duree_tour_heures SMALLINT;
ALTER TABLE jeu.concours ADD COLUMN IF NOT EXISTS qualification     BOOLEAN;
ALTER TABLE jeu.concours ADD COLUMN IF NOT EXISTS tableau_debut_at  TIMESTAMPTZ;
ALTER TABLE jeu.concours ADD COLUMN IF NOT EXISTS tableau_fin_at    TIMESTAMPTZ;
DO $$ BEGIN
    ALTER TABLE jeu.concours ADD CONSTRAINT ck_concours_mode CHECK (mode IN ('aveugle', 'tournoi'));
EXCEPTION WHEN duplicate_object THEN NULL;
END $$;
DO $$ BEGIN
    ALTER TABLE jeu.concours ADD CONSTRAINT ck_concours_tableau CHECK (
        (mode = 'tournoi') = (taille_tableau IS NOT NULL)
        AND (mode = 'tournoi') = (duree_tour_heures IS NOT NULL)
        AND (taille_tableau IS NULL OR taille_tableau IN (8, 16, 32))
        AND (duree_tour_heures IS NULL OR duree_tour_heures BETWEEN 12 AND 72));
EXCEPTION WHEN duplicate_object THEN NULL;
END $$;

CREATE TABLE IF NOT EXISTS jeu.match_tournoi (
    id            UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    concours_id   UUID         NOT NULL REFERENCES jeu.concours(id) ON DELETE CASCADE,
    tour          SMALLINT     NOT NULL CHECK (tour BETWEEN 1 AND 5),
    position      SMALLINT     NOT NULL,
    a_id          UUID         REFERENCES jeu.participation(id) ON DELETE CASCADE,
    b_id          UUID         REFERENCES jeu.participation(id) ON DELETE CASCADE,
    seed_a        SMALLINT,
    seed_b        SMALLINT,
    ouvert_at     TIMESTAMPTZ,
    echeance_at   TIMESTAMPTZ,
    voix_a        INT          NOT NULL DEFAULT 0,
    voix_b        INT          NOT NULL DEFAULT 0,
    vainqueur_id  UUID         REFERENCES jeu.participation(id) ON DELETE SET NULL,
    close_at      TIMESTAMPTZ,

    CONSTRAINT uq_match_place      UNIQUE (concours_id, tour, position),
    CONSTRAINT ck_match_adversaires CHECK (a_id IS NULL OR b_id IS NULL OR a_id <> b_id)
);

CREATE INDEX IF NOT EXISTS idx_match_concours_tour ON jeu.match_tournoi (concours_id, tour);
CREATE INDEX IF NOT EXISTS idx_match_ouvert
    ON jeu.match_tournoi (concours_id) WHERE close_at IS NULL AND ouvert_at IS NOT NULL;

CREATE TABLE IF NOT EXISTS jeu.voix_match (
    match_id        UUID         NOT NULL REFERENCES jeu.match_tournoi(id) ON DELETE CASCADE,
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    choix_id        UUID         NOT NULL REFERENCES jeu.participation(id) ON DELETE CASCADE,
    comptee         BOOLEAN      NOT NULL,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (match_id, utilisateur_id)
);

-- ── 4. BATAILLE DES ALLIANCES ───────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.alliance (
    id           UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    peuple_a     VARCHAR(80)   NOT NULL,
    peuple_b     VARCHAR(80)   NOT NULL,
    description  TEXT          NOT NULL,
    pays         VARCHAR(200),
    cree_par     UUID          REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    created_at   TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    updated_at   TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    deleted_at   TIMESTAMPTZ,

    CONSTRAINT ck_alliance_peuples CHECK (btrim(peuple_a) <> '' AND btrim(peuple_b) <> ''
                                          AND lower(btrim(peuple_a)) <> lower(btrim(peuple_b))),
    CONSTRAINT ck_alliance_description CHECK (btrim(description) <> '')
);

CREATE TABLE IF NOT EXISTS jeu.joute (
    id                   UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    alliance_id          UUID          NOT NULL REFERENCES jeu.alliance(id),
    titre                VARCHAR(120)  NOT NULL,
    ouverture_at         TIMESTAMPTZ   NOT NULL,
    duree_manche_heures  SMALLINT      NOT NULL DEFAULT 24,
    etat                 VARCHAR(10)   NOT NULL DEFAULT 'brouillon',
    vainqueur            CHAR(1),
    close_at             TIMESTAMPTZ,
    cree_par             UUID          REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    created_at           TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    updated_at           TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    deleted_at           TIMESTAMPTZ,

    CONSTRAINT ck_joute_titre     CHECK (btrim(titre) <> ''),
    CONSTRAINT ck_joute_duree     CHECK (duree_manche_heures BETWEEN 12 AND 72),
    CONSTRAINT ck_joute_etat      CHECK (etat IN ('brouillon', 'publiee', 'annulee')),
    CONSTRAINT ck_joute_vainqueur CHECK (vainqueur IS NULL OR vainqueur IN ('a', 'b'))
);

CREATE INDEX IF NOT EXISTS idx_joute_etat ON jeu.joute (etat, ouverture_at) WHERE deleted_at IS NULL;

CREATE TABLE IF NOT EXISTS jeu.manche_joute (
    id                    UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    joute_id              UUID         NOT NULL REFERENCES jeu.joute(id) ON DELETE CASCADE,
    numero                SMALLINT     NOT NULL CHECK (numero BETWEEN 1 AND 3),
    defi                  TEXT         NOT NULL CHECK (btrim(defi) <> ''),
    close_at              TIMESTAMPTZ,
    issue                 VARCHAR(8),
    replique_gagnante_id  UUID,

    CONSTRAINT uq_manche_joute_numero UNIQUE (joute_id, numero),
    CONSTRAINT ck_manche_joute_issue  CHECK (issue IS NULL OR issue IN ('a', 'b', 'egalite', 'nulle')),
    CONSTRAINT ck_manche_joute_close  CHECK ((close_at IS NULL) = (issue IS NULL))
);

CREATE TABLE IF NOT EXISTS jeu.camp_joute (
    joute_id        UUID         NOT NULL REFERENCES jeu.joute(id) ON DELETE CASCADE,
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    camp            CHAR(1)      NOT NULL CHECK (camp IN ('a', 'b')),
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (joute_id, utilisateur_id)
);

CREATE TABLE IF NOT EXISTS jeu.replique (
    id                   UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    manche_id            UUID          NOT NULL REFERENCES jeu.manche_joute(id) ON DELETE CASCADE,
    auteur_id            UUID          NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    camp                 CHAR(1)       NOT NULL CHECK (camp IN ('a', 'b')),
    texte                VARCHAR(280)  NOT NULL CHECK (btrim(texte) <> ''),
    audio_url            VARCHAR(500),
    etat                 VARCHAR(10)   NOT NULL DEFAULT 'en_attente',
    motif_rejet          TEXT,
    modere_par           UUID          REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    modere_at            TIMESTAMPTZ,
    voix                 INT           NOT NULL DEFAULT 0,
    nombre_signalements  INT           NOT NULL DEFAULT 0,
    codimoi_id           UUID,
    created_at           TIMESTAMPTZ   NOT NULL DEFAULT NOW(),

    CONSTRAINT ck_replique_etat  CHECK (etat IN ('en_attente', 'publiee', 'rejetee', 'suspendue')),
    CONSTRAINT ck_replique_rejet CHECK (etat <> 'rejetee' OR btrim(COALESCE(motif_rejet, '')) <> '')
);

-- Une réplique en attente ou publiée par membre et par manche (FR-033) ; une
-- réplique rejetée libère la place (FR-034).
CREATE UNIQUE INDEX IF NOT EXISTS uq_replique_active
    ON jeu.replique (manche_id, auteur_id) WHERE etat IN ('en_attente', 'publiee');
CREATE INDEX IF NOT EXISTS idx_replique_manche ON jeu.replique (manche_id, etat);
CREATE INDEX IF NOT EXISTS idx_replique_attente ON jeu.replique (created_at) WHERE etat = 'en_attente';

DO $$ BEGIN
    ALTER TABLE jeu.manche_joute ADD CONSTRAINT fk_manche_joute_gagnante
        FOREIGN KEY (replique_gagnante_id) REFERENCES jeu.replique(id) ON DELETE SET NULL;
EXCEPTION WHEN duplicate_object THEN NULL;
END $$;

CREATE TABLE IF NOT EXISTS jeu.voix_replique (
    manche_id       UUID         NOT NULL REFERENCES jeu.manche_joute(id) ON DELETE CASCADE,
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    replique_id     UUID         NOT NULL REFERENCES jeu.replique(id) ON DELETE CASCADE,
    comptee         BOOLEAN      NOT NULL,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (manche_id, utilisateur_id)
);

CREATE TABLE IF NOT EXISTS jeu.signalement_replique (
    replique_id     UUID         NOT NULL REFERENCES jeu.replique(id) ON DELETE CASCADE,
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    motif           VARCHAR(30),
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (replique_id, utilisateur_id)
);

-- ── 5. DISTINCTIONS (règles à 0 point : H2) ─────────────────────────────────
INSERT INTO engagement.regle_points
    (type_action, libelle, points, reputation_delta, plafond_journalier,
     plafond_mensuel, seuil_declencheur, categorie_id, actif)
SELECT v.type_action, v.libelle, 0, v.reputation_delta, NULL, NULL, NULL,
       (SELECT id FROM engagement.categorie_points WHERE code = 'jeux'), TRUE
  FROM (VALUES
    ('jeu_division_kilimandjaro', 'Division Kilimandjaro atteinte', 2),
    ('jeu_griot_semaine',         'Griot de la semaine',            3)
  ) AS v(type_action, libelle, reputation_delta)
ON CONFLICT (type_action) DO NOTHING;

INSERT INTO engagement.badge
    (code, libelle, description, couleur, icone, ordre, manuel,
     type_condition, parametre_action, seuil)
SELECT v.code, v.libelle, v.description, v.couleur, v.icone, v.ordre, FALSE,
       'actions_comptees'::engagement.type_condition_badge, v.parametre_action, 1
  FROM (VALUES
    ('jeu_kilimandjaro', 'Sommet du Kilimandjaro', 'Avoir atteint la plus haute division des ligues.',
     'violet', 'mountain', 27, 'jeu_division_kilimandjaro'),
    ('jeu_griot', 'Griot', 'Avoir été Griot de la semaine dans la Bataille des alliances.',
     'chocolat', 'feather', 28, 'jeu_griot_semaine')
  ) AS v(code, libelle, description, couleur, icone, ordre, parametre_action)
ON CONFLICT (code) DO NOTHING;

COMMIT;
