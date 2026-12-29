-- ============================================================================
-- 110 : Librafrica, Deviner, En mots simples, La minute la plus claire,
--       Est-ce encore vrai ? (maquette librafrica-v2, étape 8)
-- ============================================================================
--
-- `livre.deviner` existe depuis la 105 ; `en_clair` porte la phrase savante et
-- ses trois traductions. Les deux sont facultatifs, et l'auteur les corrige.
--
-- « Est-ce encore vrai ? » : un avis par membre, par titre et par année. Les
-- avis se montrent à côté du travail et ne changent jamais son texte.
-- « La minute la plus claire » : un vote par membre, par paire et par mois.
--
-- Additive et rejouable. À appliquer avant le déploiement. Suppose la 109.
-- ============================================================================

BEGIN;

ALTER TABLE media_content.livre
    ADD COLUMN IF NOT EXISTS en_clair JSONB;      -- {phrase, juste, fort, cote}

CREATE TABLE IF NOT EXISTS media_content.librafrica_avis (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    livre_id    UUID        NOT NULL REFERENCES media_content.livre(id) ON DELETE CASCADE,
    membre_id   UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    annee       SMALLINT    NOT NULL,
    avis        VARCHAR(3)  NOT NULL CHECK (avis IN ('oui', 'non', 'nsp')),
    texte       VARCHAR(300) CHECK (btrim(texte) <> ''),   -- ce qui a changé
    masque_le   TIMESTAMPTZ,
    retire_le   TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_librafrica_avis_par_an UNIQUE (livre_id, membre_id, annee)
);

CREATE TABLE IF NOT EXISTS media_content.librafrica_vote (
    membre_id   UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    mois        DATE        NOT NULL CHECK (EXTRACT(DAY FROM mois) = 1),
    livre_a     UUID        NOT NULL REFERENCES media_content.livre(id) ON DELETE CASCADE,
    livre_b     UUID        NOT NULL REFERENCES media_content.livre(id) ON DELETE CASCADE,
    choix       UUID        NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (membre_id, mois, livre_a, livre_b),
    CHECK (livre_a < livre_b),                    -- une paire n'a qu'une écriture
    CHECK (choix IN (livre_a, livre_b))
);
CREATE INDEX IF NOT EXISTS idx_librafrica_vote_mois ON media_content.librafrica_vote (mois);

COMMIT;
