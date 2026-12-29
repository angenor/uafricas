-- ============================================================================
-- 106 : Librafrica, le dépôt en trois étapes (maquette librafrica-v2, étape 4)
-- ============================================================================
--
-- Seul l'auteur dépose. L'accord qu'il signe est gardé mot pour mot, avec sa
-- date et son courriel confirmé. Le texte d'un titre déposé ici n'est jamais
-- sous `uploads/` : `fichier` est un nom opaque sous `COFFRE_DIR/librafrica/`,
-- servi par l'API seulement quand l'accès est ouvert au lecteur.
--
-- `media_content.librafrica_en_regle` est la SEULE règle qui dit si l'accord est
-- complet : courriel confirmé, et tous les co-auteurs ont dit oui.
--
-- Additive et rejouable. À appliquer avant le déploiement. Suppose la 105.
-- ============================================================================

BEGIN;

ALTER TABLE media_content.livre
    ADD COLUMN IF NOT EXISTS fichier         VARCHAR(60),   -- nom opaque, jamais une adresse
    ADD COLUMN IF NOT EXISTS fichier_mime    VARCHAR(100),
    ADD COLUMN IF NOT EXISTS ouvert_a        VARCHAR(10),   -- vide = titre d'avant l'étape 4
    ADD COLUMN IF NOT EXISTS ouvert_le       DATE,
    ADD COLUMN IF NOT EXISTS telechargement  VARCHAR(10) NOT NULL DEFAULT 'non',
    ADD COLUMN IF NOT EXISTS usages          TEXT[]      NOT NULL DEFAULT '{}';

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ck_livre_ouvert_a') THEN
        ALTER TABLE media_content.livre
            ADD CONSTRAINT ck_livre_ouvert_a
                CHECK (ouvert_a IN ('lire', 'demande', 'fiche', 'membres', 'date', 'personnes')),
            ADD CONSTRAINT ck_livre_ouvert_le
                CHECK (ouvert_a IS DISTINCT FROM 'date' OR ouvert_le IS NOT NULL),
            -- « Oui, le fichier » suppose que tout le monde peut lire.
            ADD CONSTRAINT ck_livre_telechargement
                CHECK (telechargement IN ('non', 'demande', 'protegee')
                       OR (telechargement = 'fichier' AND ouvert_a = 'lire')),
            ADD CONSTRAINT ck_livre_usages
                CHECK (usages <@ ARRAY['impr', 'cours', 'trad', 'audio', 'ia']);
    END IF;
END $$;

-- Une ligne par accord signé. Changer ses choix, c'est signer un nouvel accord :
-- l'ancien reste, `remplace_le` dit jusqu'à quand il a valu.
CREATE TABLE IF NOT EXISTS media_content.librafrica_depot (
    id                    UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    livre_id              UUID         NOT NULL REFERENCES media_content.livre(id) ON DELETE CASCADE,
    membre_id             UUID         NOT NULL REFERENCES iam.utilisateur(id),
    numero                VARCHAR(20)  NOT NULL UNIQUE,
    qui                   VARCHAR(10)  NOT NULL CHECK (qui IN ('seul', 'ensemble')),
    nom_signe             VARCHAR(160) NOT NULL CHECK (btrim(nom_signe) <> ''),
    courriel              VARCHAR(254) NOT NULL,
    courriel_confirme_le  TIMESTAMPTZ,
    empreinte             CHAR(64)     NOT NULL,
    version               VARCHAR(20)  NOT NULL,
    accord                JSONB        NOT NULL,   -- le texte exact, tel que lu
    signe_le              TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    remplace_le           TIMESTAMPTZ
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_librafrica_depot_courant
    ON media_content.librafrica_depot (livre_id) WHERE remplace_le IS NULL;
CREATE INDEX IF NOT EXISTS idx_librafrica_depot_membre
    ON media_content.librafrica_depot (membre_id, signe_le DESC);

CREATE TABLE IF NOT EXISTS media_content.librafrica_coauteur (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    depot_id      UUID         NOT NULL REFERENCES media_content.librafrica_depot(id) ON DELETE CASCADE,
    courriel      VARCHAR(254) NOT NULL,
    jeton_hash    CHAR(64)     NOT NULL UNIQUE,   -- le lien reçu par courriel, haché
    envois        SMALLINT     NOT NULL DEFAULT 1,
    envoye_le     TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    reponse       VARCHAR(3)   CHECK (reponse IN ('oui', 'non')),
    nom_signe     VARCHAR(160),
    accord        JSONB,
    repondu_le    TIMESTAMPTZ,
    UNIQUE (depot_id, courriel),
    CHECK (reponse IS DISTINCT FROM 'oui' OR (nom_signe IS NOT NULL AND accord IS NOT NULL AND repondu_le IS NOT NULL))
);

-- « Personnes choisies » : un courriel vérifié de compte ouvre le texte.
CREATE TABLE IF NOT EXISTS media_content.librafrica_lecteur (
    livre_id   UUID         NOT NULL REFERENCES media_content.livre(id) ON DELETE CASCADE,
    courriel   VARCHAR(254) NOT NULL,
    PRIMARY KEY (livre_id, courriel)
);

CREATE TABLE IF NOT EXISTS media_content.librafrica_code (
    id          UUID PRIMARY KEY,
    depot_id    UUID        NOT NULL REFERENCES media_content.librafrica_depot(id) ON DELETE CASCADE,
    code_hash   CHAR(64)    NOT NULL,
    essais      SMALLINT    NOT NULL DEFAULT 0,
    expire_at   TIMESTAMPTZ NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_librafrica_code_depot ON media_content.librafrica_code (depot_id, created_at DESC);

-- « Inviter l'auteur » : le courriel d'un tiers n'est gardé que haché, pour ne
-- pas lui écrire deux fois.
CREATE TABLE IF NOT EXISTS media_content.librafrica_invitation (
    courriel_hash  CHAR(64)    PRIMARY KEY,
    membre_id      UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE OR REPLACE FUNCTION media_content.librafrica_en_regle(p_livre UUID) RETURNS BOOLEAN
LANGUAGE sql STABLE AS $$
    SELECT EXISTS (
        SELECT 1 FROM media_content.librafrica_depot d
         WHERE d.livre_id = p_livre AND d.remplace_le IS NULL AND d.courriel_confirme_le IS NOT NULL
           AND (d.qui = 'seul' OR EXISTS (SELECT 1 FROM media_content.librafrica_coauteur c WHERE c.depot_id = d.id))
           AND NOT EXISTS (SELECT 1 FROM media_content.librafrica_coauteur c
                            WHERE c.depot_id = d.id AND c.reponse IS DISTINCT FROM 'oui'))
$$;

COMMIT;
