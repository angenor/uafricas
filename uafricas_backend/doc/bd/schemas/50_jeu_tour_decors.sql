-- ════════════════════════════════════════════════════════════════════════════
-- 50 — Le Tour d'Afrique en voyage : décors des pays (feature 025)
-- ════════════════════════════════════════════════════════════════════════════
-- Suppose 44 (Tour d'Afrique) et 46. Additive et idempotente.
--
-- Le décor d'un pays est un HABILLAGE : photo, ambiance, salut, habitants qui
-- posent les épreuves, souvenirs. Aucune règle de jeu n'est touchée.
--
-- Trois règles tiennent ce schéma :
--
-- 1. Rien de déduit n'est stocké : la position du pion, le passeport et le sac
--    se lisent dans `jeu.etape_tour` (`etoiles`, `premiere_reussite_at`,
--    `updated_at`). Le souvenir de rang k est gagné avec k étoiles.
-- 2. Anti-fuite (research R1) : les souvenirs et la langue du salut ne partent
--    qu'avec le bilan de fin d'étape ; une photo rattachée à un site écarte du
--    tirage les épreuves tirées de ce site.
-- 3. Tout média porte son crédit : les CHECK rendent un média sans crédit
--    inexprimable.

BEGIN;

-- ── 1. Habitant ──────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.habitant (
    id                UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    nom               VARCHAR(80)   NOT NULL,
    illustration_url  VARCHAR(500)  NOT NULL,
    alternative       VARCHAR(200)  NOT NULL,
    credit            VARCHAR(300)  NOT NULL,
    source_url        VARCHAR(500),
    generique         BOOLEAN       NOT NULL DEFAULT FALSE,
    created_at        TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    updated_at        TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    deleted_at        TIMESTAMPTZ,
    CONSTRAINT ck_habitant_nom         CHECK (btrim(nom) <> ''),
    CONSTRAINT ck_habitant_alternative CHECK (btrim(alternative) <> ''),
    CONSTRAINT ck_habitant_credit      CHECK (btrim(credit) <> ''),
    CONSTRAINT ck_habitant_source      CHECK (source_url IS NULL OR source_url LIKE 'https://%')
);
-- Au plus un habitant générique actif : c'est le repli des rangs vides.
CREATE UNIQUE INDEX IF NOT EXISTS uq_habitant_generique
    ON jeu.habitant (generique) WHERE generique AND deleted_at IS NULL;

-- ── 2. Décor d'un pays ───────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.decor_pays (
    id                   UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    pays_id              UUID          NOT NULL REFERENCES shared.pays(id) ON DELETE CASCADE,
    photo_url            VARCHAR(500),
    photo_alternative    VARCHAR(200),
    photo_credit         VARCHAR(300),
    photo_source_url     VARCHAR(500),
    site_touristique_id  UUID          REFERENCES country_profile.site_touristique(id) ON DELETE SET NULL,
    son_url              VARCHAR(500),
    son_credit           VARCHAR(300),
    son_source_url       VARCHAR(500),
    salut                VARCHAR(120),
    salut_traduction     VARCHAR(160),
    salut_langue         VARCHAR(80),
    etat                 VARCHAR(12)   NOT NULL DEFAULT 'brouillon',
    publie_at            TIMESTAMPTZ,
    cree_par             UUID          REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    created_at           TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    updated_at           TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    deleted_at           TIMESTAMPTZ,
    CONSTRAINT ck_decor_etat         CHECK (etat IN ('brouillon', 'publie')),
    CONSTRAINT ck_decor_publie       CHECK (etat <> 'publie' OR publie_at IS NOT NULL),
    CONSTRAINT ck_decor_photo_credit CHECK (
        photo_url IS NULL
        OR (photo_credit IS NOT NULL AND btrim(photo_credit) <> ''
            AND photo_alternative IS NOT NULL AND btrim(photo_alternative) <> '')
    ),
    CONSTRAINT ck_decor_son_credit   CHECK (son_url IS NULL OR (son_credit IS NOT NULL AND btrim(son_credit) <> '')),
    -- Un salut sans traduction ne s'affiche pas : on ne l'enregistre pas.
    CONSTRAINT ck_decor_salut        CHECK (salut IS NULL OR (salut_traduction IS NOT NULL AND btrim(salut_traduction) <> '')),
    CONSTRAINT ck_decor_sources      CHECK (
        (photo_source_url IS NULL OR photo_source_url LIKE 'https://%')
        AND (son_source_url IS NULL OR son_source_url LIKE 'https://%')
    )
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_decor_pays ON jeu.decor_pays (pays_id) WHERE deleted_at IS NULL;

-- ── 3. Les trois habitants d'un décor, dans l'ordre où ils se relaient ──────
CREATE TABLE IF NOT EXISTS jeu.decor_habitant (
    decor_id     UUID      NOT NULL REFERENCES jeu.decor_pays(id) ON DELETE CASCADE,
    rang         SMALLINT  NOT NULL,
    habitant_id  UUID      NOT NULL REFERENCES jeu.habitant(id) ON DELETE RESTRICT,
    PRIMARY KEY (decor_id, rang),
    CONSTRAINT ck_decor_habitant_rang CHECK (rang BETWEEN 1 AND 3)
);

-- ── 4. Souvenirs : le rang k est gagné avec k étoiles ───────────────────────
CREATE TABLE IF NOT EXISTS jeu.decor_souvenir (
    id           UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    decor_id     UUID          NOT NULL REFERENCES jeu.decor_pays(id) ON DELETE CASCADE,
    rang         SMALLINT      NOT NULL,
    nom          VARCHAR(80)   NOT NULL,
    image_url    VARCHAR(500)  NOT NULL,
    alternative  VARCHAR(200)  NOT NULL,
    credit       VARCHAR(300)  NOT NULL,
    source_url   VARCHAR(500),
    CONSTRAINT ck_souvenir_rang        CHECK (rang BETWEEN 1 AND 3),
    CONSTRAINT ck_souvenir_nom         CHECK (btrim(nom) <> ''),
    CONSTRAINT ck_souvenir_alternative CHECK (btrim(alternative) <> ''),
    CONSTRAINT ck_souvenir_credit      CHECK (btrim(credit) <> ''),
    CONSTRAINT ck_souvenir_source      CHECK (source_url IS NULL OR source_url LIKE 'https://%'),
    CONSTRAINT uq_souvenir_rang        UNIQUE (decor_id, rang)
);

-- ── 5. L'habitant générique (repli) ──────────────────────────────────────────
-- Son illustration est un fichier du dépôt (`public/images/jeu/habitants/`).
INSERT INTO jeu.habitant (nom, illustration_url, alternative, credit, generique)
SELECT 'Un habitant', '/images/jeu/habitants/generique.svg',
       'Un habitant du pays, souriant, qui vous accueille', 'Équipe UAfricas', TRUE
WHERE NOT EXISTS (SELECT 1 FROM jeu.habitant WHERE generique AND deleted_at IS NULL);

COMMIT;
