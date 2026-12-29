-- ============================================================================
-- 114 : Librafrica, Les notices des dépôts ouverts (maquette librafrica-v2, étape 11)
-- ============================================================================
--
-- Une notice : titre, auteur, année, établissement et LIEN. Aucune colonne ne
-- peut porter un fichier ni un résumé : les textes restent dans leur dépôt.
-- Rien ici n'est public. Une notice se propose à son auteur au moment où il
-- partage son travail, ou sert à l'équipe à préparer une fiche en brouillon
-- (`ck_livre_accord_auteur` interdit toujours de la publier à sa place).
--
-- Additive et rejouable. À appliquer avant le déploiement. Suppose la 105.
-- ============================================================================

BEGIN;

CREATE TABLE IF NOT EXISTS media_content.librafrica_notice (
    id             UUID          PRIMARY KEY DEFAULT gen_random_uuid(),
    source         VARCHAR(40)   NOT NULL,
    lien           VARCHAR(500)  NOT NULL,
    titre          VARCHAR(500)  NOT NULL,
    auteurs        VARCHAR(300)  NOT NULL,
    annee          SMALLINT      NOT NULL,
    type_cle       VARCHAR(20)   REFERENCES media_content.librafrica_type(cle),
    etablissement  VARCHAR(200),
    pays           CHAR(2)[]     NOT NULL DEFAULT '{}',
    -- La fiche que l'équipe en a préparée.
    livre_id       UUID          REFERENCES media_content.livre(id) ON DELETE SET NULL,
    created_at     TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    -- « Wadé, Aboubacry » → « wade aboubacry » : pour retrouver un auteur par son nom.
    auteurs_nets   TEXT GENERATED ALWAYS AS (
        ' ' || btrim(regexp_replace(regexp_replace(LOWER(normalize(auteurs, NFD)), '[\u0300-\u036f]', '', 'g'), '[^a-z]+', ' ', 'g')) || ' '
    ) STORED,
    CONSTRAINT uq_librafrica_notice_lien UNIQUE (lien),
    CONSTRAINT ck_librafrica_notice_lien CHECK (lien ~ '^https://' AND lien !~* '\.(pdf|docx?|epub|odt|zip)([?#]|$)')
);
CREATE INDEX IF NOT EXISTS idx_librafrica_notice_pays ON media_content.librafrica_notice USING GIN (pays);

COMMIT;
