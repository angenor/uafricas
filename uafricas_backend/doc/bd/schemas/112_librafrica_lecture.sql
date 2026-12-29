-- ============================================================================
-- 112 : Librafrica, La lecture partagée, Dans ma langue, Avis de recherche
--       (maquette librafrica-v2, étape 9)
-- ============================================================================
--
-- Lecture partagée : de 4 à 20 parts. Une part prise l'est pour 14 jours ;
-- passé ce délai sans ses trois lignes, un autre peut la reprendre.
-- Dans ma langue : une voix d'une minute ou un texte. RIEN ne paraît sans
-- l'accord de l'auteur (`etat = 'acceptee'`), et il peut le reprendre.
-- Avis de recherche : ce que l'on cherche, sans nom ; les pistes ne se lisent
-- que par celui qui cherche.
--
-- Additive et rejouable. À appliquer avant le déploiement. Suppose la 110.
-- ============================================================================

BEGIN;

CREATE TABLE IF NOT EXISTS media_content.librafrica_lecture (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    livre_id    UUID        NOT NULL REFERENCES media_content.livre(id) ON DELETE CASCADE,
    membre_id   UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    pages       SMALLINT    NOT NULL CHECK (pages BETWEEN 4 AND 3000),
    parts       SMALLINT    NOT NULL CHECK (parts BETWEEN 4 AND 20),
    finie_le    TIMESTAMPTZ,                      -- toutes les parts ont leurs lignes
    retire_le   TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (pages >= parts)
);
CREATE INDEX IF NOT EXISTS idx_librafrica_lecture_livre ON media_content.librafrica_lecture (livre_id);

CREATE TABLE IF NOT EXISTS media_content.librafrica_part (
    lecture_id  UUID        NOT NULL REFERENCES media_content.librafrica_lecture(id) ON DELETE CASCADE,
    numero      SMALLINT    NOT NULL CHECK (numero BETWEEN 1 AND 20),
    membre_id   UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    prise_le    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    jusqu_au    TIMESTAMPTZ NOT NULL,
    lignes      TEXT[]      CHECK (cardinality(lignes) = 3),
    lignes_le   TIMESTAMPTZ,
    PRIMARY KEY (lecture_id, numero),
    CHECK ((lignes IS NULL) = (lignes_le IS NULL))
);
CREATE INDEX IF NOT EXISTS idx_librafrica_part_membre ON media_content.librafrica_part (membre_id);

CREATE TABLE IF NOT EXISTS media_content.librafrica_voix (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    livre_id    UUID         NOT NULL REFERENCES media_content.livre(id) ON DELETE CASCADE,
    membre_id   UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    langue      VARCHAR(60)  NOT NULL CHECK (btrim(langue) <> ''),
    texte       VARCHAR(900) CHECK (btrim(texte) <> ''),
    fichier     VARCHAR(80),                      -- sous COFFRE_DIR/librafrica/voix
    duree_s     SMALLINT,
    etat        VARCHAR(10)  NOT NULL DEFAULT 'attente' CHECK (etat IN ('attente', 'acceptee', 'refusee')),
    decide_le   TIMESTAMPTZ,
    masque_le   TIMESTAMPTZ,
    retire_le   TIMESTAMPTZ,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    CHECK (texte IS NOT NULL OR fichier IS NOT NULL OR etat = 'refusee' OR retire_le IS NOT NULL),
    CHECK ((etat = 'attente') = (decide_le IS NULL))
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_librafrica_voix_membre
    ON media_content.librafrica_voix (livre_id, membre_id, LOWER(langue)) WHERE retire_le IS NULL AND etat <> 'refusee';

CREATE TABLE IF NOT EXISTS media_content.librafrica_recherche (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    membre_id   UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    genre       VARCHAR(8)   NOT NULL CHECK (genre IN ('travail', 'etude', 'oeuvre', 'perdu')),
    qui         VARCHAR(4)   NOT NULL CHECK (qui IN ('per', 'mai', 'min', 'uni', 'aso')),
    pays        CHAR(2)      NOT NULL,
    texte       VARCHAR(140) NOT NULL CHECK (btrim(texte) <> ''),
    pourquoi    VARCHAR(160) NOT NULL CHECK (btrim(pourquoi) <> ''),
    retrouve_le TIMESTAMPTZ,
    masque_le   TIMESTAMPTZ,
    retire_le   TIMESTAMPTZ,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_librafrica_recherche_vue
    ON media_content.librafrica_recherche (created_at DESC) WHERE masque_le IS NULL AND retire_le IS NULL;

CREATE TABLE IF NOT EXISTS media_content.librafrica_piste (
    recherche_id UUID         NOT NULL REFERENCES media_content.librafrica_recherche(id) ON DELETE CASCADE,
    membre_id    UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    texte        VARCHAR(400) NOT NULL CHECK (btrim(texte) <> ''),
    created_at   TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (recherche_id, membre_id)
);

COMMIT;
