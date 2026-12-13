-- ════════════════════════════════════════════════════════════════════
-- 61_i18n_afrozmarket.sql — la marque « Afromarket » devient « AfroZMarket »
-- dans les textes d'interface déjà semés.
-- ════════════════════════════════════════════════════════════════════
--
--  Données seules, rejouable. Suppose 39_i18n et 39b_i18n_seed.
--
--  Le bundle (app/i18n/locales/**) porte déjà « AfroZMarket ». Mais
--  39b_i18n_seed.sql est en ON CONFLICT DO NOTHING : une base où il a déjà
--  été joué garde l'ancien texte, et l'API /api/i18n/messages le sert par-dessus
--  le bundle. On remplace donc le nom de marque, et lui seul, dans le texte
--  source (français) et dans toutes les traductions, surcharges du
--  back-office comprises : c'est un nom propre, aucune langue ne le traduit.
--
--  Seule la graphie « Afromarket » est visée : les CLÉS contiennent
--  « afromarket » en minuscules (coquille.univers.opafrica.apps.afromarket) et
--  ne doivent pas changer.
-- ════════════════════════════════════════════════════════════════════

BEGIN;

UPDATE shared.cle_traduction
   SET valeur_source = replace(valeur_source, 'Afromarket', 'AfroZMarket'),
       updated_at    = NOW()
 WHERE valeur_source LIKE '%Afromarket%';

UPDATE shared.traduction
   SET valeur     = replace(valeur, 'Afromarket', 'AfroZMarket'),
       updated_at = NOW()
 WHERE valeur LIKE '%Afromarket%';

COMMIT;
