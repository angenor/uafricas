-- ============================================================================
-- 71 : ordre des langues de l'interface, l'anglais puis le français en tête
-- ============================================================================
--
-- Seul l'ORDRE D'AFFICHAGE change (`GET /api/i18n/langues`, sélecteur du site,
-- /admin/traductions/langues). Le français reste la langue par défaut et de
-- repli (`est_defaut`, `LANGUE_DEFAUT` côté frontend).
--
-- Les autres langues gardent leur ordre relatif, y compris s'il a été choisi au
-- back-office : elles ne sont décalées, en bloc, que si l'une d'elles occupe
-- déjà le rang 0 ou 1. Si l'anglais et le français sont déjà les deux premiers,
-- rien n'est écrit.
--
-- Données seules, rejouable. Suppose 39_i18n.sql.
-- ============================================================================

BEGIN;

DO $$
DECLARE
    en_tete  TEXT[];
    decalage INTEGER;
BEGIN
    -- Même tri que l'API ; langues inactives comprises, le back-office les montre.
    SELECT ARRAY(SELECT code::TEXT FROM shared.langue
                  WHERE deleted_at IS NULL
                  ORDER BY ordre, code LIMIT 2)
      INTO en_tete;

    IF en_tete = ARRAY['en', 'fr'] THEN
        RETURN;
    END IF;

    SELECT GREATEST(0, 2 - MIN(ordre)) INTO decalage
      FROM shared.langue
     WHERE deleted_at IS NULL AND code NOT IN ('en', 'fr');

    UPDATE shared.langue SET ordre = ordre + decalage
     WHERE decalage > 0 AND deleted_at IS NULL AND code NOT IN ('en', 'fr');

    UPDATE shared.langue SET ordre = CASE code WHEN 'en' THEN 0 ELSE 1 END
     WHERE code IN ('en', 'fr') AND deleted_at IS NULL;
END $$;

COMMIT;
