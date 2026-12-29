-- ============================================================================
-- 116 : Librafrica, réponse privée et mercis (maquette librafrica-v2, étape 13)
-- ============================================================================
--
-- Réponse privée : l'auteur ouvre son texte à la SEULE personne qui l'a demandé
-- (`librafrica_recherche.membre_id`). `librafrica_reponse_ouverte` est la seule
-- règle : elle est relue à chaque lecture, l'adresse seule n'ouvre rien.
-- Reprise ou échue, le fichier est effacé et les copies se ferment.
-- Avec tous : la réponse est un titre de la bibliothèque (`livre_id`), déposé
-- et signé comme les autres.
-- Mercis : cinq visages, un de chaque par personne et par titre ou réponse ;
-- le compte n'est montré qu'à l'auteur.
--
-- Additive et rejouable. À appliquer avant le déploiement. Suppose la 115.
-- ============================================================================

BEGIN;

CREATE TABLE IF NOT EXISTS media_content.librafrica_reponse (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    recherche_id UUID         NOT NULL REFERENCES media_content.librafrica_recherche(id) ON DELETE CASCADE,
    membre_id    UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,  -- l'auteur
    livre_id     UUID         REFERENCES media_content.livre(id) ON DELETE CASCADE,       -- avec tous
    titre        VARCHAR(300) NOT NULL CHECK (btrim(titre) <> ''),
    fichier      VARCHAR(80),                      -- sous COFFRE_DIR/librafrica ; vide une fois effacé
    fichier_mime VARCHAR(100),
    forme        VARCHAR(10),
    copie        BOOLEAN      NOT NULL DEFAULT FALSE,
    jusqu_au     TIMESTAMPTZ,                      -- vide : sans limite
    accord       JSONB,                            -- la phrase signée, le nom, la date, l'empreinte
    annonce_le   TIMESTAMPTZ,                      -- la personne a été prévenue
    reprise_le   TIMESTAMPTZ,
    created_at   TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    -- Aucun partage privé sans accord signé.
    CHECK ((livre_id IS NULL) = (accord IS NOT NULL)),
    CHECK (livre_id IS NULL OR fichier IS NULL)
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_librafrica_reponse_membre
    ON media_content.librafrica_reponse (recherche_id, membre_id) WHERE reprise_le IS NULL;
CREATE INDEX IF NOT EXISTS idx_librafrica_reponse_membre ON media_content.librafrica_reponse (membre_id);

-- Le lecteur est celui qui a demandé, et personne d'autre.
CREATE OR REPLACE FUNCTION media_content.librafrica_reponse_ouverte(p_reponse UUID, p_membre UUID)
RETURNS BOOLEAN LANGUAGE sql STABLE AS $$
    SELECT EXISTS (
        SELECT 1 FROM media_content.librafrica_reponse r
          JOIN media_content.librafrica_recherche x ON x.id = r.recherche_id
          JOIN iam.utilisateur a ON a.id = r.membre_id AND a.deleted_at IS NULL
         WHERE r.id = p_reponse AND r.fichier IS NOT NULL AND r.reprise_le IS NULL
           AND (r.jusqu_au IS NULL OR r.jusqu_au > NOW())
           AND p_membre IN (x.membre_id, r.membre_id));
$$;

-- Une copie protégée vient d'un titre ou d'une réponse privée.
ALTER TABLE media_content.librafrica_copie ALTER COLUMN livre_id DROP NOT NULL;
ALTER TABLE media_content.librafrica_copie
    ADD COLUMN IF NOT EXISTS reponse_id UUID REFERENCES media_content.librafrica_reponse(id) ON DELETE CASCADE;
ALTER TABLE media_content.librafrica_copie DROP CONSTRAINT IF EXISTS ck_librafrica_copie_source;
ALTER TABLE media_content.librafrica_copie
    ADD CONSTRAINT ck_librafrica_copie_source CHECK (num_nonnulls(livre_id, reponse_id) = 1);
CREATE UNIQUE INDEX IF NOT EXISTS uq_librafrica_copie_reponse
    ON media_content.librafrica_copie (reponse_id, membre_id) WHERE fermee_le IS NULL;

CREATE TABLE IF NOT EXISTS media_content.librafrica_merci (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    membre_id  UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    livre_id   UUID        REFERENCES media_content.livre(id) ON DELETE CASCADE,
    reponse_id UUID        REFERENCES media_content.librafrica_reponse(id) ON DELETE CASCADE,
    visage     VARCHAR(6)  NOT NULL CHECK (visage IN ('merci', 'bravo', 'coeur', 'idee', 'utile')),
    repris_le  TIMESTAMPTZ,                        -- gardé : l'auteur n'est prévenu qu'une fois
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (num_nonnulls(livre_id, reponse_id) = 1)
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_librafrica_merci_livre
    ON media_content.librafrica_merci (livre_id, membre_id, visage) WHERE livre_id IS NOT NULL;
CREATE UNIQUE INDEX IF NOT EXISTS uq_librafrica_merci_reponse
    ON media_content.librafrica_merci (reponse_id, membre_id, visage) WHERE reponse_id IS NOT NULL;

COMMIT;
