-- ════════════════════════════════════════════════════════════════════════════
-- Migration 62 — AfroZMarket : fiches publiques de l'annuaire de la ZLECAf
-- ════════════════════════════════════════════════════════════════════════════
-- Additive, rejouable. Suppose la migration 56.
--
-- L'annuaire ne se remplissait que par les inscriptions des organisations : en
-- production, il s'ouvrait vide dans chaque pays. Les institutions publiques
-- (ministère du commerce, chambre de commerce) sont semées depuis leurs sources
-- officielles par `seeds/024_zlecaf_institutions.sql`, et marquées comme telles :
--
--   origine = 'inscription' : fiche remplie et tenue par l'organisation, vérifiée
--                             par l'équipe (cas de toutes les fiches existantes) ;
--   origine = 'publique'    : fiche rédigée par l'équipe d'après une source
--                             officielle (`source_url`), que l'organisation n'a
--                             pas encore reprise.
--
-- Une fiche publique ne se présente jamais comme « vérifiée par l'organisation ».
-- ════════════════════════════════════════════════════════════════════════════

ALTER TABLE marketplace.acteur_zlecaf
    ADD COLUMN IF NOT EXISTS origine    VARCHAR(12)  NOT NULL DEFAULT 'inscription',
    ADD COLUMN IF NOT EXISTS source_url VARCHAR(500);

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ck_acteur_origine') THEN
        ALTER TABLE marketplace.acteur_zlecaf
            ADD CONSTRAINT ck_acteur_origine CHECK (origine IN ('inscription', 'publique'));
    END IF;
    -- Une fiche publique cite toujours sa source.
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ck_acteur_source') THEN
        ALTER TABLE marketplace.acteur_zlecaf
            ADD CONSTRAINT ck_acteur_source CHECK (origine <> 'publique' OR source_url ~ '^https?://');
    END IF;
END $$;

-- Le seed se rejoue sans doublon : une institution par (pays, type, nom).
CREATE UNIQUE INDEX IF NOT EXISTS uq_acteur_publique
    ON marketplace.acteur_zlecaf (pays_id, type_acteur, nom)
    WHERE origine = 'publique' AND deleted_at IS NULL;
