-- ════════════════════════════════════════════════════════════════════════════
-- 47 — Visites guidées de sites africains (feature 023)
-- ════════════════════════════════════════════════════════════════════════════
-- Suppose 37, 38, 44, 46. Additive et idempotente.
--
-- Une visite est un parcours d'arrêts (panorama 360° ou photo) rattaché à une
-- fiche de site touristique. Chaque arrêt porte des points d'intérêt à
-- retrouver et, au choix, une épreuve existante (le « quiz » de l'arrêt).
--
-- Trois règles tiennent ce schéma :
--
-- 1. La position d'un point (u, v) est un SECRET tant que le membre ne l'a pas
--    trouvé : elle vit ici et n'est servie qu'après coup (FR-007).
-- 2. Rien de déduit n'est stocké : arrêt courant, tampon et carnet se lisent
--    dans les tentatives (research R4).
-- 3. Les licences non commerciales ou sans modification sont INEXPRIMABLES
--    (FR-004) : la liste fermée des licences est un CHECK.

BEGIN;

-- ── 1. Visite ────────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.visite (
    id                   UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    site_touristique_id  UUID         NOT NULL REFERENCES country_profile.site_touristique(id) ON DELETE RESTRICT,
    slug                 VARCHAR(160) NOT NULL,
    titre                VARCHAR(200) NOT NULL,
    accroche             VARCHAR(300),
    introduction         TEXT         NOT NULL,
    duree_minutes        SMALLINT     NOT NULL DEFAULT 8,
    difficulte           SMALLINT     NOT NULL DEFAULT 1,
    vignette_url         VARCHAR(500),
    etat                 VARCHAR(12)  NOT NULL DEFAULT 'brouillon',
    publie_at            TIMESTAMPTZ,
    cree_par             UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    created_at           TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at           TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    deleted_at           TIMESTAMPTZ,
    CONSTRAINT ck_visite_titre      CHECK (btrim(titre) <> ''),
    CONSTRAINT ck_visite_intro      CHECK (btrim(introduction) <> ''),
    CONSTRAINT ck_visite_slug       CHECK (slug ~ '^[a-z0-9]+(-[a-z0-9]+)*$'),
    CONSTRAINT ck_visite_duree      CHECK (duree_minutes BETWEEN 1 AND 60),
    CONSTRAINT ck_visite_difficulte CHECK (difficulte BETWEEN 1 AND 3),
    CONSTRAINT ck_visite_etat       CHECK (etat IN ('brouillon', 'publiee', 'retiree')),
    CONSTRAINT ck_visite_publiee    CHECK (etat <> 'publiee' OR publie_at IS NOT NULL)
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_visite_slug ON jeu.visite (slug) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_visite_site ON jeu.visite (site_touristique_id) WHERE deleted_at IS NULL;

-- ── 2. Arrêt ─────────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.arret_visite (
    id                 UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    visite_id          UUID         NOT NULL REFERENCES jeu.visite(id) ON DELETE CASCADE,
    ordre              SMALLINT     NOT NULL,
    titre              VARCHAR(200) NOT NULL,
    narration          TEXT         NOT NULL,
    nature             VARCHAR(10)  NOT NULL,
    media_url          VARCHAR(500) NOT NULL,
    vignette_url       VARCHAR(500),
    largeur            INT          NOT NULL,
    hauteur            INT          NOT NULL,
    texte_alternatif   TEXT         NOT NULL,
    vue_u              REAL,
    vue_v              REAL,
    credit_auteur      VARCHAR(250),
    licence            VARCHAR(16),
    licence_libelle    VARCHAR(40),
    credit_source_url  VARCHAR(500),
    epreuve_id         UUID         REFERENCES jeu.epreuve(id) ON DELETE SET NULL,
    created_at         TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at         TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    deleted_at         TIMESTAMPTZ,
    CONSTRAINT ck_arret_titre      CHECK (btrim(titre) <> ''),
    CONSTRAINT ck_arret_alt        CHECK (btrim(texte_alternatif) <> ''),
    CONSTRAINT ck_arret_nature     CHECK (nature IN ('panorama', 'photo')),
    CONSTRAINT ck_arret_ordre      CHECK (ordre >= 1),
    CONSTRAINT ck_arret_licence    CHECK (licence IS NULL OR licence IN ('domaine_public', 'cc0', 'cc_by', 'cc_by_sa', 'cession')),
    CONSTRAINT ck_arret_dimensions CHECK (largeur > 0 AND hauteur > 0),
    -- Un panorama équirectangulaire est deux fois plus large que haut (± 2 %).
    CONSTRAINT ck_arret_panorama   CHECK (nature <> 'panorama' OR abs(largeur - 2 * hauteur) <= largeur / 50),
    CONSTRAINT ck_arret_vue        CHECK ((vue_u IS NULL OR vue_u BETWEEN 0 AND 1) AND (vue_v IS NULL OR vue_v BETWEEN 0 AND 1))
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_arret_ordre ON jeu.arret_visite (visite_id, ordre) WHERE deleted_at IS NULL;

-- ── 3. Point d'intérêt ───────────────────────────────────────────────────────
-- `tolerance` : degrés d'angle pour un panorama, pour cent de la largeur pour
-- une photo (research R2). Jamais servie au membre.
CREATE TABLE IF NOT EXISTS jeu.point_interet (
    id               UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    arret_id         UUID         NOT NULL REFERENCES jeu.arret_visite(id) ON DELETE CASCADE,
    ordre            SMALLINT     NOT NULL DEFAULT 1,
    libelle          VARCHAR(160) NOT NULL,
    indice           TEXT         NOT NULL,
    indice_renforce  TEXT,
    explication      TEXT         NOT NULL,
    u                REAL         NOT NULL,
    v                REAL         NOT NULL,
    tolerance        REAL         NOT NULL,
    obligatoire      BOOLEAN      NOT NULL DEFAULT TRUE,
    created_at       TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at       TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    deleted_at       TIMESTAMPTZ,
    CONSTRAINT ck_point_textes    CHECK (btrim(libelle) <> '' AND btrim(indice) <> '' AND btrim(explication) <> ''),
    CONSTRAINT ck_point_position  CHECK (u BETWEEN 0 AND 1 AND v BETWEEN 0 AND 1),
    CONSTRAINT ck_point_tolerance CHECK (tolerance BETWEEN 1 AND 45)
);
CREATE INDEX IF NOT EXISTS idx_point_arret ON jeu.point_interet (arret_id) WHERE deleted_at IS NULL;

-- ── 4. Tentative ─────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.tentative_visite (
    id              UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    visite_id       UUID         NOT NULL REFERENCES jeu.visite(id) ON DELETE CASCADE,
    partie_id       UUID         REFERENCES jeu.partie(id) ON DELETE SET NULL,
    etat            VARCHAR(10)  NOT NULL DEFAULT 'en_cours',
    etoiles         SMALLINT,
    bonnes          SMALLINT,
    comptees        SMALLINT,
    commencee_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    terminee_at     TIMESTAMPTZ,
    CONSTRAINT ck_tentative_etat    CHECK (etat IN ('en_cours', 'terminee')),
    CONSTRAINT ck_tentative_fin     CHECK ((etat = 'terminee') = (terminee_at IS NOT NULL)),
    CONSTRAINT ck_tentative_etoiles CHECK (etoiles IS NULL OR etoiles BETWEEN 0 AND 3)
);
-- Au plus une tentative en cours par membre et par visite.
CREATE UNIQUE INDEX IF NOT EXISTS uq_tentative_en_cours
    ON jeu.tentative_visite (utilisateur_id, visite_id) WHERE etat = 'en_cours';
CREATE INDEX IF NOT EXISTS idx_tentative_carnet
    ON jeu.tentative_visite (utilisateur_id) WHERE etat = 'terminee';

-- ── 5. Avancement : arrêts et points ─────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.arret_tentative (
    tentative_id    UUID         NOT NULL REFERENCES jeu.tentative_visite(id) ON DELETE CASCADE,
    arret_id        UUID         NOT NULL REFERENCES jeu.arret_visite(id) ON DELETE CASCADE,
    essais_manques  SMALLINT     NOT NULL DEFAULT 0,
    -- Rang de l'épreuve de l'arrêt dans la partie, une fois servie.
    quiz_rang       SMALLINT,
    -- L'épreuve liée n'était plus jouable : l'arrêt est sans quiz pour cette tentative.
    quiz_ecarte     BOOLEAN      NOT NULL DEFAULT FALSE,
    franchi_at      TIMESTAMPTZ,
    PRIMARY KEY (tentative_id, arret_id),
    CONSTRAINT ck_arret_tentative_essais CHECK (essais_manques >= 0)
);

CREATE TABLE IF NOT EXISTS jeu.point_tentative (
    tentative_id  UUID         NOT NULL REFERENCES jeu.tentative_visite(id) ON DELETE CASCADE,
    point_id      UUID         NOT NULL REFERENCES jeu.point_interet(id) ON DELETE CASCADE,
    issue         VARCHAR(8)   NOT NULL,
    at            TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (tentative_id, point_id),
    CONSTRAINT ck_point_tentative_issue CHECK (issue IN ('trouve', 'passe'))
);

-- ── 6. Socle du jeu : cadre de partie, origine de gain, primes ───────────────
ALTER TABLE jeu.partie DROP CONSTRAINT IF EXISTS ck_partie_cadre;
ALTER TABLE jeu.partie ADD CONSTRAINT ck_partie_cadre
    CHECK (cadre IN ('libre', 'entrainement', 'defi', 'duel', 'fil', 'pose', 'etape', 'mystere', 'visite'));

ALTER TABLE jeu.gain DROP CONSTRAINT IF EXISTS ck_gain_origine;
ALTER TABLE jeu.gain ADD CONSTRAINT ck_gain_origine
    CHECK (origine IN ('partie', 'defi', 'duel', 'concours', 'quiz', 'tour', 'puzzle', 'visite'));

ALTER TABLE jeu.regles ADD COLUMN IF NOT EXISTS prime_visite SMALLINT NOT NULL DEFAULT 50;
ALTER TABLE jeu.regles DROP CONSTRAINT IF EXISTS ck_regles_prime_visite;
ALTER TABLE jeu.regles ADD CONSTRAINT ck_regles_prime_visite CHECK (prime_visite BETWEEN 0 AND 1000);
ALTER TABLE jeu.regles ADD COLUMN IF NOT EXISTS prime_etoile_visite SMALLINT NOT NULL DEFAULT 20;
ALTER TABLE jeu.regles DROP CONSTRAINT IF EXISTS ck_regles_prime_etoile_visite;
ALTER TABLE jeu.regles ADD CONSTRAINT ck_regles_prime_etoile_visite CHECK (prime_etoile_visite BETWEEN 0 AND 1000);

-- ── 7. Distinctions (0 point : H2) ───────────────────────────────────────────
INSERT INTO engagement.regle_points
    (type_action, libelle, points, reputation_delta, plafond_journalier,
     plafond_mensuel, seuil_declencheur, categorie_id, actif)
SELECT 'jeu_visite_terminee', 'Visite guidée terminée', 0, 0, NULL, NULL, NULL,
       (SELECT id FROM engagement.categorie_points WHERE code = 'jeux'), TRUE
ON CONFLICT (type_action) DO NOTHING;

INSERT INTO engagement.badge
    (code, libelle, description, couleur, icone, ordre, manuel, type_condition, parametre_action, seuil)
VALUES ('jeu_visite_1', 'Visiteur', 'Avoir terminé une visite guidée.',
        'sky', 'compass', 35, FALSE, 'actions_comptees'::engagement.type_condition_badge, 'jeu_visite_terminee', 1),
       ('jeu_visite_10', 'Explorateur de sites', 'Avoir terminé 10 visites guidées.',
        'violet', 'camera', 36, FALSE, 'actions_comptees'::engagement.type_condition_badge, 'jeu_visite_terminee', 10),
       ('jeu_visite_25', 'Gardien du patrimoine', 'Avoir terminé 25 visites guidées.',
        'green', 'landmark', 37, FALSE, 'actions_comptees'::engagement.type_condition_badge, 'jeu_visite_terminee', 25)
ON CONFLICT (code) DO NOTHING;

COMMIT;
