-- =============================================================================
-- 88 — Couverture du profil (fil v2, étape 9 ; note partie 14)
-- =============================================================================
-- Additive et rejouable. L'image est recadrée dans le navigateur (960 × 320),
-- puis contrôlée et réencodée par le serveur (`image_validation::image_profil`) :
-- un fichier qui n'est pas une image, même renommé en .jpg, est refusé.
-- Sans couverture, le profil montre une carte d'Afrique claire.
-- =============================================================================

ALTER TABLE iam.utilisateur ADD COLUMN IF NOT EXISTS couverture_url VARCHAR(500);
