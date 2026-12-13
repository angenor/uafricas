-- ============================================================================
--  Seed 020 — En cuisine (feature 029) : 6 plats, 23 ingrédients
-- ============================================================================
--  GÉNÉRÉ par seeds/outils/generer_021_cuisine.py depuis seeds/outils/cuisine.json
--  et les recettes du seed 016 : ne pas modifier à la main.
--  Origines vérifiées : specs/029-en-cuisine/research.md (R4).
--  Suppose la migration 54 et le seed 016. Idempotent.
-- ============================================================================

BEGIN;

-- Ingrédients

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('viande', 'Viande (bœuf, mouton)', 'local', 'Bœuf, mouton ou chèvre : un produit d''élevage local.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('arachide', 'Arachide', 'ameriques', 'Domestiquée en Amérique du Sud, apportée en Afrique de l''Ouest par les navires portugais au XVIᵉ siècle. À ne pas confondre avec le voandzou, une « arachide » africaine.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('tomate', 'Tomate', 'ameriques', 'Domestiquée au Mexique ; elle s''est répandue en Afrique surtout entre le XVIIᵉ et le XIXᵉ siècle.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('patate-douce', 'Patate douce', 'ameriques', 'Venue d''Amérique centrale et du nord-ouest de l''Amérique du Sud, probablement apportée par les Portugais au XVIᵉ siècle.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('oignon', 'Oignon', 'asie', 'Probablement originaire d''Asie centrale (Iran, Afghanistan) ; son ancêtre sauvage reste inconnu.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('piment', 'Piment', 'ameriques', 'Domestiqué au Mexique ; arrivé en Afrique au XVIᵉ siècle, il y est devenu indispensable.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('teff', 'Teff', 'afrique', 'Domestiqué sur les hauts plateaux d''Éthiopie et d''Érythrée : une céréale minuscule, à la base de l''injera.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('lentilles', 'Lentilles', 'proche_orient', 'Parmi les premières plantes cultivées, dans le Croissant fertile, il y a 9 000 à 10 000 ans.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('raisins-secs', 'Raisins secs', 'proche_orient', 'La vigne a été domestiquée il y a environ 11 000 ans, dans le Caucase du Sud et au Levant.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('curcuma', 'Curcuma', 'asie', 'Une racine d''Asie du Sud, qui donne leur couleur jaune aux currys.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('riz', 'Riz', 'asie', 'Le riz asiatique vient de Chine (vallée du Yangzi). L''Afrique a aussi domestiqué son propre riz, probablement dans le delta intérieur du Niger, il y a environ 3 000 ans.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('laurier', 'Laurier', 'europe', 'Le laurier-sauce pousse naturellement autour de la Méditerranée.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('curry', 'Poudre de curry', 'asie', 'Un mélange d''épices mis au point par les Britanniques au XVIIIᵉ siècle, d''après les cuisines de l''Inde.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('pois-chiches', 'Pois chiches', 'proche_orient', 'Domestiqués dans le sud-est de la Turquie actuelle, au cœur du Croissant fertile.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('mais', 'Maïs', 'ameriques', 'Domestiqué au Mexique il y a environ 9 000 ans ; arrivé en Afrique au XVIᵉ siècle.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('manioc', 'Manioc', 'ameriques', 'Venu du sud de l''Amazonie, apporté par les Portugais à l''embouchure du Congo avant 1600 ; les paysans africains l''ont ensuite répandu sur tout le continent.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('pates', 'Pâtes', 'europe', 'Faites de blé, une céréale du Croissant fertile ; dans le koshari, on les attribue souvent aux communautés italiennes d''Égypte.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('coco', 'Lait de coco', 'asie', 'Le cocotier vient de la région indo-pacifique, d''où il a gagné les côtes de l''océan Indien.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('ail', 'Ail', 'asie', 'Domestiqué en Asie centrale.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('crevettes', 'Crevettes', 'local', 'Pêchées sur les côtes de l''océan Indien : un produit local.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('oeufs', 'Œufs', 'local', 'Un produit de la basse-cour.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('chutney', 'Chutney de fruits', 'asie', 'Une sauce de fruits aux épices venue de l''Inde, adoptée dans la cuisine du Cap.') ON CONFLICT (slug) DO NOTHING;

INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES ('gombo', 'Gombo', 'afrique', 'Probablement domestiqué en Afrique de l''Est (Éthiopie, Soudan) ; son origine reste discutée.') ON CONFLICT (slug) DO NOTHING;

-- Tigadèguèna (mafé) (mafe)
INSERT INTO jeu.plat (slug, recette_id, accroche, etat)
SELECT 'mafe', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Tigadèguèna (mafé)' AND upper(pa.code_iso2) = 'ML' AND r.deleted_at IS NULL LIMIT 1), 'Un ragoût d''Afrique de l''Ouest à la pâte d''arachide. Mais d''où viennent ses ingrédients ?', 'publie'
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Tigadèguèna (mafé)' AND upper(pa.code_iso2) = 'ML' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'mafe'), (SELECT id FROM jeu.ingredient WHERE slug = 'viande'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'mafe') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'mafe'), (SELECT id FROM jeu.ingredient WHERE slug = 'arachide'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'mafe') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'mafe'), (SELECT id FROM jeu.ingredient WHERE slug = 'tomate'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'mafe') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'mafe'), (SELECT id FROM jeu.ingredient WHERE slug = 'patate-douce'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'mafe') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'mafe'), (SELECT id FROM jeu.ingredient WHERE slug = 'oignon'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'mafe') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'mafe'), (SELECT id FROM jeu.ingredient WHERE slug = 'piment'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'mafe') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'mafe'), (SELECT id FROM jeu.ingredient WHERE slug = 'teff'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'mafe') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'mafe'), (SELECT id FROM jeu.ingredient WHERE slug = 'lentilles'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'mafe') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'mafe'), (SELECT id FROM jeu.ingredient WHERE slug = 'raisins-secs'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'mafe') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'mafe'), (SELECT id FROM jeu.ingredient WHERE slug = 'curcuma'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'mafe') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, solution, explication, difficulte)
SELECT 'cuisine', 'saisie', 'jouable', 'Cuisine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ML'), 'recette_culinaire', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Tigadèguèna (mafé)' AND upper(pa.code_iso2) = 'ML' AND r.deleted_at IS NULL LIMIT 1), 'ordre', 'Remettez dans l’ordre la préparation : Tigadèguèna.', ARRAY['Laisser mijoter environ une heure, en remuant, jusqu''à ce que l''huile d''arachide remonte en surface.', 'Faire dorer la viande en morceaux dans l''huile avec les oignons émincés et l''ail.', 'Délayer la pâte d''arachide dans un litre d''eau chaude et verser dans la marmite.', 'Servir sur du riz blanc.']::text[],
       ARRAY[2, 3, 1, 4]::smallint[], 'Les étapes, dans l’ordre de la recette publiée dans la fiche pays.', 2
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Tigadèguèna (mafé)' AND upper(pa.code_iso2) = 'ML' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE module_code = 'cuisine' AND type_source = 'recette_culinaire' AND source_id = (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Tigadèguèna (mafé)' AND upper(pa.code_iso2) = 'ML' AND r.deleted_at IS NULL LIMIT 1) AND type_reponse = 'ordre');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, bonne_reponse, explication, difficulte)
SELECT 'cuisine', 'saisie', 'jouable', 'Cuisine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ML'), 'recette_culinaire', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Tigadèguèna (mafé)' AND upper(pa.code_iso2) = 'ML' AND r.deleted_at IS NULL LIMIT 1), 'choix', 'Lequel de ces ingrédients du mafé n''est PAS venu des Amériques ?', ARRAY['L''oignon', 'Le piment', 'L''arachide', 'La tomate']::text[], 1, 'L''arachide, la tomate et le piment sont arrivés des Amériques au XVIᵉ siècle et après. L''oignon, lui, est probablement originaire d''Asie centrale.', 1
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Tigadèguèna (mafé)' AND upper(pa.code_iso2) = 'ML' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE module_code = 'cuisine' AND type_source = 'recette_culinaire' AND source_id = (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Tigadèguèna (mafé)' AND upper(pa.code_iso2) = 'ML' AND r.deleted_at IS NULL LIMIT 1) AND type_reponse = 'choix');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, reponse_pays_id, explication, difficulte)
SELECT 'cuisine', 'saisie', 'jouable', 'Cuisine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ML'), 'recette_culinaire', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Tigadèguèna (mafé)' AND upper(pa.code_iso2) = 'ML' AND r.deleted_at IS NULL LIMIT 1), 'carte', 'De quel pays vient ce plat : Tigadèguèna ?', '{}'::text[], (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ML'),
       'Tigadèguèna : un plat de la fiche pays.', 1
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Tigadèguèna (mafé)' AND upper(pa.code_iso2) = 'ML' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE module_code = 'cuisine' AND type_source = 'recette_culinaire' AND source_id = (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Tigadèguèna (mafé)' AND upper(pa.code_iso2) = 'ML' AND r.deleted_at IS NULL LIMIT 1) AND type_reponse = 'carte');

-- Riz jollof (riz-jollof)
INSERT INTO jeu.plat (slug, recette_id, accroche, etat)
SELECT 'riz-jollof', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Riz jollof' AND upper(pa.code_iso2) = 'NG' AND r.deleted_at IS NULL LIMIT 1), 'Le riz rouge des fêtes d''Afrique de l''Ouest, que le Nigeria, le Ghana et le Sénégal se disputent avec humour.', 'publie'
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Riz jollof' AND upper(pa.code_iso2) = 'NG' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof'), (SELECT id FROM jeu.ingredient WHERE slug = 'riz'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof'), (SELECT id FROM jeu.ingredient WHERE slug = 'tomate'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof'), (SELECT id FROM jeu.ingredient WHERE slug = 'piment'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof'), (SELECT id FROM jeu.ingredient WHERE slug = 'oignon'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof'), (SELECT id FROM jeu.ingredient WHERE slug = 'curry'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof'), (SELECT id FROM jeu.ingredient WHERE slug = 'laurier'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof'), (SELECT id FROM jeu.ingredient WHERE slug = 'teff'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof'), (SELECT id FROM jeu.ingredient WHERE slug = 'arachide'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof'), (SELECT id FROM jeu.ingredient WHERE slug = 'raisins-secs'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof'), (SELECT id FROM jeu.ingredient WHERE slug = 'pois-chiches'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'riz-jollof') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, solution, explication, difficulte)
SELECT 'cuisine', 'saisie', 'jouable', 'Cuisine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'NG'), 'recette_culinaire', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Riz jollof' AND upper(pa.code_iso2) = 'NG' AND r.deleted_at IS NULL LIMIT 1), 'ordre', 'Remettez dans l’ordre la préparation : Riz jollof.', ARRAY['Verser le bouillon, porter à ébullition puis ajouter le riz lavé.', 'Égrainer et servir avec du poulet frit ou des bananes plantains.', 'Couvrir hermétiquement et cuire à feu très doux sans remuer jusqu''à absorption du liquide.', 'Mixer les tomates, les poivrons, les piments et un oignon, puis faire réduire cette purée dans une casserole.']::text[],
       ARRAY[4, 1, 3, 2]::smallint[], 'Les étapes, dans l’ordre de la recette publiée dans la fiche pays.', 2
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Riz jollof' AND upper(pa.code_iso2) = 'NG' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE module_code = 'cuisine' AND type_source = 'recette_culinaire' AND source_id = (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Riz jollof' AND upper(pa.code_iso2) = 'NG' AND r.deleted_at IS NULL LIMIT 1) AND type_reponse = 'ordre');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, bonne_reponse, explication, difficulte)
SELECT 'cuisine', 'saisie', 'jouable', 'Cuisine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'NG'), 'recette_culinaire', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Riz jollof' AND upper(pa.code_iso2) = 'NG' AND r.deleted_at IS NULL LIMIT 1), 'choix', 'D''où vient le riz asiatique, aujourd''hui cultivé dans toute l''Afrique ?', ARRAY['D''Europe', 'Du Mexique', 'De Chine', 'Du Croissant fertile']::text[], 3, 'Le riz asiatique a été domestiqué en Chine, dans la vallée du Yangzi. L''Afrique a aussi son propre riz, domestiqué probablement dans le delta intérieur du Niger.', 1
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Riz jollof' AND upper(pa.code_iso2) = 'NG' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE module_code = 'cuisine' AND type_source = 'recette_culinaire' AND source_id = (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Riz jollof' AND upper(pa.code_iso2) = 'NG' AND r.deleted_at IS NULL LIMIT 1) AND type_reponse = 'choix');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, reponse_pays_id, explication, difficulte)
SELECT 'cuisine', 'saisie', 'jouable', 'Cuisine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'NG'), 'recette_culinaire', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Riz jollof' AND upper(pa.code_iso2) = 'NG' AND r.deleted_at IS NULL LIMIT 1), 'carte', 'De quel pays vient ce plat : Riz jollof ?', '{}'::text[], (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'NG'),
       'Riz jollof : un plat de la fiche pays.', 1
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Riz jollof' AND upper(pa.code_iso2) = 'NG' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE module_code = 'cuisine' AND type_source = 'recette_culinaire' AND source_id = (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Riz jollof' AND upper(pa.code_iso2) = 'NG' AND r.deleted_at IS NULL LIMIT 1) AND type_reponse = 'carte');

-- Injera (injera)
INSERT INTO jeu.plat (slug, recette_id, accroche, etat)
SELECT 'injera', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Injera' AND upper(pa.code_iso2) = 'ET' AND r.deleted_at IS NULL LIMIT 1), 'Une galette qui sert à la fois de pain, d''assiette et de couvert. Avec quoi la fait-on ?', 'publie'
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Injera' AND upper(pa.code_iso2) = 'ET' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'injera'), (SELECT id FROM jeu.ingredient WHERE slug = 'teff'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'injera') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'injera'), (SELECT id FROM jeu.ingredient WHERE slug = 'lentilles'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'injera') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'injera'), (SELECT id FROM jeu.ingredient WHERE slug = 'oignon'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'injera') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'injera'), (SELECT id FROM jeu.ingredient WHERE slug = 'piment'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'injera') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'injera'), (SELECT id FROM jeu.ingredient WHERE slug = 'riz'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'injera') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'injera'), (SELECT id FROM jeu.ingredient WHERE slug = 'mais'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'injera') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'injera'), (SELECT id FROM jeu.ingredient WHERE slug = 'manioc'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'injera') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'injera'), (SELECT id FROM jeu.ingredient WHERE slug = 'arachide'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'injera') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, solution, explication, difficulte)
SELECT 'cuisine', 'saisie', 'jouable', 'Cuisine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ET'), 'recette_culinaire', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Injera' AND upper(pa.code_iso2) = 'ET' AND r.deleted_at IS NULL LIMIT 1), 'ordre', 'Remettez dans l’ordre la préparation : Injera.', ARRAY['Mélanger la farine de teff et l''eau (et le levain) pour obtenir une pâte lisse et assez liquide.', 'Couvrir d''un linge et laisser fermenter 2 à 3 jours à température ambiante, jusqu''à l''apparition de bulles et d''une odeur aigrelette.', 'Laisser cuire sans retourner, à couvert, jusqu''à ce que la surface se couvre de petits trous et se dessèche.', 'Chauffer une grande poêle légèrement huilée et y verser la pâte en spirale, du bord vers le centre.']::text[],
       ARRAY[1, 2, 4, 3]::smallint[], 'Les étapes, dans l’ordre de la recette publiée dans la fiche pays.', 2
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Injera' AND upper(pa.code_iso2) = 'ET' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE module_code = 'cuisine' AND type_source = 'recette_culinaire' AND source_id = (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Injera' AND upper(pa.code_iso2) = 'ET' AND r.deleted_at IS NULL LIMIT 1) AND type_reponse = 'ordre');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, bonne_reponse, explication, difficulte)
SELECT 'cuisine', 'saisie', 'jouable', 'Cuisine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ET'), 'recette_culinaire', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Injera' AND upper(pa.code_iso2) = 'ET' AND r.deleted_at IS NULL LIMIT 1), 'choix', 'Où le teff, la céréale de l''injera, a-t-il été domestiqué ?', ARRAY['Dans la vallée du Nil, en Égypte', 'Sur les hauts plateaux d''Éthiopie et d''Érythrée', 'Au Mexique', 'Dans le delta intérieur du Niger']::text[], 2, 'Le teff est une céréale africaine, domestiquée sur les hauts plateaux d''Éthiopie et d''Érythrée.', 1
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Injera' AND upper(pa.code_iso2) = 'ET' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE module_code = 'cuisine' AND type_source = 'recette_culinaire' AND source_id = (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Injera' AND upper(pa.code_iso2) = 'ET' AND r.deleted_at IS NULL LIMIT 1) AND type_reponse = 'choix');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, reponse_pays_id, explication, difficulte)
SELECT 'cuisine', 'saisie', 'jouable', 'Cuisine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ET'), 'recette_culinaire', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Injera' AND upper(pa.code_iso2) = 'ET' AND r.deleted_at IS NULL LIMIT 1), 'carte', 'De quel pays vient ce plat : Injera ?', '{}'::text[], (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ET'),
       'Injera : un plat de la fiche pays.', 1
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Injera' AND upper(pa.code_iso2) = 'ET' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE module_code = 'cuisine' AND type_source = 'recette_culinaire' AND source_id = (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Injera' AND upper(pa.code_iso2) = 'ET' AND r.deleted_at IS NULL LIMIT 1) AND type_reponse = 'carte');

-- Koshari (koshari)
INSERT INTO jeu.plat (slug, recette_id, accroche, etat)
SELECT 'koshari', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Koshari' AND upper(pa.code_iso2) = 'EG' AND r.deleted_at IS NULL LIMIT 1), 'Riz, lentilles, pâtes, pois chiches : le plat de rue du Caire raconte plusieurs voyages.', 'publie'
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Koshari' AND upper(pa.code_iso2) = 'EG' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'koshari'), (SELECT id FROM jeu.ingredient WHERE slug = 'riz'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'koshari') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'koshari'), (SELECT id FROM jeu.ingredient WHERE slug = 'lentilles'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'koshari') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'koshari'), (SELECT id FROM jeu.ingredient WHERE slug = 'pates'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'koshari') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'koshari'), (SELECT id FROM jeu.ingredient WHERE slug = 'pois-chiches'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'koshari') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'koshari'), (SELECT id FROM jeu.ingredient WHERE slug = 'tomate'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'koshari') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'koshari'), (SELECT id FROM jeu.ingredient WHERE slug = 'oignon'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'koshari') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'koshari'), (SELECT id FROM jeu.ingredient WHERE slug = 'manioc'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'koshari') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'koshari'), (SELECT id FROM jeu.ingredient WHERE slug = 'teff'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'koshari') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'koshari'), (SELECT id FROM jeu.ingredient WHERE slug = 'arachide'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'koshari') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'koshari'), (SELECT id FROM jeu.ingredient WHERE slug = 'gombo'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'koshari') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, solution, explication, difficulte)
SELECT 'cuisine', 'saisie', 'jouable', 'Cuisine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'EG'), 'recette_culinaire', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Koshari' AND upper(pa.code_iso2) = 'EG' AND r.deleted_at IS NULL LIMIT 1), 'ordre', 'Remettez dans l’ordre la préparation : Koshari.', ARRAY['Faire revenir le riz dans un peu d''huile des oignons, ajouter les lentilles et l''eau, puis cuire à couvert.', 'Cuire les lentilles à l''eau 20 minutes, en les gardant fermes.', 'Dresser le riz aux lentilles, les pâtes et les pois chiches, napper de sauce et couvrir d''oignons frits.']::text[],
       ARRAY[2, 1, 3]::smallint[], 'Les étapes, dans l’ordre de la recette publiée dans la fiche pays.', 2
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Koshari' AND upper(pa.code_iso2) = 'EG' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE module_code = 'cuisine' AND type_source = 'recette_culinaire' AND source_id = (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Koshari' AND upper(pa.code_iso2) = 'EG' AND r.deleted_at IS NULL LIMIT 1) AND type_reponse = 'ordre');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, bonne_reponse, explication, difficulte)
SELECT 'cuisine', 'saisie', 'jouable', 'Cuisine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'EG'), 'recette_culinaire', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Koshari' AND upper(pa.code_iso2) = 'EG' AND r.deleted_at IS NULL LIMIT 1), 'choix', 'Lequel de ces ingrédients du koshari vient des Amériques ?', ARRAY['La tomate', 'Le riz', 'Les pois chiches', 'Les lentilles']::text[], 1, 'La tomate a été domestiquée au Mexique. Lentilles et pois chiches viennent du Croissant fertile, le riz asiatique de Chine.', 1
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Koshari' AND upper(pa.code_iso2) = 'EG' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE module_code = 'cuisine' AND type_source = 'recette_culinaire' AND source_id = (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Koshari' AND upper(pa.code_iso2) = 'EG' AND r.deleted_at IS NULL LIMIT 1) AND type_reponse = 'choix');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, reponse_pays_id, explication, difficulte)
SELECT 'cuisine', 'saisie', 'jouable', 'Cuisine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'EG'), 'recette_culinaire', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Koshari' AND upper(pa.code_iso2) = 'EG' AND r.deleted_at IS NULL LIMIT 1), 'carte', 'De quel pays vient ce plat : Koshari ?', '{}'::text[], (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'EG'),
       'Koshari : un plat de la fiche pays.', 1
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Koshari' AND upper(pa.code_iso2) = 'EG' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE module_code = 'cuisine' AND type_source = 'recette_culinaire' AND source_id = (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Koshari' AND upper(pa.code_iso2) = 'EG' AND r.deleted_at IS NULL LIMIT 1) AND type_reponse = 'carte');

-- Matapa (matapa)
INSERT INTO jeu.plat (slug, recette_id, accroche, etat)
SELECT 'matapa', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Matapa' AND upper(pa.code_iso2) = 'MZ' AND r.deleted_at IS NULL LIMIT 1), 'Des feuilles pilées, de l''arachide et du coco : un plat de la côte de l''océan Indien.', 'publie'
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Matapa' AND upper(pa.code_iso2) = 'MZ' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'matapa'), (SELECT id FROM jeu.ingredient WHERE slug = 'manioc'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'matapa') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'matapa'), (SELECT id FROM jeu.ingredient WHERE slug = 'arachide'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'matapa') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'matapa'), (SELECT id FROM jeu.ingredient WHERE slug = 'coco'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'matapa') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'matapa'), (SELECT id FROM jeu.ingredient WHERE slug = 'oignon'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'matapa') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'matapa'), (SELECT id FROM jeu.ingredient WHERE slug = 'ail'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'matapa') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'matapa'), (SELECT id FROM jeu.ingredient WHERE slug = 'crevettes'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'matapa') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'matapa'), (SELECT id FROM jeu.ingredient WHERE slug = 'teff'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'matapa') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'matapa'), (SELECT id FROM jeu.ingredient WHERE slug = 'lentilles'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'matapa') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'matapa'), (SELECT id FROM jeu.ingredient WHERE slug = 'curcuma'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'matapa') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'matapa'), (SELECT id FROM jeu.ingredient WHERE slug = 'pois-chiches'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'matapa') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, solution, explication, difficulte)
SELECT 'cuisine', 'saisie', 'jouable', 'Cuisine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'MZ'), 'recette_culinaire', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Matapa' AND upper(pa.code_iso2) = 'MZ' AND r.deleted_at IS NULL LIMIT 1), 'ordre', 'Remettez dans l’ordre la préparation : Matapa.', ARRAY['Incorporer les crevettes en fin de cuisson et cuire 5 minutes.', 'Piler ou mixer finement les feuilles de manioc si elles sont entières.', 'Les cuire dans un peu d''eau salée avec l''oignon et l''ail hachés pendant 30 minutes.', 'Ajouter les arachides moulues et la moitié du lait de coco en remuant.']::text[],
       ARRAY[2, 3, 4, 1]::smallint[], 'Les étapes, dans l’ordre de la recette publiée dans la fiche pays.', 2
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Matapa' AND upper(pa.code_iso2) = 'MZ' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE module_code = 'cuisine' AND type_source = 'recette_culinaire' AND source_id = (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Matapa' AND upper(pa.code_iso2) = 'MZ' AND r.deleted_at IS NULL LIMIT 1) AND type_reponse = 'ordre');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, bonne_reponse, explication, difficulte)
SELECT 'cuisine', 'saisie', 'jouable', 'Cuisine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'MZ'), 'recette_culinaire', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Matapa' AND upper(pa.code_iso2) = 'MZ' AND r.deleted_at IS NULL LIMIT 1), 'choix', 'D''où viennent à l''origine le manioc et l''arachide de la matapa ?', ARRAY['D''Europe', 'D''Asie', 'Du Proche-Orient', 'Des Amériques']::text[], 4, 'Le manioc et l''arachide viennent d''Amérique du Sud ; les Portugais les ont apportés en Afrique au XVIᵉ siècle.', 1
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Matapa' AND upper(pa.code_iso2) = 'MZ' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE module_code = 'cuisine' AND type_source = 'recette_culinaire' AND source_id = (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Matapa' AND upper(pa.code_iso2) = 'MZ' AND r.deleted_at IS NULL LIMIT 1) AND type_reponse = 'choix');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, reponse_pays_id, explication, difficulte)
SELECT 'cuisine', 'saisie', 'jouable', 'Cuisine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'MZ'), 'recette_culinaire', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Matapa' AND upper(pa.code_iso2) = 'MZ' AND r.deleted_at IS NULL LIMIT 1), 'carte', 'De quel pays vient ce plat : Matapa ?', '{}'::text[], (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'MZ'),
       'Matapa : un plat de la fiche pays.', 1
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Matapa' AND upper(pa.code_iso2) = 'MZ' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE module_code = 'cuisine' AND type_source = 'recette_culinaire' AND source_id = (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Matapa' AND upper(pa.code_iso2) = 'MZ' AND r.deleted_at IS NULL LIMIT 1) AND type_reponse = 'carte');

-- Bobotie (bobotie)
INSERT INTO jeu.plat (slug, recette_id, accroche, etat)
SELECT 'bobotie', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Bobotie' AND upper(pa.code_iso2) = 'ZA' AND r.deleted_at IS NULL LIMIT 1), 'Un gratin de viande épicé, doux et salé, né dans la cuisine du Cap.', 'publie'
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Bobotie' AND upper(pa.code_iso2) = 'ZA' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'bobotie'), (SELECT id FROM jeu.ingredient WHERE slug = 'viande'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'bobotie') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'bobotie'), (SELECT id FROM jeu.ingredient WHERE slug = 'curry'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'bobotie') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'bobotie'), (SELECT id FROM jeu.ingredient WHERE slug = 'curcuma'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'bobotie') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'bobotie'), (SELECT id FROM jeu.ingredient WHERE slug = 'raisins-secs'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'bobotie') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'bobotie'), (SELECT id FROM jeu.ingredient WHERE slug = 'oeufs'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'bobotie') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'bobotie'), (SELECT id FROM jeu.ingredient WHERE slug = 'chutney'), 'cle'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'bobotie') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'bobotie'), (SELECT id FROM jeu.ingredient WHERE slug = 'manioc'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'bobotie') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'bobotie'), (SELECT id FROM jeu.ingredient WHERE slug = 'teff'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'bobotie') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'bobotie'), (SELECT id FROM jeu.ingredient WHERE slug = 'arachide'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'bobotie') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT (SELECT id FROM jeu.plat WHERE slug = 'bobotie'), (SELECT id FROM jeu.ingredient WHERE slug = 'gombo'), 'intrus'
 WHERE (SELECT id FROM jeu.plat WHERE slug = 'bobotie') IS NOT NULL
ON CONFLICT DO NOTHING;
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, solution, explication, difficulte)
SELECT 'cuisine', 'saisie', 'jouable', 'Cuisine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ZA'), 'recette_culinaire', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Bobotie' AND upper(pa.code_iso2) = 'ZA' AND r.deleted_at IS NULL LIMIT 1), 'ordre', 'Remettez dans l’ordre la préparation : Bobotie.', ARRAY['Planter les feuilles de laurier sur le dessus et cuire au four à 180 °C environ 35 minutes, jusqu''à ce que la crème soit prise et dorée.', 'Faire revenir les oignons dans l''huile, ajouter le curry et le curcuma.', 'Verser le tout dans un plat à gratin et tasser légèrement.', 'Ajouter la viande et la faire dorer en l''émiettant.']::text[],
       ARRAY[2, 4, 3, 1]::smallint[], 'Les étapes, dans l’ordre de la recette publiée dans la fiche pays.', 2
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Bobotie' AND upper(pa.code_iso2) = 'ZA' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE module_code = 'cuisine' AND type_source = 'recette_culinaire' AND source_id = (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Bobotie' AND upper(pa.code_iso2) = 'ZA' AND r.deleted_at IS NULL LIMIT 1) AND type_reponse = 'ordre');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, bonne_reponse, explication, difficulte)
SELECT 'cuisine', 'saisie', 'jouable', 'Cuisine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ZA'), 'recette_culinaire', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Bobotie' AND upper(pa.code_iso2) = 'ZA' AND r.deleted_at IS NULL LIMIT 1), 'choix', 'D''où vient le curcuma qui colore le bobotie ?', ARRAY['Des Amériques', 'D''Europe', 'D''Afrique de l''Ouest', 'D''Asie du Sud']::text[], 4, 'Le curcuma vient d''Asie du Sud. Le bobotie est associé à la cuisine des Malais du Cap, descendants de personnes amenées d''Asie à l''époque coloniale.', 1
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Bobotie' AND upper(pa.code_iso2) = 'ZA' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE module_code = 'cuisine' AND type_source = 'recette_culinaire' AND source_id = (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Bobotie' AND upper(pa.code_iso2) = 'ZA' AND r.deleted_at IS NULL LIMIT 1) AND type_reponse = 'choix');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, reponse_pays_id, explication, difficulte)
SELECT 'cuisine', 'saisie', 'jouable', 'Cuisine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ZA'), 'recette_culinaire', (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Bobotie' AND upper(pa.code_iso2) = 'ZA' AND r.deleted_at IS NULL LIMIT 1), 'carte', 'De quel pays vient ce plat : Bobotie ?', '{}'::text[], (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ZA'),
       'Bobotie : un plat de la fiche pays.', 1
 WHERE (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Bobotie' AND upper(pa.code_iso2) = 'ZA' AND r.deleted_at IS NULL LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE module_code = 'cuisine' AND type_source = 'recette_culinaire' AND source_id = (SELECT r.id FROM country_profile.recette_culinaire r JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id JOIN shared.pays pa ON pa.id = f.pays_id WHERE r.titre = 'Bobotie' AND upper(pa.code_iso2) = 'ZA' AND r.deleted_at IS NULL LIMIT 1) AND type_reponse = 'carte');

COMMIT;
