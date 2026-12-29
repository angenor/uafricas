-- ============================================================================
-- 115 : Librafrica v2, étape 12 : « Avant de lancer une étude »
-- ============================================================================
-- Un territoire prépare un projet : il lit les études que ses voisins ont
-- partagées, compose son cahier des charges et écrit à ceux qui préparent la
-- même. Librafrica met en contact ; elle ne tient aucun contrat.
--
-- `livre.projet` sert à tous les titres : une étude commandée se compare, un
-- autre travail paraît dans « Des recherches utiles aussi ». `livre.chiffres`
-- est écrit par l'auteur : [{"nom": "Longueur", "valeur": "18,4 km"}]. Un chiffre
-- absent n'a pas de ligne ; l'écran écrit « Non indiqué ».
--
-- Additive et rejouable. À appliquer avant le déploiement. Suppose la 109.
-- ============================================================================

BEGIN;

CREATE TABLE IF NOT EXISTS media_content.librafrica_projet (
    cle     VARCHAR(20) PRIMARY KEY,
    nom     VARCHAR(80) NOT NULL,
    ordre   SMALLINT    NOT NULL
);
INSERT INTO media_content.librafrica_projet (cle, nom, ordre) VALUES
    ('loi', 'Loi ou plan national', 1),
    ('route', 'Route ou pont', 2),
    ('bus', 'Bus et transport', 3),
    ('pluie', 'Eaux de pluie', 4),
    ('eau', 'Eau potable', 5),
    ('dechets', 'Déchets et toilettes', 6),
    ('marche', 'Marché', 7),
    ('plan', 'Plan de ville', 8),
    ('energie', 'Électricité', 9),
    ('bati', 'École ou centre de santé', 10),
    ('agri', 'Barrage, terres agricoles', 11),
    ('autre', 'Un autre projet', 12)
ON CONFLICT (cle) DO NOTHING;

ALTER TABLE media_content.livre
    ADD COLUMN IF NOT EXISTS chiffres JSONB NOT NULL DEFAULT '[]';

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'fk_livre_projet') THEN
        ALTER TABLE media_content.livre
            ADD CONSTRAINT fk_livre_projet FOREIGN KEY (projet) REFERENCES media_content.librafrica_projet(cle),
            ADD CONSTRAINT ck_livre_chiffres CHECK (jsonb_typeof(chiffres) = 'array');
    END IF;
END $$;
CREATE INDEX IF NOT EXISTS idx_livre_projet ON media_content.livre (projet) WHERE projet IS NOT NULL;

-- Un projet annoncé : qui, où, quoi, quand, avec quels autres territoires.
CREATE TABLE IF NOT EXISTS media_content.librafrica_annonce (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    membre_id   UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    qui         VARCHAR(120) NOT NULL CHECK (btrim(qui) <> ''),
    projet      VARCHAR(20)  NOT NULL REFERENCES media_content.librafrica_projet(cle),
    pays        CHAR(2)      NOT NULL REFERENCES media_content.librafrica_territoire(code),
    associes    TEXT[]       NOT NULL DEFAULT '{}' CHECK (cardinality(associes) <= 10),
    prevu_le    DATE         NOT NULL CHECK (EXTRACT(DAY FROM prevu_le) = 1),   -- un mois
    masque_le   TIMESTAMPTZ,
    retire_le   TIMESTAMPTZ,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS idx_librafrica_annonce_projet
    ON media_content.librafrica_annonce (projet, prevu_le) WHERE retire_le IS NULL AND masque_le IS NULL;

-- « Entrer en contact » (une fois par annonce) et « Parler à ceux qui l'ont
-- commandée » : la trace seule ; le message est dans la messagerie des deux
-- personnes, pas ici.
CREATE TABLE IF NOT EXISTS media_content.librafrica_contact (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    membre_id   UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    annonce_id  UUID        REFERENCES media_content.librafrica_annonce(id) ON DELETE CASCADE,
    livre_id    UUID        REFERENCES media_content.livre(id) ON DELETE CASCADE,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (num_nonnulls(annonce_id, livre_id) = 1),
    CONSTRAINT uq_librafrica_contact_annonce UNIQUE (annonce_id, membre_id)
);
CREATE INDEX IF NOT EXISTS idx_librafrica_contact_membre ON media_content.librafrica_contact (membre_id, created_at);

COMMIT;
