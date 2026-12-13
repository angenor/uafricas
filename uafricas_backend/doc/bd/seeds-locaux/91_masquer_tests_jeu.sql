-- ============================================================================
--  LOCAL — masque les objets de jeu créés pour les essais (Lot B de la vitrine)
-- ============================================================================
--
--  Les recettes successives ont laissé en base des concours « Test fraude »,
--  « Jury navigateur », « … (recette) », une bataille « Essai back-office »,
--  des journées, fresques, matchs, quiz et joutes de recette. Ils remplissaient
--  la page Activités et trahissaient le prototype.
--
--  RÉVERSIBLE : rien n'est supprimé. L'état d'origine de chaque objet est noté
--  dans `public.masquage_tests_jeu`, et `91_retablir_tests_jeu.sql` le remet.
--  Les participations, votes et photos restent en place.
--
--    - concours        → etat 'annule' (motif « Données de test masquées »)
--    - journée         → etat 'annulee'
--    - bataille, fresque, match, quiz, joute → deleted_at
--
--  Idempotent : un objet déjà masqué n'est pas renoté (son état d'origine reste
--  celui de la première passe).
--
--  docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 \
--    < uafricas_backend/doc/bd/seeds-locaux/91_masquer_tests_jeu.sql
-- ============================================================================

BEGIN;

CREATE TABLE IF NOT EXISTS public.masquage_tests_jeu (
    table_nom        TEXT NOT NULL,
    id               UUID NOT NULL,
    titre            TEXT,
    etat_avant       TEXT,
    motif_avant      TEXT,
    deleted_at_avant TIMESTAMPTZ,
    masque_at        TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (table_nom, id)
);

-- Ce qui désigne un objet d'essai : son titre, ou la liste fermée des concours
-- des toutes premières recettes (participations « Démo », « P1 »…).
CREATE TEMP TABLE motif_test(motif TEXT) ON COMMIT DROP;
INSERT INTO motif_test VALUES ('%test%'), ('%recette%'), ('%essai%'), ('%démonstration%'), ('%demonstration%');
CREATE TEMP TABLE concours_essai(titre TEXT) ON COMMIT DROP;
INSERT INTO concours_essai VALUES ('Jury navigateur'), ('Tenue traditionnelle'), ('Proverbe illustré'),
                                  ('Mon plat du dimanche'), ('Danse de fête');
-- Matchs et quiz de recette créés le 2026-12-03 sans « recette » dans le titre :
-- clos, ils restaient affichés « Maintenant » dans « En ce moment ».
CREATE TEMP TABLE direct_essai(titre TEXT) ON COMMIT DROP;
INSERT INTO direct_essai VALUES ('Cameroun contre Nigeria'), ('Duel de conteurs : Côte d''Ivoire contre Mali'),
                                ('Ghana contre Sénégal'), ('Grand Quiz du soir');

-- ── Concours ──
INSERT INTO public.masquage_tests_jeu (table_nom, id, titre, etat_avant, motif_avant)
SELECT 'concours', c.id, c.titre, c.etat, c.motif_annulation
  FROM jeu.concours c
 WHERE (c.titre ILIKE ANY (SELECT motif FROM motif_test) OR c.titre IN (SELECT titre FROM concours_essai))
ON CONFLICT DO NOTHING;
UPDATE jeu.concours c SET etat = 'annule', motif_annulation = 'Données de test masquées'
  FROM public.masquage_tests_jeu m
 WHERE m.table_nom = 'concours' AND m.id = c.id AND c.etat <> 'annule';
UPDATE jeu.concours c SET motif_annulation = 'Données de test masquées'
  FROM public.masquage_tests_jeu m
 WHERE m.table_nom = 'concours' AND m.id = c.id;

-- ── Journées d'un pays ──
INSERT INTO public.masquage_tests_jeu (table_nom, id, titre, etat_avant)
SELECT 'journee_pays', j.id, j.titre, j.etat FROM jeu.journee_pays j
 WHERE j.titre ILIKE ANY (SELECT motif FROM motif_test)
ON CONFLICT DO NOTHING;
UPDATE jeu.journee_pays j SET etat = 'annulee'
  FROM public.masquage_tests_jeu m WHERE m.table_nom = 'journee_pays' AND m.id = j.id;

-- ── Tables à suppression douce ──
INSERT INTO public.masquage_tests_jeu (table_nom, id, titre, etat_avant, deleted_at_avant)
SELECT 'bataille', id, titre, etat, deleted_at FROM jeu.bataille WHERE titre ILIKE ANY (SELECT motif FROM motif_test)
UNION ALL
SELECT 'fresque', id, titre, etat, deleted_at FROM jeu.fresque WHERE titre ILIKE ANY (SELECT motif FROM motif_test)
UNION ALL
SELECT 'match_direct', id, titre, etat, deleted_at FROM jeu.match_direct
 WHERE titre ILIKE ANY (SELECT motif FROM motif_test) OR titre IN (SELECT titre FROM direct_essai)
UNION ALL
SELECT 'grand_quiz', id, titre, etat, deleted_at FROM jeu.grand_quiz
 WHERE titre ILIKE ANY (SELECT motif FROM motif_test) OR titre IN (SELECT titre FROM direct_essai)
UNION ALL
SELECT 'joute', id, titre, etat, deleted_at FROM jeu.joute WHERE titre ILIKE ANY (SELECT motif FROM motif_test)
ON CONFLICT DO NOTHING;

UPDATE jeu.bataille t SET deleted_at = COALESCE(t.deleted_at, NOW())
  FROM public.masquage_tests_jeu m WHERE m.table_nom = 'bataille' AND m.id = t.id;
UPDATE jeu.fresque t SET deleted_at = COALESCE(t.deleted_at, NOW())
  FROM public.masquage_tests_jeu m WHERE m.table_nom = 'fresque' AND m.id = t.id;
UPDATE jeu.match_direct t SET deleted_at = COALESCE(t.deleted_at, NOW())
  FROM public.masquage_tests_jeu m WHERE m.table_nom = 'match_direct' AND m.id = t.id;
UPDATE jeu.grand_quiz t SET deleted_at = COALESCE(t.deleted_at, NOW())
  FROM public.masquage_tests_jeu m WHERE m.table_nom = 'grand_quiz' AND m.id = t.id;
UPDATE jeu.joute t SET deleted_at = COALESCE(t.deleted_at, NOW())
  FROM public.masquage_tests_jeu m WHERE m.table_nom = 'joute' AND m.id = t.id;

SELECT table_nom || ' : ' || count(*) || ' masqué(s)' FROM public.masquage_tests_jeu GROUP BY table_nom ORDER BY 1;

COMMIT;
