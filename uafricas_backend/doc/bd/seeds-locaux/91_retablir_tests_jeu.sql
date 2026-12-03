-- ============================================================================
--  LOCAL — rétablit les objets de jeu masqués par 91_masquer_tests_jeu.sql
-- ============================================================================
--
--  Remet l'état, le motif et la date de suppression notés au masquage, puis
--  vide le journal. Les objets de la vitrine (92) ne sont pas touchés.
--
--  docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 \
--    < uafricas_backend/doc/bd/seeds-locaux/91_retablir_tests_jeu.sql
-- ============================================================================

BEGIN;

UPDATE jeu.concours c SET etat = m.etat_avant, motif_annulation = m.motif_avant
  FROM public.masquage_tests_jeu m WHERE m.table_nom = 'concours' AND m.id = c.id;
UPDATE jeu.journee_pays j SET etat = m.etat_avant
  FROM public.masquage_tests_jeu m WHERE m.table_nom = 'journee_pays' AND m.id = j.id;
UPDATE jeu.bataille t SET deleted_at = m.deleted_at_avant
  FROM public.masquage_tests_jeu m WHERE m.table_nom = 'bataille' AND m.id = t.id;
UPDATE jeu.fresque t SET deleted_at = m.deleted_at_avant
  FROM public.masquage_tests_jeu m WHERE m.table_nom = 'fresque' AND m.id = t.id;
UPDATE jeu.match_direct t SET deleted_at = m.deleted_at_avant
  FROM public.masquage_tests_jeu m WHERE m.table_nom = 'match_direct' AND m.id = t.id;
UPDATE jeu.grand_quiz t SET deleted_at = m.deleted_at_avant
  FROM public.masquage_tests_jeu m WHERE m.table_nom = 'grand_quiz' AND m.id = t.id;
UPDATE jeu.joute t SET deleted_at = m.deleted_at_avant
  FROM public.masquage_tests_jeu m WHERE m.table_nom = 'joute' AND m.id = t.id;

SELECT count(*) || ' objet(s) rétabli(s)' FROM public.masquage_tests_jeu;
DELETE FROM public.masquage_tests_jeu;

COMMIT;
