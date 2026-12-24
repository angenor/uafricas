-- ════════════════════════════════════════════════════════════════════
-- 98_i18n_afrofactcheck.sql — FactCheck devient Afrofactcheck (23/12/2026)
-- ════════════════════════════════════════════════════════════════════
--
--  Données seules, rejouable. Suppose 39_i18n et 39b_i18n_seed. Même raison
--  que 74 : le seed 39b ne réécrit jamais un texte déjà semé.
--
--  Seul le NOM de l'application change ; les clés, les valeurs d'API et les
--  noms de tables (factcheck) ne bougent pas. `\m` empêche de toucher deux
--  fois « Afrofactcheck ».
-- ════════════════════════════════════════════════════════════════════

BEGIN;

UPDATE shared.cle_traduction
   SET valeur_source = regexp_replace(valeur_source, '\mFact[Cc]heck( Africa)?\M', 'Afrofactcheck', 'g'),
       updated_at    = NOW()
 WHERE valeur_source ~ '\mFact[Cc]heck( Africa)?\M';

UPDATE shared.traduction
   SET valeur     = regexp_replace(valeur, '\mFact[Cc]heck( Africa)?\M', 'Afrofactcheck', 'g'),
       updated_at = NOW()
 WHERE valeur ~ '\mFact[Cc]heck( Africa)?\M';

COMMIT;
