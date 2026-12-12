-- ════════════════════════════════════════════════════════════════════════════
-- 55 — Lien du membre avec l'Afrique (demande du 3 décembre 2026)
-- ════════════════════════════════════════════════════════════════════════════
-- Additive et idempotente : se joue AVANT le déploiement.
--
-- Le statut appartient à la PERSONNE, pas à sa candidature d'expert : il est
-- demandé par Diapertise et modifiable dans le profil, et il sert à toute la
-- plateforme (afro-descendants et diaspora invités à contribuer).
--
--   resident_afrique  vit sur le continent
--   diaspora          né(e) ou originaire d'Afrique, vit hors du continent
--   afrodescendant    descendant(e) de personnes africaines, né(e) hors
--                     d'Afrique (Brésil, États-Unis, Caraïbes, France…)
--   ami_afrique       sans lien de naissance ou d'ascendance
--
-- NULL = non renseigné (comptes existants). Le pays de naissance n'est exigé
-- que pour l'afro-descendant : c'est lui qui dit « de quel territoire ».

BEGIN;

ALTER TABLE iam.utilisateur
    ADD COLUMN IF NOT EXISTS lien_afrique     VARCHAR(20),
    ADD COLUMN IF NOT EXISTS pays_naissance_id UUID;  -- [xref] shared.pays

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ck_utilisateur_lien_afrique') THEN
        ALTER TABLE iam.utilisateur ADD CONSTRAINT ck_utilisateur_lien_afrique
            CHECK (lien_afrique IN ('resident_afrique', 'diaspora', 'afrodescendant', 'ami_afrique'));
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ck_utilisateur_afrodescendant_naissance') THEN
        ALTER TABLE iam.utilisateur ADD CONSTRAINT ck_utilisateur_afrodescendant_naissance
            CHECK (lien_afrique IS DISTINCT FROM 'afrodescendant' OR pays_naissance_id IS NOT NULL);
    END IF;
    IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'fk_utilisateur_pays_naissance') THEN
        ALTER TABLE iam.utilisateur ADD CONSTRAINT fk_utilisateur_pays_naissance
            FOREIGN KEY (pays_naissance_id) REFERENCES shared.pays(id);
    END IF;
END $$;

CREATE INDEX IF NOT EXISTS idx_utilisateur_lien_afrique
    ON iam.utilisateur(lien_afrique) WHERE deleted_at IS NULL AND lien_afrique IS NOT NULL;

COMMIT;
