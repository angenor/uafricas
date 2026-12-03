-- ════════════════════════════════════════════════════════════════════════════
-- 54 — En cuisine : comprendre un plat en le préparant (feature 029)
-- ════════════════════════════════════════════════════════════════════════════
-- Suppose 11i (recettes) et 37. Additive et idempotente : se joue AVANT le
-- déploiement.
--
-- Un plat met en jeu une recette PUBLIÉE des fiches pays : étapes, histoire,
-- photo et crédit restent dans la recette (une seule vérité). Le jeu y ajoute
-- un marché (ingrédients clés et intrus, chacun avec son origine) et des
-- épreuves rattachées à la recette comme source (`type_source =
-- 'recette_culinaire'`), donc retirées d'office si la recette est dépubliée.

BEGIN;

INSERT INTO jeu.module (code, libelle, route, icone, ordre) VALUES
    ('cuisine', 'En cuisine', '/activites/cuisine', 'utensils', 7)
ON CONFLICT (code) DO NOTHING;

-- ── Ingrédients et leur origine ──────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.ingredient (
    id          UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    slug        VARCHAR(60)   NOT NULL UNIQUE,
    nom         VARCHAR(80)   NOT NULL,
    -- `local` : produit d'élevage, de pêche ou de cueillette, sans « origine »
    -- de domestication à raconter.
    region      VARCHAR(16)   NOT NULL,
    origine     TEXT          NOT NULL,
    created_at  TIMESTAMPTZ   NOT NULL DEFAULT NOW(),

    CONSTRAINT ck_ingredient_slug   CHECK (slug ~ '^[a-z0-9-]+$'),
    CONSTRAINT ck_ingredient_region CHECK (region IN ('afrique', 'ameriques', 'asie', 'proche_orient', 'europe', 'local')),
    CONSTRAINT ck_ingredient_origine CHECK (btrim(origine) <> '')
);

-- ── Plats ────────────────────────────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS jeu.plat (
    id          UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    slug        VARCHAR(80)   NOT NULL UNIQUE,
    recette_id  UUID          NOT NULL UNIQUE
                              REFERENCES country_profile.recette_culinaire(id) ON DELETE CASCADE,
    accroche    TEXT          NOT NULL,
    etat        VARCHAR(10)   NOT NULL DEFAULT 'brouillon',
    created_at  TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ   NOT NULL DEFAULT NOW(),

    CONSTRAINT ck_plat_slug CHECK (slug ~ '^[a-z0-9-]+$'),
    CONSTRAINT ck_plat_etat CHECK (etat IN ('brouillon', 'publie', 'retire'))
);

CREATE TABLE IF NOT EXISTS jeu.plat_ingredient (
    plat_id        UUID        NOT NULL REFERENCES jeu.plat(id) ON DELETE CASCADE,
    ingredient_id  UUID        NOT NULL REFERENCES jeu.ingredient(id) ON DELETE RESTRICT,
    -- `cle` : appartient au plat ; `intrus` : posé sur l'étal pour tromper.
    role           VARCHAR(8)  NOT NULL,

    PRIMARY KEY (plat_id, ingredient_id),
    CONSTRAINT ck_plat_ingredient_role CHECK (role IN ('cle', 'intrus'))
);

-- ── Cadre de partie `cuisine` ────────────────────────────────────────────────
-- Ajouté à la liste EN PLACE (même procédé que la 53) : une liste fermée
-- perdrait la valeur d'une migration jouée en parallèle.
DO $$
DECLARE
    def     text;
    valeurs text[];
BEGIN
    SELECT pg_get_constraintdef(oid) INTO def
      FROM pg_constraint
     WHERE conname = 'ck_partie_cadre' AND conrelid = 'jeu.partie'::regclass;
    IF def IS NULL OR position('''cuisine''' IN def) > 0 THEN
        RETURN;
    END IF;
    SELECT array_agg(m[1]) INTO valeurs FROM regexp_matches(def, '''([a-z_]+)''', 'g') AS m;
    valeurs := valeurs || 'cuisine'::text;
    EXECUTE 'ALTER TABLE jeu.partie DROP CONSTRAINT ck_partie_cadre';
    EXECUTE format('ALTER TABLE jeu.partie ADD CONSTRAINT ck_partie_cadre CHECK (cadre IN (%s))',
                   (SELECT string_agg(quote_literal(v), ', ') FROM unnest(valeurs) v));
END $$;

COMMIT;
