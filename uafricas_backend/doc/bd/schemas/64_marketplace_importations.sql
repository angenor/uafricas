-- ════════════════════════════════════════════════════════════════════════════
-- Migration 64 — AfroZMarket : ce que chaque pays achète au reste de l'Afrique
-- ════════════════════════════════════════════════════════════════════════════
-- Additive et rejouable. Pendant de `filiere_pays` (ce qu'un pays vend) : les
-- importations AFRICAINES d'un pays, classées et rangées dans les filières,
-- avec leur valeur annuelle moyenne et leurs premiers fournisseurs africains.
-- Sert l'onglet « Ce qu'il achète » de la page pays, le guichet « Je veux
-- vendre X de A vers B » et les pages filières.
--
-- Données semées par seeds/025_zlecaf_importations.sql (BACI du CEPII via
-- l'OEC). `fournisseurs` : [{"iso3": "CIV", "part": 41}, …], parts en % de
-- la valeur ; le code ISO3 est la clé naturelle de shared.pays.

CREATE TABLE IF NOT EXISTS marketplace.importation_pays (
    id            UUID          PRIMARY KEY DEFAULT uuid_generate_v4(),
    pays_id       UUID          NOT NULL REFERENCES shared.pays(id),
    filiere_id    UUID          NOT NULL REFERENCES marketplace.filiere(id) ON DELETE CASCADE,
    rang          SMALLINT      NOT NULL,
    -- Millions de dollars courants par an, moyenne de la période.
    valeur_musd   NUMERIC(10,1) NOT NULL,
    periode       VARCHAR(20)   NOT NULL,
    fournisseurs  JSONB         NOT NULL DEFAULT '[]'::jsonb,
    updated_at    TIMESTAMPTZ   NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_importation_pays UNIQUE (pays_id, filiere_id),
    CONSTRAINT ck_importation_rang CHECK (rang >= 1),
    CONSTRAINT ck_importation_valeur CHECK (valeur_musd >= 0),
    CONSTRAINT ck_importation_fournisseurs CHECK (jsonb_typeof(fournisseurs) = 'array')
);
CREATE INDEX IF NOT EXISTS idx_importation_pays ON marketplace.importation_pays(pays_id, rang);
CREATE INDEX IF NOT EXISTS idx_importation_filiere ON marketplace.importation_pays(filiere_id);
