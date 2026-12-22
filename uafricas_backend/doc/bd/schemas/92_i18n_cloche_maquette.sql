-- ════════════════════════════════════════════════════════════════════
-- 92_i18n_cloche_maquette.sql — la cloche : textes de la maquette
-- ════════════════════════════════════════════════════════════════════
--
--  Données seules, rejouable. Suppose 39_i18n et 39b_i18n_seed.
--
--  « Tout marquer comme lu » et « Rien de neuf ici », comme la maquette du
--  fil v2. 39b est en ON CONFLICT DO NOTHING : même correction que 90 et 91,
--  dans le texte source et en anglais (les autres langues gardent le leur).
-- ════════════════════════════════════════════════════════════════════

BEGIN;

UPDATE shared.cle_traduction c
   SET valeur_source = v.fr, updated_at = NOW()
  FROM (VALUES
         ('coquille.cloche.tout_lu', 'Tout marquer comme lu'),
         ('coquille.cloche.aucune', 'Rien de neuf ici')
       ) AS v(cle, fr)
 WHERE c.cle = v.cle AND c.valeur_source IS DISTINCT FROM v.fr;

UPDATE shared.traduction t
   SET valeur = v.valeur, updated_at = NOW()
  FROM (VALUES
         ('coquille.cloche.tout_lu', 'fr', 'Tout marquer comme lu'),
         ('coquille.cloche.tout_lu', 'en', 'Mark all as read'),
         ('coquille.cloche.aucune', 'fr', 'Rien de neuf ici'),
         ('coquille.cloche.aucune', 'en', 'Nothing new here')
       ) AS v(cle, langue_code, valeur)
 WHERE t.cle = v.cle AND t.langue_code = v.langue_code AND t.valeur IS DISTINCT FROM v.valeur;

COMMIT;
