-- ════════════════════════════════════════════════════════════════════════════
-- Migration 63 — AfroZMarket : annonces rattachées à une filière, offres et demandes
-- ════════════════════════════════════════════════════════════════════════════
-- Additive, rejouable. Suppose les migrations 05 et 56. Se joue AVANT le
-- déploiement : l'ancien code ignore les deux colonnes.
--
-- Étape 2 de la refonte d'AfroZMarket (documentations/afrozmarket-refonte-2026-12-13.html) :
--
--   sens       : 'offre'   = « Je vends » (toutes les annonces existantes) ;
--                'demande' = « Je cherche » : un acheteur dit ce qu'il veut
--                acheter (20 t d'anacarde par mois…). Une demande n'exige ni
--                photo ni prix ; le prix éventuel est un budget.
--   filiere_id : la filière de la ZLECAf de l'annonce (cacao, textile…), pour
--                qu'elle paraisse sur la page du pays et sur la carte de la
--                filière. Facultative : les annonces entre particuliers
--                (voitures, immobilier) n'en ont pas.
--
-- « Vendeur vérifié » n'est PAS une colonne : il se calcule à la lecture (l'auteur
-- tient une fiche publiée de l'annuaire), pour qu'une fiche suspendue retire le
-- badge de toutes ses annonces sans rien réécrire.
-- ════════════════════════════════════════════════════════════════════════════

BEGIN;

ALTER TABLE marketplace.annonce
    ADD COLUMN IF NOT EXISTS sens       VARCHAR(8) NOT NULL DEFAULT 'offre',
    ADD COLUMN IF NOT EXISTS filiere_id UUID REFERENCES marketplace.filiere(id) ON DELETE SET NULL;

DO $$
BEGIN
    ALTER TABLE marketplace.annonce
        ADD CONSTRAINT ck_annonce_sens CHECK (sens IN ('offre', 'demande'));
EXCEPTION WHEN duplicate_object THEN
    RAISE NOTICE 'ck_annonce_sens déjà présente';
END $$;

CREATE INDEX IF NOT EXISTS idx_annonce_filiere ON marketplace.annonce(filiere_id)
    WHERE deleted_at IS NULL AND filiere_id IS NOT NULL;
CREATE INDEX IF NOT EXISTS idx_annonce_sens ON marketplace.annonce(sens)
    WHERE deleted_at IS NULL;

COMMIT;
