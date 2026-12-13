-- ════════════════════════════════════════════════════════════════════════════
-- AFRICANS-WORLD — Jeu : le jeu entre dans le fil d'actualité (feature 016)
-- ════════════════════════════════════════════════════════════════════════════
-- Additive. Suppose 37_jeu.sql (et 38 pour les cartes de podium, lues seulement).
-- Idempotente : IF NOT EXISTS partout, contraintes ajoutées sous garde.
--
-- 1. Batailles photo « Qui l'emporte ? » : bataille → photos (la file) →
--    manches (tenant contre challenger) → voix.
-- 2. « Vrai ou fake ? » : une réponse isolée du fil est une PARTIE d'une seule
--    épreuve, de cadre 'fil' (research R9) : correction, gain, idempotence et
--    exclusion des parties futures sont repris tels quels.
--
-- Aucune tâche de fond : le cycle des manches est résolu à la lecture
-- (`services::jeu_bataille::resoudre_bataille`), sous verrou de la ligne
-- `jeu.bataille`. L'index unique partiel « une manche ouverte par bataille »
-- en est la ceinture.
-- ════════════════════════════════════════════════════════════════════════════

BEGIN;

-- ── 1. BATAILLE ─────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.bataille (
    id                   UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    titre                VARCHAR(120) NOT NULL,
    question             VARCHAR(160) NOT NULL,
    duree_manche_heures  SMALLINT     NOT NULL DEFAULT 24,
    projet_servi         SMALLINT,
    etat                 VARCHAR(10)  NOT NULL DEFAULT 'brouillon',
    champion_id          UUID,                        -- FK posée après photo_bataille
    terminee_at          TIMESTAMPTZ,
    cree_par             UUID         NOT NULL REFERENCES iam.utilisateur(id),
    created_at           TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at           TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    deleted_at           TIMESTAMPTZ,

    CONSTRAINT ck_bataille_titre     CHECK (btrim(titre) <> ''),
    CONSTRAINT ck_bataille_question  CHECK (btrim(question) <> ''),
    CONSTRAINT ck_bataille_duree     CHECK (duree_manche_heures BETWEEN 6 AND 72),
    CONSTRAINT ck_bataille_projet    CHECK (projet_servi IS NULL OR projet_servi BETWEEN 1 AND 10),
    CONSTRAINT ck_bataille_etat      CHECK (etat IN ('brouillon', 'publiee', 'suspendue', 'terminee')),
    CONSTRAINT ck_bataille_terminee  CHECK ((etat = 'terminee') = (terminee_at IS NOT NULL))
);

CREATE INDEX IF NOT EXISTS idx_bataille_etat ON jeu.bataille (etat) WHERE deleted_at IS NULL;

-- ── 2. PHOTO_BATAILLE — la file, propriétaire de ses fichiers (R8) ─────────
CREATE TABLE IF NOT EXISTS jeu.photo_bataille (
    id               UUID             PRIMARY KEY DEFAULT uuid_generate_v4(),
    bataille_id      UUID             NOT NULL REFERENCES jeu.bataille(id) ON DELETE CASCADE,
    libelle          VARCHAR(80)      NOT NULL,
    -- Fiche d'origine (LIÉE, pas copiée) : sa visibilité dans `jeu.v_source`
    -- dit si la photo reste présentable (FR-014). NULL = photo déposée.
    type_source      VARCHAR(30),
    source_id        UUID,
    image_url        VARCHAR(500)     NOT NULL,
    vignette_url     VARCHAR(500)     NOT NULL,
    rang             INT              NOT NULL,
    a_concouru       BOOLEAN          NOT NULL DEFAULT FALSE,
    elo              DOUBLE PRECISION NOT NULL DEFAULT 1000,
    manches_jouees   INT              NOT NULL DEFAULT 0,
    manches_gagnees  INT              NOT NULL DEFAULT 0,
    serie            INT              NOT NULL DEFAULT 0,
    retiree_at       TIMESTAMPTZ,
    created_at       TIMESTAMPTZ      NOT NULL DEFAULT NOW(),

    CONSTRAINT ck_photo_bataille_libelle CHECK (btrim(libelle) <> ''),
    CONSTRAINT ck_photo_bataille_source_type CHECK (
        type_source IS NULL OR type_source IN ('recette_culinaire', 'site_touristique', 'personnalite_connue')),
    CONSTRAINT ck_photo_bataille_source CHECK ((type_source IS NULL) = (source_id IS NULL))
);

-- Rang unique dans une bataille, vérifié en FIN de transaction : réordonner la
-- file échange des rangs, ce qu'une vérification ligne à ligne refuserait.
DO $$ BEGIN
    ALTER TABLE jeu.photo_bataille ADD CONSTRAINT uq_photo_bataille_rang
        UNIQUE (bataille_id, rang) DEFERRABLE INITIALLY DEFERRED;
EXCEPTION WHEN duplicate_object OR duplicate_table THEN NULL;
END $$;

DO $$ BEGIN
    ALTER TABLE jeu.bataille ADD CONSTRAINT fk_bataille_champion
        FOREIGN KEY (champion_id) REFERENCES jeu.photo_bataille(id) ON DELETE SET NULL;
EXCEPTION WHEN duplicate_object THEN NULL;
END $$;

-- ── 3. MANCHE_BATAILLE — tenant contre challenger ──────────────────────────
CREATE TABLE IF NOT EXISTS jeu.manche_bataille (
    id               UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    bataille_id      UUID         NOT NULL REFERENCES jeu.bataille(id) ON DELETE CASCADE,
    numero           INT          NOT NULL,
    tenant_id        UUID         NOT NULL REFERENCES jeu.photo_bataille(id) ON DELETE CASCADE,
    challenger_id    UUID         NOT NULL REFERENCES jeu.photo_bataille(id) ON DELETE CASCADE,
    ouverte_at       TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    echeance_at      TIMESTAMPTZ  NOT NULL,
    close_at         TIMESTAMPTZ,
    issue            VARCHAR(12),
    gagnant_id       UUID         REFERENCES jeu.photo_bataille(id) ON DELETE SET NULL,
    voix_tenant      INT          NOT NULL DEFAULT 0,
    voix_challenger  INT          NOT NULL DEFAULT 0,

    CONSTRAINT uq_manche_numero      UNIQUE (bataille_id, numero),
    CONSTRAINT ck_manche_adversaires CHECK (tenant_id <> challenger_id),
    CONSTRAINT ck_manche_issue       CHECK (issue IS NULL OR issue IN
                                            ('tenant', 'challenger', 'egalite', 'sans_voix', 'annulee')),
    CONSTRAINT ck_manche_close       CHECK ((close_at IS NULL) = (issue IS NULL))
);

-- Une seule manche ouverte par bataille (FR-005) : ceinture de la résolution.
CREATE UNIQUE INDEX IF NOT EXISTS uq_manche_ouverte
    ON jeu.manche_bataille (bataille_id) WHERE close_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_manche_close
    ON jeu.manche_bataille (close_at DESC) WHERE close_at IS NOT NULL;

-- ── 4. VOIX_BATAILLE ────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.voix_bataille (
    id              UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    manche_id       UUID         NOT NULL REFERENCES jeu.manche_bataille(id) ON DELETE CASCADE,
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    photo_id        UUID         NOT NULL REFERENCES jeu.photo_bataille(id) ON DELETE CASCADE,
    -- Compte créé après l'ouverture de la manche : voix enregistrée, jamais
    -- comptée, sans le dire au votant (R6).
    comptee         BOOLEAN      NOT NULL,
    -- Figé à l'écriture, comme jeu.gain (R7).
    pays_id         UUID         REFERENCES shared.pays(id) ON DELETE SET NULL,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),

    -- Le verrou d'idempotence du vote (FR-009, FR-029).
    CONSTRAINT uq_voix_bataille UNIQUE (manche_id, utilisateur_id)
);

CREATE INDEX IF NOT EXISTS idx_voix_bataille_photo
    ON jeu.voix_bataille (manche_id, photo_id) WHERE comptee;

-- ── 5. « Vrai ou fake ? » : le cadre 'fil' ──────────────────────────────────
ALTER TABLE jeu.partie DROP CONSTRAINT IF EXISTS ck_partie_cadre;
ALTER TABLE jeu.partie ADD CONSTRAINT ck_partie_cadre
    CHECK (cadre IN ('libre', 'entrainement', 'defi', 'duel', 'fil'));

-- Une réponse par épreuve et par membre depuis le fil.
CREATE UNIQUE INDEX IF NOT EXISTS uq_reponse_fil
    ON jeu.reponse (utilisateur_id, epreuve_id) WHERE cadre = 'fil';

COMMIT;
