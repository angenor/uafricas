-- ============================================================================
--  En cuisine : fiches des ingrédients (photo, climat, producteurs, propriétés)
-- ============================================================================
--
--  Additive et rejouable. Un ingrédient n'avait qu'un nom, une région et une
--  phrase d'origine : l'étal du marché n'affichait que des étiquettes. Chaque
--  ingrédient gagne une photo créditée et une fiche consultable après le panier
--  et sur /activites/cuisine/ingredients/{slug}.
--
--  Contenu : seeds/025_jeu_ingredients_fiches.sql (GÉNÉRÉ), photos servies par
--  le frontend sous /medias-cuisine/.
-- ============================================================================

BEGIN;

ALTER TABLE jeu.ingredient
    ADD COLUMN IF NOT EXISTS photo_url         VARCHAR(500),
    ADD COLUMN IF NOT EXISTS credit_photo      VARCHAR(250),
    ADD COLUMN IF NOT EXISTS source_photo_url  VARCHAR(500),
    ADD COLUMN IF NOT EXISTS nom_scientifique  VARCHAR(160),
    -- « Langue : mot », dans l'ordre d'affichage.
    ADD COLUMN IF NOT EXISTS noms_locaux       TEXT[]       NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS climat            TEXT,
    -- Codes ISO2 des principaux pays producteurs d'Afrique, du plus grand au
    -- plus petit ; vide quand l'Afrique en produit peu (curcuma, curry…).
    ADD COLUMN IF NOT EXISTS producteurs       TEXT[]       NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS proprietes        TEXT,
    ADD COLUMN IF NOT EXISTS usages            TEXT,
    ADD COLUMN IF NOT EXISTS sources           TEXT[]       NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS updated_at        TIMESTAMPTZ  NOT NULL DEFAULT NOW();

-- Une photo sans crédit ne se publie pas (même règle que les fiches pays).
DO $$ BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ck_ingredient_credit_photo') THEN
        ALTER TABLE jeu.ingredient ADD CONSTRAINT ck_ingredient_credit_photo
            CHECK (photo_url IS NULL OR btrim(COALESCE(credit_photo, '')) <> '');
    END IF;
END $$;

COMMIT;
