-- ════════════════════════════════════════════════════════════════════
-- 90_i18n_menu_engager.sql — « S'engager » dans le menu (maquette du fil v2)
-- ════════════════════════════════════════════════════════════════════
--
--  Données seules, rejouable. Suppose 39_i18n et 39b_i18n_seed.
--
--  La clé menu.nav.engager valait « Je m'engage » avant le fil v2 ; le bundle
--  dit désormais « S'engager », comme la maquette. 39b_i18n_seed.sql est en
--  ON CONFLICT DO NOTHING : une base où il a déjà été joué garde l'ancien
--  texte et l'API /api/i18n/messages le sert par-dessus le bundle. Même
--  correction que 61 et 74, dans le texte source et dans chaque langue.
-- ════════════════════════════════════════════════════════════════════

BEGIN;

UPDATE shared.cle_traduction
   SET valeur_source = 'S’engager',
       updated_at    = NOW()
 WHERE cle = 'menu.nav.engager'
   AND valeur_source IS DISTINCT FROM 'S’engager';

UPDATE shared.traduction t
   SET valeur     = v.valeur,
       updated_at = NOW()
  FROM (VALUES
         ('am', 'ተሳተፍ'),
         ('ar', 'شارك'),
         ('en', 'Get involved'),
         ('es', 'Comprometerse'),
         ('ff', 'Naatde'),
         ('fr', 'S’engager'),
         ('ha', 'Shiga'),
         ('ig', 'Sonye'),
         ('ln', 'Kosangana'),
         ('mg', 'Mandray anjara'),
         ('pt', 'Envolver-se'),
         ('wo', 'Bokk ci'),
         ('yo', 'Kópa'),
         ('zu', 'Zibandakanye')
       ) AS v(langue_code, valeur)
 WHERE t.cle = 'menu.nav.engager'
   AND t.langue_code = v.langue_code
   AND t.valeur IS DISTINCT FROM v.valeur;

COMMIT;
