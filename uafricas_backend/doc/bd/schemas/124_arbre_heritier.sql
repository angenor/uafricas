-- ════════════════════════════════════════════════════════════════════════════
-- 124 : Rootstree, la personne qui héritera de l'arbre
-- ════════════════════════════════════════════════════════════════════════════
-- Additive et rejouable. Suppose la migration 23.
-- Une désignation seulement : elle ne donne aucun accès, et personne n'est prévenu.

CREATE TABLE IF NOT EXISTS arbre_genealogique.heritiers (
    arbre_id    UUID         PRIMARY KEY REFERENCES arbre_genealogique.arbres (id) ON DELETE CASCADE,
    nom         VARCHAR(255) NOT NULL,
    email       VARCHAR(255) NOT NULL,
    designe_le  TIMESTAMPTZ  NOT NULL DEFAULT NOW()
);

COMMENT ON TABLE arbre_genealogique.heritiers IS
    'Personne choisie par le membre pour recevoir son arbre. Aucun accès avant la remise.';
