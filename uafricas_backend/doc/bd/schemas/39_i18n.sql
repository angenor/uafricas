-- ============================================================================
--  39 — INTERNATIONALISATION DU FRONT-OFFICE (feature 015)
-- ============================================================================
--
--  Catalogue clé → valeur administrable, dans le schéma `shared` :
--
--  1. `langue`          : langues proposées ; une seule par défaut (`fr`), la
--                         langue source et de repli. Une nouvelle langue
--                         s'ajoute depuis le back-office, sans redéploiement.
--  2. `cle_traduction`  : le catalogue des clés, avec le texte français
--                         d'origine (`valeur_source`) qui fait référence.
--  3. `traduction`      : la valeur d'une clé dans une langue. La valeur `fr`
--                         servie est COALESCE(traduction fr, valeur_source) :
--                         une ligne `fr` n'existe que si le texte d'origine a
--                         été corrigé au back-office.
--
--  Les clés et valeurs sont semées par un second fichier GÉNÉRÉ
--  (39b_i18n_seed.sql, `ON CONFLICT DO NOTHING` : une valeur corrigée au
--  back-office n'est jamais écrasée).
--
--  Additive et rejouable : `IF NOT EXISTS`, `DROP … IF EXISTS` avant chaque
--  contrainte et trigger, `ON CONFLICT DO NOTHING`.
--
--  Spécification : specs/015-i18n/plan.md.
-- ============================================================================


-- ════════════════════════════════════════════════════════════════════════════
-- 1. LANGUE
-- ════════════════════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS shared.langue (
    code           VARCHAR(10)  PRIMARY KEY,
    -- Libellé en français, pour le back-office (« Anglais »).
    libelle        VARCHAR(80)  NOT NULL,
    -- Libellé dans la langue elle-même, affiché dans le sélecteur (« English »).
    libelle_natif  VARCHAR(80)  NOT NULL,
    direction      VARCHAR(3)   NOT NULL DEFAULT 'ltr',
    actif          BOOLEAN      NOT NULL DEFAULT FALSE,
    est_defaut     BOOLEAN      NOT NULL DEFAULT FALSE,
    ordre          INTEGER      NOT NULL DEFAULT 0,
    created_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    deleted_at     TIMESTAMPTZ  NULL
);

-- Code BCP-47 court : « fr », « pt », « fr-CA ».
ALTER TABLE shared.langue DROP CONSTRAINT IF EXISTS ck_langue_code;
ALTER TABLE shared.langue ADD CONSTRAINT ck_langue_code
    CHECK (code ~ '^[a-z]{2,3}(-[A-Z]{2})?$');

ALTER TABLE shared.langue DROP CONSTRAINT IF EXISTS ck_langue_direction;
ALTER TABLE shared.langue ADD CONSTRAINT ck_langue_direction
    CHECK (direction IN ('ltr', 'rtl'));

-- Libellés non vides : un NOT NULL laisserait passer une chaîne d'espaces.
ALTER TABLE shared.langue DROP CONSTRAINT IF EXISTS ck_langue_libelles;
ALTER TABLE shared.langue ADD CONSTRAINT ck_langue_libelles
    CHECK (btrim(libelle) <> '' AND btrim(libelle_natif) <> '');

-- La langue par défaut est toujours active : c'est le repli de tout le site.
ALTER TABLE shared.langue DROP CONSTRAINT IF EXISTS ck_langue_defaut_active;
ALTER TABLE shared.langue ADD CONSTRAINT ck_langue_defaut_active
    CHECK (NOT est_defaut OR (actif AND deleted_at IS NULL));

-- Au plus UNE langue par défaut.
CREATE UNIQUE INDEX IF NOT EXISTS idx_uq_langue_defaut
    ON shared.langue (est_defaut) WHERE est_defaut;

CREATE INDEX IF NOT EXISTS idx_langue_actives
    ON shared.langue (ordre) WHERE actif AND deleted_at IS NULL;


-- ════════════════════════════════════════════════════════════════════════════
-- 2. CATALOGUE DES CLÉS
-- ════════════════════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS shared.cle_traduction (
    -- « media.tele.vedette.titre » : module puis chemin, sans accents.
    cle            VARCHAR(200) PRIMARY KEY,
    -- Premier segment de la clé (= nom du fichier JSON du bundle).
    module         VARCHAR(60)  NOT NULL,
    -- Contexte pour le traducteur.
    description    TEXT         NULL,
    -- Texte français d'origine (référence).
    valeur_source  TEXT         NOT NULL,
    created_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

ALTER TABLE shared.cle_traduction DROP CONSTRAINT IF EXISTS ck_cle_traduction_format;
ALTER TABLE shared.cle_traduction ADD CONSTRAINT ck_cle_traduction_format
    CHECK (cle ~ '^[a-z0-9_]+(\.[a-zA-Z0-9_]+)+$');

-- Le module EST le premier segment : jamais deux sources de vérité.
ALTER TABLE shared.cle_traduction DROP CONSTRAINT IF EXISTS ck_cle_traduction_module;
ALTER TABLE shared.cle_traduction ADD CONSTRAINT ck_cle_traduction_module
    CHECK (module = split_part(cle, '.', 1));

CREATE INDEX IF NOT EXISTS idx_cle_traduction_module
    ON shared.cle_traduction (module);


-- ════════════════════════════════════════════════════════════════════════════
-- 3. TRADUCTION
-- ════════════════════════════════════════════════════════════════════════════

CREATE TABLE IF NOT EXISTS shared.traduction (
    cle            VARCHAR(200) NOT NULL
                   REFERENCES shared.cle_traduction (cle) ON DELETE CASCADE ON UPDATE CASCADE,
    langue_code    VARCHAR(10)  NOT NULL
                   REFERENCES shared.langue (code) ON UPDATE CASCADE,
    valeur         TEXT         NOT NULL,
    modifie_par    UUID         NULL REFERENCES iam.utilisateur (id),
    created_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (cle, langue_code)
);

-- Une valeur vide n'est pas une traduction : l'API la SUPPRIME (repli fr).
ALTER TABLE shared.traduction DROP CONSTRAINT IF EXISTS ck_traduction_valeur;
ALTER TABLE shared.traduction ADD CONSTRAINT ck_traduction_valeur
    CHECK (btrim(valeur) <> '');

-- Lecture du dictionnaire d'une langue (`/api/i18n/messages/{code}`).
CREATE INDEX IF NOT EXISTS idx_traduction_langue
    ON shared.traduction (langue_code);


-- ════════════════════════════════════════════════════════════════════════════
-- 4. TRIGGERS updated_at (fonction de 02_fonctions.sql)
-- ════════════════════════════════════════════════════════════════════════════

DROP TRIGGER IF EXISTS trg_langue_updated_at ON shared.langue;
CREATE TRIGGER trg_langue_updated_at
    BEFORE UPDATE ON shared.langue
    FOR EACH ROW EXECUTE FUNCTION shared.trigger_set_updated_at();

DROP TRIGGER IF EXISTS trg_cle_traduction_updated_at ON shared.cle_traduction;
CREATE TRIGGER trg_cle_traduction_updated_at
    BEFORE UPDATE ON shared.cle_traduction
    FOR EACH ROW EXECUTE FUNCTION shared.trigger_set_updated_at();

DROP TRIGGER IF EXISTS trg_traduction_updated_at ON shared.traduction;
CREATE TRIGGER trg_traduction_updated_at
    BEFORE UPDATE ON shared.traduction
    FOR EACH ROW EXECUTE FUNCTION shared.trigger_set_updated_at();


-- ════════════════════════════════════════════════════════════════════════════
-- 5. SEED — langues livrées
-- ════════════════════════════════════════════════════════════════════════════

INSERT INTO shared.langue (code, libelle, libelle_natif, direction, actif, est_defaut, ordre) VALUES
    ('fr', 'Français', 'Français', 'ltr', TRUE, TRUE,  0),
    ('en', 'Anglais',  'English',  'ltr', TRUE, FALSE, 1)
ON CONFLICT (code) DO NOTHING;


-- ════════════════════════════════════════════════════════════════════════════
-- 6. HABILITATION DU BACK-OFFICE
-- ════════════════════════════════════════════════════════════════════════════
-- 04h donne au rôle `admin` les permissions existant AU MOMENT où il
-- s'exécute : une permission créée après lui n'y va pas seule, d'où le
-- rattachement explicite aux deux rôles.

INSERT INTO iam.permission (nom, slug, type_ressource, action) VALUES
    ('Gérer les traductions de l''interface', 'i18n.gerer', 'i18n', 'gerer')
ON CONFLICT (slug) DO NOTHING;

INSERT INTO iam.role_permission (role_id, permission_id)
SELECT r.id, p.id
  FROM iam.role r, iam.permission p
 WHERE r.slug IN ('super_admin', 'admin') AND p.slug = 'i18n.gerer'
ON CONFLICT (role_id, permission_id) DO NOTHING;
