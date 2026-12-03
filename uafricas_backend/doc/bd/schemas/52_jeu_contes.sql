-- ════════════════════════════════════════════════════════════════════════════
-- 52 — Contes du terroir, la veillée du griot (feature 027)
-- ════════════════════════════════════════════════════════════════════════════
-- Suppose 37, 38, 44, 46, 47 ; le numéro 51 est réservé à la feature 026.
-- Additive et idempotente.
--
-- Un conte est un récit d'une tradition, mis en scène en 5 à 8 scènes. Quatre
-- règles tiennent ce schéma :
--
-- 1. LA SOURCE D'ABORD : hors brouillon, une provenance incomplète est
--    INEXPRIMABLE (ck_conte_soumis, ck_conte_collecte, ck_conte_reecriture).
-- 2. LE CONTE NE CHANGE JAMAIS : un pari a une seule vraie suite (une colonne),
--    et rien ici ne permet d'embrancher le récit.
-- 3. DEUX SECRETS : la vraie suite d'un pari et la position d'un détail vivent
--    ici et ne sont servies qu'après le geste du joueur (research R4).
-- 4. LA RELECTURE PORTE SUR UN TEXTE : l'approbation mémorise l'empreinte du
--    contenu relu ; un conte n'est servable que si elle est toujours la bonne
--    (jeu.conte_servable, research R8). Une modification oubliée par l'API ne
--    peut donc jamais publier un texte non relu.
--
-- Rien de déduit n'est stocké : scène courante, carnet et nombre de contes
-- terminés se lisent dans les lectures.

BEGIN;

-- ── 1. Conte ─────────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.conte (
    id                        UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    slug                      VARCHAR(160) NOT NULL,
    titre                     VARCHAR(200) NOT NULL,
    accroche                  VARCHAR(300),
    duree_minutes             SMALLINT     NOT NULL DEFAULT 10,
    couverture_url            VARCHAR(500),
    vignette_url              VARCHAR(500),
    morale                    TEXT,
    -- Mauvaises réponses de la question « morale », écrites par l'auteur (R3).
    morales_leurres           TEXT[]       NOT NULL DEFAULT '{}',
    proverbe_id               UUID         REFERENCES culture.codimoi(id) ON DELETE SET NULL,
    -- Provenance
    peuple                    VARCHAR(160),
    langue                    VARCHAR(80),
    region                    VARCHAR(20),
    type_source               VARCHAR(16),
    references_sources        TEXT,
    auteur_reecriture         VARCHAR(200),
    conteur                   VARCHAR(200),
    collecteur                VARCHAR(200),
    date_collecte             DATE,
    consentement_atteste      BOOLEAN      NOT NULL DEFAULT FALSE,
    licence_texte             VARCHAR(16),
    contexte_recit            TEXT,
    formule_ouverture         VARCHAR(300),
    formule_ouverture_langue  VARCHAR(300),
    formule_cloture           VARCHAR(300),
    formule_cloture_langue    VARCHAR(300),
    -- Cycle
    etat                      VARCHAR(14)  NOT NULL DEFAULT 'brouillon',
    publie_at                 TIMESTAMPTZ,
    motif_retrait             VARCHAR(12),
    cree_par                  UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    created_at                TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at                TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    deleted_at                TIMESTAMPTZ,
    CONSTRAINT ck_conte_titre    CHECK (btrim(titre) <> ''),
    CONSTRAINT ck_conte_slug     CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
    CONSTRAINT ck_conte_duree    CHECK (duree_minutes BETWEEN 1 AND 60),
    CONSTRAINT ck_conte_region   CHECK (region IS NULL OR region IN ('ouest', 'centre', 'est', 'nord', 'australe')),
    CONSTRAINT ck_conte_source   CHECK (type_source IS NULL OR type_source IN ('collecte_orale', 'archive', 'reecriture')),
    CONSTRAINT ck_conte_licence  CHECK (licence_texte IS NULL OR licence_texte IN ('domaine_public', 'cc0', 'cc_by', 'cc_by_sa', 'cession')),
    CONSTRAINT ck_conte_etat     CHECK (etat IN ('brouillon', 'en_relecture', 'approuve', 'publie', 'retire')),
    CONSTRAINT ck_conte_publie   CHECK (etat <> 'publie' OR publie_at IS NOT NULL),
    CONSTRAINT ck_conte_retire   CHECK ((etat = 'retire') = (motif_retrait IS NOT NULL)),
    CONSTRAINT ck_conte_motif    CHECK (motif_retrait IS NULL OR motif_retrait IN ('source', 'contenu', 'autre')),
    -- Hors brouillon, la provenance et la morale sont complètes (FR-002).
    CONSTRAINT ck_conte_soumis   CHECK (
        etat = 'brouillon' OR (
            btrim(COALESCE(peuple, '')) <> '' AND btrim(COALESCE(langue, '')) <> ''
            AND type_source IS NOT NULL AND licence_texte IS NOT NULL
            AND btrim(COALESCE(contexte_recit, '')) <> ''
            AND btrim(COALESCE(morale, '')) <> ''
            AND btrim(COALESCE(couverture_url, '')) <> ''
            AND cardinality(morales_leurres) BETWEEN 2 AND 3)),
    -- Une collecte orale nomme conteur et collecteur, et porte leur accord (FR-003).
    CONSTRAINT ck_conte_collecte CHECK (
        etat = 'brouillon' OR type_source IS DISTINCT FROM 'collecte_orale' OR (
            btrim(COALESCE(conteur, '')) <> '' AND btrim(COALESCE(collecteur, '')) <> ''
            AND date_collecte IS NOT NULL AND consentement_atteste)),
    -- Une réécriture nomme son auteur et cite ses sources (FR-003, FR-004).
    CONSTRAINT ck_conte_reecriture CHECK (
        etat = 'brouillon' OR type_source IS DISTINCT FROM 'reecriture' OR (
            btrim(COALESCE(auteur_reecriture, '')) <> ''
            AND btrim(COALESCE(references_sources, '')) <> '')),
    CONSTRAINT ck_conte_archive  CHECK (
        etat = 'brouillon' OR type_source IS DISTINCT FROM 'archive'
        OR btrim(COALESCE(references_sources, '')) <> '')
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_conte_slug ON jeu.conte (slug) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_conte_etat ON jeu.conte (etat) WHERE deleted_at IS NULL;

-- ── 2. Pays du conte ─────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.conte_pays (
    conte_id   UUID    NOT NULL REFERENCES jeu.conte(id) ON DELETE CASCADE,
    pays_id    UUID    NOT NULL REFERENCES shared.pays(id) ON DELETE CASCADE,
    principal  BOOLEAN NOT NULL DEFAULT FALSE,
    PRIMARY KEY (conte_id, pays_id)
);
-- Au plus un pays principal : il porte la question « carte » (R3).
CREATE UNIQUE INDEX IF NOT EXISTS uq_conte_pays_principal ON jeu.conte_pays (conte_id) WHERE principal;
CREATE INDEX IF NOT EXISTS idx_conte_pays_pays ON jeu.conte_pays (pays_id);

-- ── 3. Répertoire des personnages ────────────────────────────────────────────
-- Indépendant des contes : Leuk, Bouki, Anansi, Kalulu reviennent d'un récit à
-- l'autre (R7). Modifier une fiche ne touche pas à la relecture d'un conte.
CREATE TABLE IF NOT EXISTS jeu.personnage_conte (
    id                 UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    slug               VARCHAR(120) NOT NULL,
    nom                VARCHAR(120) NOT NULL,
    nom_langue         VARCHAR(120),
    langue             VARCHAR(80),
    trait              VARCHAR(80)  NOT NULL,
    symbolique         TEXT         NOT NULL,
    tradition          VARCHAR(160),
    silhouette_url     VARCHAR(500),
    largeur            INT,
    hauteur            INT,
    credit_auteur      VARCHAR(250),
    licence            VARCHAR(16),
    credit_source_url  VARCHAR(500),
    created_at         TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at         TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    deleted_at         TIMESTAMPTZ,
    CONSTRAINT ck_personnage_textes  CHECK (btrim(nom) <> '' AND btrim(trait) <> '' AND btrim(symbolique) <> ''),
    CONSTRAINT ck_personnage_slug    CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
    CONSTRAINT ck_personnage_licence CHECK (licence IS NULL OR licence IN ('domaine_public', 'cc0', 'cc_by', 'cc_by_sa', 'cession')),
    CONSTRAINT ck_personnage_credit  CHECK (silhouette_url IS NULL OR (btrim(COALESCE(credit_auteur, '')) <> '' AND licence IS NOT NULL))
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_personnage_slug ON jeu.personnage_conte (slug) WHERE deleted_at IS NULL;

-- ── 4. Scène ─────────────────────────────────────────────────────────────────
-- Trois couches : fond opaque, plan médian et avant-plan transparents. Les
-- positions (personnages, détails) sont relatives au PLAN MÉDIAN, dont
-- `largeur` × `hauteur` sont les dimensions (R6).
CREATE TABLE IF NOT EXISTS jeu.scene_conte (
    id                     UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    conte_id               UUID         NOT NULL REFERENCES jeu.conte(id) ON DELETE CASCADE,
    ordre                  SMALLINT     NOT NULL,
    titre                  VARCHAR(160) NOT NULL,
    texte_alternatif       TEXT         NOT NULL,
    fond_url               VARCHAR(500),
    milieu_url             VARCHAR(500),
    avant_url              VARCHAR(500),
    largeur                INT          NOT NULL DEFAULT 2400,
    hauteur                INT          NOT NULL DEFAULT 800,
    credit_auteur          VARCHAR(250),
    licence                VARCHAR(16),
    credit_source_url      VARCHAR(500),
    poids_octets           INT,
    savez_vous             TEXT,
    savez_vous_mot         VARCHAR(120),
    savez_vous_traduction  VARCHAR(120),
    created_at             TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at             TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    deleted_at             TIMESTAMPTZ,
    CONSTRAINT ck_scene_conte_textes     CHECK (btrim(titre) <> '' AND btrim(texte_alternatif) <> ''),
    CONSTRAINT ck_scene_conte_ordre      CHECK (ordre >= 1),
    CONSTRAINT ck_scene_conte_dimensions CHECK (largeur > 0 AND hauteur > 0),
    CONSTRAINT ck_scene_conte_licence    CHECK (licence IS NULL OR licence IN ('domaine_public', 'cc0', 'cc_by', 'cc_by_sa', 'cession'))
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_scene_conte_ordre ON jeu.scene_conte (conte_id, ordre) WHERE deleted_at IS NULL;

-- ── 5. Fragment de narration ─────────────────────────────────────────────────
-- `apres_pari` : ce qui suit le pari de la scène. Ces fragments ne partent
-- vers le membre qu'après son choix (R4). La voix est rattachée au fragment :
-- le sous-titre est le fragment lui-même, aucun minutage n'est nécessaire (R5).
CREATE TABLE IF NOT EXISTS jeu.fragment_conte (
    id                UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    scene_id          UUID         NOT NULL REFERENCES jeu.scene_conte(id) ON DELETE CASCADE,
    ordre             SMALLINT     NOT NULL,
    moment            VARCHAR(12)  NOT NULL DEFAULT 'avant_pari',
    texte             TEXT         NOT NULL,
    texte_langue      TEXT,
    audio_url         VARCHAR(500),
    audio_langue_url  VARCHAR(500),
    credit_voix       VARCHAR(250),
    licence_voix      VARCHAR(16),
    CONSTRAINT ck_fragment_texte   CHECK (btrim(texte) <> ''),
    CONSTRAINT ck_fragment_ordre   CHECK (ordre >= 1),
    CONSTRAINT ck_fragment_moment  CHECK (moment IN ('avant_pari', 'apres_pari')),
    CONSTRAINT ck_fragment_licence CHECK (licence_voix IS NULL OR licence_voix IN ('domaine_public', 'cc0', 'cc_by', 'cc_by_sa', 'cession')),
    CONSTRAINT ck_fragment_voix    CHECK (
        (audio_url IS NULL AND audio_langue_url IS NULL)
        OR (btrim(COALESCE(credit_voix, '')) <> '' AND licence_voix IS NOT NULL))
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_fragment_ordre ON jeu.fragment_conte (scene_id, ordre);

-- ── 6. Personnage placé dans une scène ───────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.scene_personnage (
    scene_id       UUID    NOT NULL REFERENCES jeu.scene_conte(id) ON DELETE CASCADE,
    personnage_id  UUID    NOT NULL REFERENCES jeu.personnage_conte(id) ON DELETE CASCADE,
    u              REAL    NOT NULL,
    v              REAL    NOT NULL,
    echelle        REAL    NOT NULL DEFAULT 1,
    miroir         BOOLEAN NOT NULL DEFAULT FALSE,
    PRIMARY KEY (scene_id, personnage_id),
    CONSTRAINT ck_placement_position CHECK (u BETWEEN 0 AND 1 AND v BETWEEN 0 AND 1),
    CONSTRAINT ck_placement_echelle  CHECK (echelle BETWEEN 0.2 AND 3)
);

-- ── 7. Pari sur la suite ─────────────────────────────────────────────────────
-- Les suites sont STOCKÉES MÉLANGÉES ; la vraie est un rang. « Exactement une
-- vraie suite » est vrai par construction (une seule colonne pour la dire).
CREATE TABLE IF NOT EXISTS jeu.pari_conte (
    id           UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    scene_id     UUID         NOT NULL REFERENCES jeu.scene_conte(id) ON DELETE CASCADE,
    question     VARCHAR(300) NOT NULL,
    suites       TEXT[]       NOT NULL,
    bonne_suite  SMALLINT     NOT NULL,
    CONSTRAINT ck_pari_question CHECK (btrim(question) <> ''),
    CONSTRAINT ck_pari_suites   CHECK (cardinality(suites) BETWEEN 2 AND 4),
    CONSTRAINT ck_pari_bonne    CHECK (bonne_suite BETWEEN 1 AND cardinality(suites))
);
-- Au plus un pari par scène (FR-013).
CREATE UNIQUE INDEX IF NOT EXISTS uq_pari_scene ON jeu.pari_conte (scene_id);

-- ── 8. Détail caché ──────────────────────────────────────────────────────────
-- Calqué sur jeu.point_interet. `tolerance` : pour cent de la largeur du plan
-- médian. Position et tolérance ne partent jamais avant la trouvaille.
CREATE TABLE IF NOT EXISTS jeu.detail_conte (
    id               UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    scene_id         UUID         NOT NULL REFERENCES jeu.scene_conte(id) ON DELETE CASCADE,
    ordre            SMALLINT     NOT NULL DEFAULT 1,
    libelle          VARCHAR(160) NOT NULL,
    indice           TEXT         NOT NULL,
    indice_renforce  TEXT,
    explication      TEXT         NOT NULL,
    u                REAL         NOT NULL,
    v                REAL         NOT NULL,
    tolerance        REAL         NOT NULL DEFAULT 6,
    CONSTRAINT ck_detail_textes    CHECK (btrim(libelle) <> '' AND btrim(indice) <> '' AND btrim(explication) <> ''),
    CONSTRAINT ck_detail_position  CHECK (u BETWEEN 0 AND 1 AND v BETWEEN 0 AND 1),
    CONSTRAINT ck_detail_tolerance CHECK (tolerance BETWEEN 1 AND 20)
);
CREATE INDEX IF NOT EXISTS idx_detail_scene ON jeu.detail_conte (scene_id);

-- ── 9. Variantes ─────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.variante_conte (
    id        UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    conte_id  UUID         NOT NULL REFERENCES jeu.conte(id) ON DELETE CASCADE,
    ordre     SMALLINT     NOT NULL DEFAULT 1,
    peuple    VARCHAR(160) NOT NULL,
    resume    TEXT         NOT NULL,
    source    TEXT         NOT NULL,
    CONSTRAINT ck_variante_textes CHECK (btrim(peuple) <> '' AND btrim(resume) <> '' AND btrim(source) <> '')
);
CREATE INDEX IF NOT EXISTS idx_variante_conte ON jeu.variante_conte (conte_id);

CREATE TABLE IF NOT EXISTS jeu.variante_pays (
    variante_id  UUID NOT NULL REFERENCES jeu.variante_conte(id) ON DELETE CASCADE,
    pays_id      UUID NOT NULL REFERENCES shared.pays(id) ON DELETE CASCADE,
    PRIMARY KEY (variante_id, pays_id)
);

-- ── 10. Épreuves saisies liées à la main ─────────────────────────────────────
-- Les dérivées se retrouvent par type_source = 'conte' AND source_id (R2).
CREATE TABLE IF NOT EXISTS jeu.conte_epreuve (
    conte_id    UUID     NOT NULL REFERENCES jeu.conte(id) ON DELETE CASCADE,
    epreuve_id  UUID     NOT NULL REFERENCES jeu.epreuve(id) ON DELETE CASCADE,
    ordre       SMALLINT NOT NULL DEFAULT 1,
    PRIMARY KEY (conte_id, epreuve_id)
);

-- ── 11. Journal de relecture (jamais modifié) ────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.relecture_conte (
    id                 UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    conte_id           UUID         NOT NULL REFERENCES jeu.conte(id) ON DELETE CASCADE,
    relecteur_id       UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    relecteur_nom      VARCHAR(200) NOT NULL,
    qualite            VARCHAR(160) NOT NULL,
    decision           VARCHAR(10)  NOT NULL,
    motif              TEXT,
    atteste_non_sacre  BOOLEAN      NOT NULL DEFAULT FALSE,
    empreinte          VARCHAR(32)  NOT NULL,
    created_at         TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_relecture_qualite  CHECK (btrim(qualite) <> '' AND btrim(relecteur_nom) <> ''),
    CONSTRAINT ck_relecture_decision CHECK (decision IN ('approuve', 'renvoye')),
    CONSTRAINT ck_relecture_renvoi   CHECK (decision <> 'renvoye' OR btrim(COALESCE(motif, '')) <> ''),
    -- Approuver, c'est attester que le conte peut être dit publiquement (FR-037).
    CONSTRAINT ck_relecture_atteste  CHECK (decision <> 'approuve' OR atteste_non_sacre)
);
CREATE INDEX IF NOT EXISTS idx_relecture_conte ON jeu.relecture_conte (conte_id, created_at DESC);

-- ── 12. Lecture d'un membre ──────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.lecture_conte (
    id              UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    conte_id        UUID         NOT NULL REFERENCES jeu.conte(id) ON DELETE CASCADE,
    partie_id       UUID         REFERENCES jeu.partie(id) ON DELETE SET NULL,
    etat            VARCHAR(10)  NOT NULL DEFAULT 'en_cours',
    etoiles         SMALLINT,
    bonnes          SMALLINT,
    comptees        SMALLINT,
    paris_justes    SMALLINT,
    paris_faits     SMALLINT,
    commencee_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    terminee_at     TIMESTAMPTZ,
    CONSTRAINT ck_lecture_etat    CHECK (etat IN ('en_cours', 'terminee')),
    CONSTRAINT ck_lecture_fin     CHECK ((etat = 'terminee') = (terminee_at IS NOT NULL)),
    CONSTRAINT ck_lecture_etoiles CHECK (etoiles IS NULL OR etoiles BETWEEN 0 AND 3)
);
-- Au plus une lecture en cours par membre et par conte.
CREATE UNIQUE INDEX IF NOT EXISTS uq_lecture_en_cours
    ON jeu.lecture_conte (utilisateur_id, conte_id) WHERE etat = 'en_cours';
CREATE INDEX IF NOT EXISTS idx_lecture_carnet
    ON jeu.lecture_conte (utilisateur_id) WHERE etat = 'terminee';

CREATE TABLE IF NOT EXISTS jeu.scene_lecture (
    lecture_id      UUID        NOT NULL REFERENCES jeu.lecture_conte(id) ON DELETE CASCADE,
    scene_id        UUID        NOT NULL REFERENCES jeu.scene_conte(id) ON DELETE CASCADE,
    essais_manques  SMALLINT    NOT NULL DEFAULT 0,
    franchie_at     TIMESTAMPTZ,
    PRIMARY KEY (lecture_id, scene_id),
    CONSTRAINT ck_scene_lecture_essais CHECK (essais_manques >= 0)
);

CREATE TABLE IF NOT EXISTS jeu.detail_lecture (
    lecture_id  UUID        NOT NULL REFERENCES jeu.lecture_conte(id) ON DELETE CASCADE,
    detail_id   UUID        NOT NULL REFERENCES jeu.detail_conte(id) ON DELETE CASCADE,
    issue       VARCHAR(8)  NOT NULL,
    at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (lecture_id, detail_id),
    CONSTRAINT ck_detail_lecture_issue CHECK (issue IN ('trouve', 'passe'))
);

-- Le premier choix gagne (clé primaire) : un pari ne se rejoue pas (R4).
CREATE TABLE IF NOT EXISTS jeu.pari_lecture (
    lecture_id  UUID        NOT NULL REFERENCES jeu.lecture_conte(id) ON DELETE CASCADE,
    pari_id     UUID        NOT NULL REFERENCES jeu.pari_conte(id) ON DELETE CASCADE,
    choix       SMALLINT    NOT NULL,
    juste       BOOLEAN     NOT NULL,
    at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (lecture_id, pari_id),
    CONSTRAINT ck_pari_lecture_choix CHECK (choix BETWEEN 1 AND 4)
);

-- ── 13. Signalement (aucun seuil de suspension : R10) ────────────────────────
CREATE TABLE IF NOT EXISTS jeu.signalement_conte (
    id              UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    conte_id        UUID         NOT NULL REFERENCES jeu.conte(id) ON DELETE CASCADE,
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    motif           VARCHAR(14)  NOT NULL,
    texte           VARCHAR(500),
    traite_at       TIMESTAMPTZ,
    traite_par      UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_signalement_conte_motif CHECK (motif IN ('sacre', 'inexact', 'irrespectueux', 'droits', 'autre'))
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_signalement_conte ON jeu.signalement_conte (conte_id, utilisateur_id);

-- ── 14. Empreinte de relecture et servabilité (R8) ───────────────────────────
-- Couvre tout ce que la relecture garantit : provenance, morale, leurres,
-- proverbe, pays, scènes (titre, fragments, savoir, pari, personnages placés)
-- et variantes. NE couvre PAS les médias ni les fiches du répertoire : une
-- illustration remplacée ne change pas le récit.
CREATE OR REPLACE FUNCTION jeu.empreinte_conte(p_conte UUID) RETURNS varchar(32)
LANGUAGE sql STABLE AS $$
    SELECT md5(concat_ws('§',
        -- Provenance, morale, leurres, proverbe
        (SELECT concat_ws('|', c.titre, COALESCE(c.peuple, ''), COALESCE(c.langue, ''), COALESCE(c.region, ''),
                          COALESCE(c.type_source, ''), COALESCE(c.references_sources, ''),
                          COALESCE(c.auteur_reecriture, ''), COALESCE(c.conteur, ''), COALESCE(c.collecteur, ''),
                          COALESCE(c.date_collecte::text, ''), c.consentement_atteste::text,
                          COALESCE(c.licence_texte, ''), COALESCE(c.contexte_recit, ''),
                          COALESCE(c.formule_ouverture, ''), COALESCE(c.formule_ouverture_langue, ''),
                          COALESCE(c.formule_cloture, ''), COALESCE(c.formule_cloture_langue, ''),
                          COALESCE(c.morale, ''), array_to_string(c.morales_leurres, '¤'),
                          COALESCE(c.proverbe_id::text, ''))
           FROM jeu.conte c WHERE c.id = p_conte),
        -- Pays
        (SELECT string_agg(cp.pays_id::text || ':' || cp.principal::text, ',' ORDER BY cp.pays_id)
           FROM jeu.conte_pays cp WHERE cp.conte_id = p_conte),
        -- Scènes, dans leur ordre
        (SELECT string_agg(concat_ws('|', s.ordre::text, s.titre,
                    COALESCE(s.savez_vous, ''), COALESCE(s.savez_vous_mot, ''), COALESCE(s.savez_vous_traduction, ''),
                    (SELECT string_agg(concat_ws('~', f.ordre::text, f.moment, f.texte, COALESCE(f.texte_langue, '')),
                                       '¤' ORDER BY f.ordre)
                       FROM jeu.fragment_conte f WHERE f.scene_id = s.id),
                    (SELECT concat_ws('~', p.question, array_to_string(p.suites, '¤'), p.bonne_suite::text)
                       FROM jeu.pari_conte p WHERE p.scene_id = s.id),
                    (SELECT string_agg(concat_ws('~', sp.personnage_id::text, sp.u::text, sp.v::text),
                                       '¤' ORDER BY sp.personnage_id)
                       FROM jeu.scene_personnage sp WHERE sp.scene_id = s.id)),
                    '#' ORDER BY s.ordre)
           FROM jeu.scene_conte s WHERE s.conte_id = p_conte AND s.deleted_at IS NULL),
        -- Variantes
        (SELECT string_agg(concat_ws('|', v.ordre::text, v.peuple, v.resume, v.source,
                    (SELECT string_agg(vp.pays_id::text, ',' ORDER BY vp.pays_id)
                       FROM jeu.variante_pays vp WHERE vp.variante_id = v.id)),
                    '#' ORDER BY v.ordre, v.id)
           FROM jeu.variante_conte v WHERE v.conte_id = p_conte)
    ))::varchar(32)
$$;

-- Un conte est servable s'il est publié ET si sa dernière approbation porte
-- sur le texte actuel.
CREATE OR REPLACE FUNCTION jeu.conte_servable(p_conte UUID) RETURNS boolean
LANGUAGE sql STABLE AS $$
    SELECT EXISTS (
        SELECT 1 FROM jeu.conte c
         WHERE c.id = p_conte AND c.etat = 'publie' AND c.deleted_at IS NULL
           AND (SELECT r.empreinte FROM jeu.relecture_conte r
                 WHERE r.conte_id = c.id AND r.decision = 'approuve'
                 ORDER BY r.created_at DESC, r.id DESC LIMIT 1) = jeu.empreinte_conte(c.id))
$$;

-- ── 15. Socle du jeu : module, cadre, origine, primes ────────────────────────
INSERT INTO jeu.module (code, libelle, route, icone, ordre)
VALUES ('contes', 'Contes du terroir', '/activites/contes', 'fire', 6)
ON CONFLICT (code) DO NOTHING;

-- Cadre de partie et origine de gain `conte`. Ces deux listes sont aussi
-- étendues par d'autres migrations écrites en parallèle (la 53 des
-- Découvertes ajoute le cadre `decouverte`) : une liste fermée réécrite ici
-- effacerait leurs valeurs à chaque rejeu. On relit donc la contrainte en
-- place et on y AJOUTE la valeur si elle manque.
DO $$
DECLARE
    cible   record;
    def     text;
    valeurs text[];
BEGIN
    FOR cible IN
        SELECT * FROM (VALUES ('jeu.partie', 'ck_partie_cadre', 'cadre'),
                              ('jeu.gain',   'ck_gain_origine', 'origine')) AS t(tab, nom, col)
    LOOP
        SELECT pg_get_constraintdef(oid) INTO def
          FROM pg_constraint
         WHERE conname = cible.nom AND conrelid = cible.tab::regclass;
        IF def IS NULL OR position('''conte''' IN def) > 0 THEN
            CONTINUE;
        END IF;
        SELECT array_agg(m[1]) INTO valeurs FROM regexp_matches(def, '''([a-z_]+)''', 'g') AS m;
        valeurs := valeurs || 'conte'::text;
        EXECUTE format('ALTER TABLE %s DROP CONSTRAINT %I', cible.tab, cible.nom);
        EXECUTE format('ALTER TABLE %s ADD CONSTRAINT %I CHECK (%I IN (%s))', cible.tab, cible.nom, cible.col,
                       (SELECT string_agg(quote_literal(v), ', ') FROM unnest(valeurs) v));
    END LOOP;
END $$;

ALTER TABLE jeu.regles ADD COLUMN IF NOT EXISTS prime_conte SMALLINT NOT NULL DEFAULT 30;
ALTER TABLE jeu.regles DROP CONSTRAINT IF EXISTS ck_regles_prime_conte;
ALTER TABLE jeu.regles ADD CONSTRAINT ck_regles_prime_conte CHECK (prime_conte BETWEEN 0 AND 1000);
ALTER TABLE jeu.regles ADD COLUMN IF NOT EXISTS prime_etoile_conte SMALLINT NOT NULL DEFAULT 15;
ALTER TABLE jeu.regles DROP CONSTRAINT IF EXISTS ck_regles_prime_etoile_conte;
ALTER TABLE jeu.regles ADD CONSTRAINT ck_regles_prime_etoile_conte CHECK (prime_etoile_conte BETWEEN 0 AND 1000);

-- ── 16. Relecture culturelle : permission dédiée ─────────────────────────────
-- Rattachée au seul super_admin : l'administration la donne aux relecteurs
-- qu'elle désigne (FR-036).
INSERT INTO iam.permission (nom, slug, type_ressource, action) VALUES
    ('Relire les contes', 'conte.relire', 'conte', 'relire')
ON CONFLICT (slug) DO NOTHING;

INSERT INTO iam.role_permission (role_id, permission_id)
SELECT r.id, p.id
  FROM iam.role r, iam.permission p
 WHERE r.slug = 'super_admin' AND p.slug = 'conte.relire'
ON CONFLICT (role_id, permission_id) DO NOTHING;

-- ── 17. Distinctions (0 point : H2) ──────────────────────────────────────────
INSERT INTO engagement.regle_points
    (type_action, libelle, points, reputation_delta, plafond_journalier,
     plafond_mensuel, seuil_declencheur, categorie_id, actif)
SELECT 'jeu_conte_termine', 'Conte du terroir terminé', 0, 0, NULL, NULL, NULL,
       (SELECT id FROM engagement.categorie_points WHERE code = 'jeux'), TRUE
ON CONFLICT (type_action) DO NOTHING;

INSERT INTO engagement.badge
    (code, libelle, description, couleur, icone, ordre, manuel, type_condition, parametre_action, seuil)
VALUES ('jeu_conte_1', 'Auditeur de la veillée', 'Avoir écouté un conte du terroir jusqu''au bout.',
        'amber', 'book-open', 38, FALSE, 'actions_comptees'::engagement.type_condition_badge, 'jeu_conte_termine', 1),
       ('jeu_conte_5', 'Gardien des contes', 'Avoir terminé 5 contes du terroir.',
        'orange', 'feather', 39, FALSE, 'actions_comptees'::engagement.type_condition_badge, 'jeu_conte_termine', 5),
       ('jeu_conte_15', 'Maître de la parole', 'Avoir terminé 15 contes du terroir.',
        'red', 'microphone', 40, FALSE, 'actions_comptees'::engagement.type_condition_badge, 'jeu_conte_termine', 15)
ON CONFLICT (code) DO NOTHING;

-- ── 18. Le conte comme source de dérivation (R3) ─────────────────────────────
-- Visible dès l'approbation : on dérive le quiz d'un texte relu, avant de
-- publier. L'empreinte de dérivation ne couvre que ce que portent les quatre
-- formes : titres des scènes, noms et traits des personnages placés, morale,
-- leurres, pays principal.
--
-- La vue est recopiée en entier depuis 37 (seule définition à ce jour), avec
-- le relevé et le réalignement des empreintes : sans effet sur les autres
-- sources, dont les expressions ne changent pas.
DROP TABLE IF EXISTS pg_temp._empreinte_avant;
CREATE TEMP TABLE _empreinte_avant (type_source varchar(30), source_id uuid, empreinte varchar(32));
INSERT INTO _empreinte_avant SELECT type_source, source_id, empreinte FROM jeu.v_source;

CREATE OR REPLACE VIEW jeu.v_source AS
    SELECT 'fiche_pays'::varchar(30)  AS type_source,
           fp.id                      AS source_id,
           (fp.bloquee = FALSE)       AS visible,
           md5(concat_ws('|', COALESCE(p.nom, ''), COALESCE(p.capitale, ''),
                              COALESCE(fp.monnaie, ''), COALESCE(fp.image_drapeau_url, ''),
                              COALESCE(fp.image_devise_url, ''), COALESCE(p.indicatif_tel, ''),
                              COALESCE(fp.population::text, ''), COALESCE(fp.superficie_km2::text, ''),
                              COALESCE(fp.langue_officielle, '')))::varchar(32) AS empreinte,
           fp.pays_id                 AS pays_id
      FROM country_profile.fiche_pays fp
      JOIN shared.pays p ON p.id = fp.pays_id
    UNION ALL
    SELECT 'site_touristique', st.id,
           (st.deleted_at IS NULL AND st.suspendu = FALSE),
           md5(concat_ws('|', COALESCE(st.nom, ''), st.fiche_pays_id::text))::varchar(32),
           fp.pays_id
      FROM country_profile.site_touristique st
      JOIN country_profile.fiche_pays fp ON fp.id = st.fiche_pays_id
    UNION ALL
    SELECT 'recette_culinaire', rc.id,
           (rc.deleted_at IS NULL AND rc.suspendu = FALSE),
           md5(concat_ws('|', COALESCE(rc.titre, ''), rc.fiche_pays_id::text))::varchar(32),
           fp.pays_id
      FROM country_profile.recette_culinaire rc
      JOIN country_profile.fiche_pays fp ON fp.id = rc.fiche_pays_id
    UNION ALL
    SELECT 'personnalite_connue', pc.id,
           (pc.deleted_at IS NULL AND pc.suspendu = FALSE),
           md5(concat_ws('|', COALESCE(pc.nom_complet, ''), pc.domaine::text, pc.fiche_pays_id::text))::varchar(32),
           fp.pays_id
      FROM country_profile.personnalite_connue pc
      JOIN country_profile.fiche_pays fp ON fp.id = pc.fiche_pays_id
    UNION ALL
    -- Le groupe ethnique n'a ni suppression douce ni suspension : il suit sa fiche.
    SELECT 'groupe_ethnique', ge.id,
           (fp.bloquee = FALSE),
           md5(concat_ws('|', COALESCE(ge.nom, ''), ge.fiche_pays_id::text))::varchar(32),
           fp.pays_id
      FROM country_profile.groupe_ethnique ge
      JOIN country_profile.fiche_pays fp ON fp.id = ge.fiche_pays_id
    UNION ALL
    SELECT 'codimoi', c.id,
           (c.etat = 'publie' AND c.deleted_at IS NULL),
           md5(concat_ws('|', c.type::text, COALESCE(c.contenu, ''),
                              COALESCE(c.pays_id::text, ''), COALESCE(c.nom_auteur_originel, ''),
                              COALESCE(c.explication, '')))::varchar(32),
           c.pays_id
      FROM culture.codimoi c
    UNION ALL
    SELECT 'factcheck', f.id,
           (f.etat = 'publie' AND f.deleted_at IS NULL),
           md5(concat_ws('|', COALESCE(f.prejuge_titre, ''), COALESCE(f.verdict, ''),
                              COALESCE(f.realite_description, '')))::varchar(32),
           f.pays_id
      FROM governance.factcheck f
    UNION ALL
    SELECT 'conte', ct.id,
           (ct.etat IN ('approuve', 'publie') AND ct.deleted_at IS NULL),
           md5(concat_ws('|', COALESCE(ct.morale, ''), array_to_string(ct.morales_leurres, '¤'),
                 (SELECT string_agg(s.titre, '¤' ORDER BY s.ordre)
                    FROM jeu.scene_conte s WHERE s.conte_id = ct.id AND s.deleted_at IS NULL),
                 (SELECT string_agg(DISTINCT pe.nom || '=' || pe.trait, '¤')
                    FROM jeu.scene_conte s
                    JOIN jeu.scene_personnage sp ON sp.scene_id = s.id
                    JOIN jeu.personnage_conte pe ON pe.id = sp.personnage_id
                   WHERE s.conte_id = ct.id AND s.deleted_at IS NULL),
                 (SELECT cp.pays_id::text FROM jeu.conte_pays cp
                   WHERE cp.conte_id = ct.id AND cp.principal)))::varchar(32),
           (SELECT cp.pays_id FROM jeu.conte_pays cp WHERE cp.conte_id = ct.id AND cp.principal)
      FROM jeu.conte ct;

UPDATE jeu.epreuve e
   SET source_empreinte = n.empreinte
  FROM _empreinte_avant a
  JOIN jeu.v_source n USING (type_source, source_id)
 WHERE e.origine = 'derivee'
   AND e.type_source = a.type_source AND e.source_id = a.source_id
   AND e.source_empreinte = a.empreinte
   AND e.source_empreinte <> n.empreinte;

DROP TABLE _empreinte_avant;

COMMIT;
