-- ════════════════════════════════════════════════════════════════════════════
-- 49 — Crédit des photos des fiches pays (sites, recettes, personnalités)
-- ════════════════════════════════════════════════════════════════════════════
-- Additive et idempotente. Aucune donnée modifiée.
--
-- Les photos libres (Wikimedia Commons) sont pour la plupart sous CC BY ou
-- CC BY-SA : les réutiliser oblige à citer l'auteur, la licence et la source.
-- La fiche porte donc le crédit de sa photo principale ; la page publique
-- l'affiche sous l'image, et la dérivation le recopie dans
-- `jeu.epreuve.media_credit` (migration 46) quand la photo devient une épreuve.
--
-- Une seule photo créditée par objet : c'est l'image de tête (`image_url` d'un
-- site, `images[1]` d'une recette, `portrait_url` d'une personnalité), la seule
-- que la dérivation reprend.

BEGIN;

ALTER TABLE country_profile.site_touristique   ADD COLUMN IF NOT EXISTS credit_photo     VARCHAR(300);
ALTER TABLE country_profile.site_touristique   ADD COLUMN IF NOT EXISTS source_photo_url VARCHAR(500);
ALTER TABLE country_profile.recette_culinaire  ADD COLUMN IF NOT EXISTS credit_photo     VARCHAR(300);
ALTER TABLE country_profile.recette_culinaire  ADD COLUMN IF NOT EXISTS source_photo_url VARCHAR(500);
ALTER TABLE country_profile.personnalite_connue ADD COLUMN IF NOT EXISTS credit_photo     VARCHAR(300);
ALTER TABLE country_profile.personnalite_connue ADD COLUMN IF NOT EXISTS source_photo_url VARCHAR(500);

COMMENT ON COLUMN country_profile.site_touristique.credit_photo IS
    'Auteur et licence de image_url (« Photo : Bernard Gagnon · CC BY-SA 3.0 »).';
COMMENT ON COLUMN country_profile.recette_culinaire.credit_photo IS
    'Auteur et licence de images[1].';
COMMENT ON COLUMN country_profile.personnalite_connue.credit_photo IS
    'Auteur et licence de portrait_url.';

COMMIT;
