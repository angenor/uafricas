-- ════════════════════════════════════════════════════════════════════════════
-- AFRICANS-WORLD — Jeu : les événements (feature 019)
-- Journée d'un pays, Mémoire des familles, défis vidéo, Fresque d'Afrique
-- ════════════════════════════════════════════════════════════════════════════
-- Additive ; suppose 37, 38 (concours), 41 et 42. Idempotente.
-- ════════════════════════════════════════════════════════════════════════════

BEGIN;

-- ── 1. JOURNÉE D'UN PAYS ────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.journee_pays (
    id              UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    pays_id         UUID          NOT NULL REFERENCES shared.pays(id),
    -- Le jour J, de minuit à minuit UTC (heure d'Abidjan et de Dakar).
    jour            DATE          NOT NULL,
    titre           VARCHAR(120)  NOT NULL,
    accroche        VARCHAR(300)  NOT NULL,
    multiplicateur  SMALLINT      NOT NULL DEFAULT 2,
    concours_id     UUID          REFERENCES jeu.concours(id) ON DELETE SET NULL,
    etat            VARCHAR(10)   NOT NULL DEFAULT 'brouillon',
    cree_par        UUID          REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    created_at      TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ   NOT NULL DEFAULT NOW(),

    CONSTRAINT ck_journee_texte  CHECK (btrim(titre) <> '' AND btrim(accroche) <> ''),
    CONSTRAINT ck_journee_mult   CHECK (multiplicateur BETWEEN 2 AND 3),
    CONSTRAINT ck_journee_etat   CHECK (etat IN ('brouillon', 'publiee', 'annulee'))
);

-- Une seule journée publiée par date (FR-001).
CREATE UNIQUE INDEX IF NOT EXISTS uq_journee_publiee ON jeu.journee_pays (jour) WHERE etat = 'publiee';

-- ── 2. CONCOURS : collection, récit, format vidéo ───────────────────────────
ALTER TABLE jeu.concours ADD COLUMN IF NOT EXISTS collection   VARCHAR(30);
ALTER TABLE jeu.concours ADD COLUMN IF NOT EXISTS recit_requis BOOLEAN NOT NULL DEFAULT FALSE;

ALTER TABLE jeu.concours DROP CONSTRAINT IF EXISTS ck_concours_format;
ALTER TABLE jeu.concours ADD CONSTRAINT ck_concours_format CHECK (format IN ('photo', 'video'));
ALTER TABLE jeu.concours DROP CONSTRAINT IF EXISTS ck_concours_collection;
ALTER TABLE jeu.concours ADD CONSTRAINT ck_concours_collection CHECK (collection IS NULL OR collection IN ('memoire_familles'));

ALTER TABLE jeu.participation ADD COLUMN IF NOT EXISTS recit        TEXT;
ALTER TABLE jeu.participation ADD COLUMN IF NOT EXISTS annee        SMALLINT;
ALTER TABLE jeu.participation ADD COLUMN IF NOT EXISTS duree_ms     INT;
ALTER TABLE jeu.participation ADD COLUMN IF NOT EXISTS vignette_url VARCHAR(500);
ALTER TABLE jeu.participation ADD COLUMN IF NOT EXISTS poids_octets BIGINT;

ALTER TABLE jeu.participation DROP CONSTRAINT IF EXISTS ck_participation_media_type;
ALTER TABLE jeu.participation ADD CONSTRAINT ck_participation_media_type CHECK (media_type IN ('image', 'video'));
ALTER TABLE jeu.participation DROP CONSTRAINT IF EXISTS ck_participation_recit;
ALTER TABLE jeu.participation ADD CONSTRAINT ck_participation_recit CHECK (recit IS NULL OR char_length(recit) BETWEEN 40 AND 2000);
ALTER TABLE jeu.participation DROP CONSTRAINT IF EXISTS ck_participation_annee;
ALTER TABLE jeu.participation ADD CONSTRAINT ck_participation_annee CHECK (annee IS NULL OR annee BETWEEN 1850 AND 2100);
ALTER TABLE jeu.participation DROP CONSTRAINT IF EXISTS ck_participation_video;
ALTER TABLE jeu.participation ADD CONSTRAINT ck_participation_video CHECK (
    media_type <> 'video' OR (duree_ms IS NOT NULL AND vignette_url IS NOT NULL));

-- « Ne se lit pas » (spec 015, FR-018) : la paire est écartée sans vote.
ALTER TABLE jeu.confrontation ADD COLUMN IF NOT EXISTS illisible_id UUID REFERENCES jeu.participation(id) ON DELETE CASCADE;
ALTER TABLE jeu.confrontation ADD COLUMN IF NOT EXISTS illisible_at TIMESTAMPTZ;
DROP INDEX IF EXISTS jeu.uq_confrontation_ouverte;
CREATE UNIQUE INDEX IF NOT EXISTS uq_confrontation_ouverte
    ON jeu.confrontation (concours_id, votant_id) WHERE choix_id IS NULL AND illisible_at IS NULL;

-- ── 3. FRESQUE D'AFRIQUE ────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.fresque (
    id              UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    titre           VARCHAR(120)  NOT NULL,
    debut_at        TIMESTAMPTZ   NOT NULL,
    duree_heures    SMALLINT      NOT NULL DEFAULT 72,
    delai_pose_s    SMALLINT      NOT NULL DEFAULT 60,
    largeur         SMALLINT      NOT NULL,
    hauteur         SMALLINT      NOT NULL,
    -- largeur × hauteur octets, 1 dans la silhouette du continent.
    masque          BYTEA         NOT NULL,
    etat            VARCHAR(10)   NOT NULL DEFAULT 'brouillon',
    close_at        TIMESTAMPTZ,
    cree_par        UUID          REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    created_at      TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    updated_at      TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    deleted_at      TIMESTAMPTZ,

    CONSTRAINT ck_fresque_titre   CHECK (btrim(titre) <> ''),
    CONSTRAINT ck_fresque_duree   CHECK (duree_heures BETWEEN 1 AND 168),
    CONSTRAINT ck_fresque_delai   CHECK (delai_pose_s BETWEEN 10 AND 600),
    CONSTRAINT ck_fresque_taille  CHECK (largeur BETWEEN 50 AND 300 AND hauteur BETWEEN 50 AND 300),
    CONSTRAINT ck_fresque_masque  CHECK (octet_length(masque) = largeur * hauteur),
    CONSTRAINT ck_fresque_etat    CHECK (etat IN ('brouillon', 'publiee', 'annulee'))
);

CREATE TABLE IF NOT EXISTS jeu.pixel_fresque (
    fresque_id  UUID         NOT NULL REFERENCES jeu.fresque(id) ON DELETE CASCADE,
    x           SMALLINT     NOT NULL,
    y           SMALLINT     NOT NULL,
    couleur     SMALLINT     NOT NULL CHECK (couleur BETWEEN 0 AND 15),
    auteur_id   UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    pose_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (fresque_id, x, y)
);

-- Le journal : délai entre deux poses, rattrapage des spectateurs, audit.
-- `couleur` NULL = case effacée par l'administration.
CREATE TABLE IF NOT EXISTS jeu.pose_fresque (
    id          BIGSERIAL    PRIMARY KEY,
    fresque_id  UUID         NOT NULL REFERENCES jeu.fresque(id) ON DELETE CASCADE,
    x           SMALLINT     NOT NULL,
    y           SMALLINT     NOT NULL,
    couleur     SMALLINT     CHECK (couleur IS NULL OR couleur BETWEEN 0 AND 15),
    auteur_id   UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    effacement  BOOLEAN      NOT NULL DEFAULT FALSE,
    pose_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_pose_fresque_curseur ON jeu.pose_fresque (fresque_id, id);
CREATE INDEX IF NOT EXISTS idx_pose_fresque_auteur  ON jeu.pose_fresque (fresque_id, auteur_id, pose_at DESC) WHERE NOT effacement;

-- ── 4. Distinctions (0 point : H2) ──────────────────────────────────────────
INSERT INTO engagement.regle_points
    (type_action, libelle, points, reputation_delta, plafond_journalier,
     plafond_mensuel, seuil_declencheur, categorie_id, actif)
SELECT v.type_action, v.libelle, 0, v.rep, NULL, NULL, NULL,
       (SELECT id FROM engagement.categorie_points WHERE code = 'jeux'), TRUE
  FROM (VALUES ('jeu_journee_pays', 'A joué pendant une Journée d''un pays', 1),
               ('jeu_fresque_pixel', 'A peint la Fresque d''Afrique', 1)) AS v(type_action, libelle, rep)
ON CONFLICT (type_action) DO NOTHING;

INSERT INTO engagement.badge
    (code, libelle, description, couleur, icone, ordre, manuel, type_condition, parametre_action, seuil)
VALUES ('jeu_explorateur_continent', 'Explorateur du continent', 'Avoir joué pendant trois Journées d''un pays.',
        'emerald', 'earth-africa', 30, FALSE, 'actions_comptees'::engagement.type_condition_badge, 'jeu_journee_pays', 3),
       ('jeu_batisseur_fresque', 'Bâtisseur de la fresque', 'Avoir posé au moins un pixel sur la Fresque d''Afrique.',
        'sky', 'palette', 31, FALSE, 'actions_comptees'::engagement.type_condition_badge, 'jeu_fresque_pixel', 1)
ON CONFLICT (code) DO NOTHING;

COMMIT;
