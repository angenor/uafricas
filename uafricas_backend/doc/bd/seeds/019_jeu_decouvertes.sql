-- ============================================================================
--  Seed 019 — Les Découvertes (feature 028) : 10 découvertes
-- ============================================================================
--  GÉNÉRÉ par seeds/outils/generer_019_decouvertes.py depuis
--  seeds/outils/decouvertes.json : ne pas modifier à la main.
--  Faits vérifiés : specs/028-decouvertes/research.md (R5).
--  Suppose la migration 53. Schémas : uafricas_frontend/public/images/jeu/decouvertes/.
--  Idempotent.
-- ============================================================================

BEGIN;

-- L'os qui compte (os-ishango)
INSERT INTO jeu.decouverte (slug, titre, objet, accroche, domaine, epoque, annee_tri, pays_id, auteur,
                             personnalite_id, revelation, schema_url, schema_alt, sources_titres,
                             sources_urls, etat)
VALUES ('os-ishango', 'L''os qui compte', 'Un os gravé de 168 encoches, en trois colonnes', 'Il y a vingt mille ans, quelqu''un a gravé des traits sur un os, en rangées soigneusement séparées. Pourquoi ?', 'mathematiques',
        'Il y a environ 20 000 ans', -18000, (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'CD'), 'Les habitants d''Ishango, au bord du lac Édouard', NULL,
        'L''os a été trouvé en 1950 par le géologue Jean de Heinzelin à Ishango, au bord du lac Édouard, là où naît la Semliki, en République démocratique du Congo. Il est daté d''environ 20 000 ans, une date encore discutée. C''est l''un des plus anciens objets connus qui portent des traces de calcul.', '/images/jeu/decouvertes/os-ishango.svg', 'Un os allongé, vu de côté, avec un éclat de quartz fiché à une extrémité et trois colonnes d''encoches.',
        ARRAY['Os d''Ishango — Wikipédia']::text[], ARRAY['https://fr.wikipedia.org/wiki/Os_d%27Ishango']::text[], 'publiee')
ON CONFLICT (slug) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'os-ishango'), 1, 'Un manche d''outil', 'C''est un os de babouin long d''une dizaine de centimètres. À une extrémité, un éclat de quartz est fiché : l''objet servait sans doute aussi d''outil pour graver ou couper.', 'L''os seul apparaît, avec l''éclat de quartz au bout.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'os-ishango'), 2, 'Des encoches en rangées', 'Sur trois faces, 168 encoches sont groupées en trois colonnes. Les groupes sont nettement séparés : ce ne sont pas des marques de décoration au hasard.', 'Les trois colonnes d''encoches apparaissent le long de l''os.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'os-ishango'), 3, 'Compter par groupes', 'Dans une colonne, les groupes comptent 11, 13, 17 et 19 traits ; dans une autre, 11, 21, 19 et 9. Les deux colonnes font chacune 60. L''os a probablement servi à compter et à garder une trace.', 'Une colonne est mise en évidence, ses groupes de traits séparés.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'os-ishango'), 4, 'Des lectures discutées', 'Certains y ont vu un calendrier lunaire, d''autres une suite de nombres premiers (11, 13, 17, 19). Ces lectures sont aujourd''hui discutées par les spécialistes ; l''idée d''un outil de comptage reste la plus prudente.', 'Des points d''interrogation se posent à côté des groupes de traits.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, bonne_reponse, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'mathematiques', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'CD'), (SELECT id FROM jeu.decouverte WHERE slug = 'os-ishango'), 'choix', 'À quoi l''os d''Ishango a-t-il le plus probablement servi ?', ARRAY['À jouer de la musique', 'À coudre des peaux', 'À compter et garder une trace', 'À tailler des pierres de construction']::text[], 3,
       'Ses 168 encoches, groupées en colonnes bien séparées, en font l''un des plus anciens outils de comptage connus. Les lectures en calendrier lunaire ou en nombres premiers restent discutées.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'os-ishango') AND type_reponse = 'choix');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, solution, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'mathematiques', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'CD'), (SELECT id FROM jeu.decouverte WHERE slug = 'os-ishango'), 'ordre', 'Remettez dans l''ordre, du plus ancien au plus récent.', ARRAY['Gravure des encoches sur l''os', 'Lecture des groupes de 11, 13, 17 et 19 traits', 'Découverte à Ishango par Jean de Heinzelin']::text[], ARRAY[1, 3, 2]::smallint[],
       'L''os est gravé il y a environ 20 000 ans, trouvé en 1950, puis étudié par les chercheurs, qui ont relevé les groupes de traits de chaque colonne.', 2
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'os-ishango') AND type_reponse = 'ordre');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, reponse_pays_id, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'mathematiques', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'CD'), (SELECT id FROM jeu.decouverte WHERE slug = 'os-ishango'), 'carte', 'Dans quel pays l''os d''Ishango a-t-il été trouvé ?', '{}'::text[], (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'CD'),
       'À Ishango, au bord du lac Édouard, en République démocratique du Congo.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'os-ishango') AND type_reponse = 'carte');

-- Le fer qui devient acier (acier-haya)
INSERT INTO jeu.decouverte (slug, titre, objet, accroche, domaine, epoque, annee_tri, pays_id, auteur,
                             personnalite_id, revelation, schema_url, schema_alt, sources_titres,
                             sources_urls, etat)
VALUES ('acier-haya', 'Le fer qui devient acier', 'Un four en argile et ses tuyères, au bord du lac Victoria', 'Pour faire de l''acier, il faut beaucoup de chaleur et un peu de carbone. Comment y arriver avec de l''argile, du charbon de bois et du minerai ?', 'metallurgie',
        'Il y a 1 500 à 2 000 ans', 100, (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'TZ'), 'Les forgerons haya', NULL,
        'Les Haya vivent à l''ouest du lac Victoria, dans la région de Kagera, en Tanzanie. En 1978, l''archéologue Peter Schmidt et l''ingénieur Donald Avery ont publié dans la revue Science les fouilles de leurs anciens fours : de l''acier carboné y était produit il y a 1 500 à 2 000 ans. La façon exacte dont ces fours chauffaient fait encore débat.', '/images/jeu/decouvertes/acier-haya.svg', 'Un four en forme de cône, coupé pour montrer l''intérieur, avec des tuyaux d''argile qui y entrent à la base.',
        ARRAY['Iron metallurgy in Africa — Wikipedia', 'P. Schmidt et D. H. Avery, « Complex iron smelting and prehistoric culture in Tanzania », Science, 1978']::text[], ARRAY['https://en.wikipedia.org/wiki/Iron_metallurgy_in_Africa', 'https://doi.org/10.1126/science.201.4361.1085']::text[], 'publiee')
ON CONFLICT (slug) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'acier-haya'), 1, 'Un four d''argile', 'Le four est un cône d''argile et de scories, haut comme un enfant. On le remplit de charbon de bois et de minerai de fer, couche par couche.', 'Le four en coupe apparaît, avec les couches de charbon et de minerai.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'acier-haya'), 2, 'Souffler l''air', 'Des soufflets poussent l''air dans le four par des tuyères, des tuyaux d''argile. Plus il y a d''air, plus le charbon brûle fort.', 'Les tuyères et des flèches d''air apparaissent à la base du four.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'acier-haya'), 3, 'Des tuyères dans le feu', 'Selon les fouilles de Schmidt et Avery, les tuyères entraient profondément dans le four : l''air y était réchauffé avant d''atteindre le charbon. Cette explication est discutée par d''autres spécialistes.', 'La partie des tuyères plongée dans le four est mise en évidence.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'acier-haya'), 4, 'Du fer à l''acier', 'Le minerai se réduit en fer, et le carbone du charbon s''y mêle. Avec la bonne quantité de carbone, on obtient de l''acier : un métal plus dur, qui garde mieux son tranchant.', 'Une loupe de métal apparaît au fond du four.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'acier-haya'), 5, 'Une technique qui se transmet', 'Ces savoirs se transmettaient entre forgerons. En 1976, des anciens haya ont reconstruit un four devant les chercheurs, qui ont pu observer la fonte.', 'Le four entier est montré, avec des fumées au sommet.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, bonne_reponse, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'metallurgie', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'TZ'), (SELECT id FROM jeu.decouverte WHERE slug = 'acier-haya'), 'choix', 'Qu''apporte le charbon de bois au fer pour en faire de l''acier ?', ARRAY['Du carbone', 'De l''eau', 'Du sel', 'Du cuivre']::text[], 1,
       'L''acier est du fer qui contient un peu de carbone. Dans le four, le carbone du charbon de bois se mêle au fer réduit.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'acier-haya') AND type_reponse = 'choix');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, solution, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'metallurgie', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'TZ'), (SELECT id FROM jeu.decouverte WHERE slug = 'acier-haya'), 'ordre', 'Remettez la fonte dans l''ordre.', ARRAY['Le carbone se mêle au fer', 'Le minerai se réduit en fer', 'Souffler l''air par les tuyères', 'Remplir le four de charbon et de minerai']::text[], ARRAY[4, 3, 2, 1]::smallint[],
       'On charge le four, l''air fait brûler le charbon, le minerai se réduit en fer, puis le carbone s''y mêle.', 2
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'acier-haya') AND type_reponse = 'ordre');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, reponse_pays_id, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'metallurgie', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'TZ'), (SELECT id FROM jeu.decouverte WHERE slug = 'acier-haya'), 'carte', 'Dans quel pays vivent les Haya, ces forgerons du lac Victoria ?', '{}'::text[], (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'TZ'),
       'Les Haya vivent dans la région de Kagera, à l''ouest du lac Victoria, en Tanzanie.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'acier-haya') AND type_reponse = 'carte');

-- L'escalier de pierre (pyramide-djeser)
INSERT INTO jeu.decouverte (slug, titre, objet, accroche, domaine, epoque, annee_tri, pays_id, auteur,
                             personnalite_id, revelation, schema_url, schema_alt, sources_titres,
                             sources_urls, etat)
VALUES ('pyramide-djeser', 'L''escalier de pierre', 'Six terrasses de pierre empilées, à Saqqarah', 'Avant elle, les tombeaux royaux étaient des bancs de briques. Comment passe-t-on d''un banc à une montagne de pierre ?', 'architecture',
        'Vers 2670–2650 avant notre ère', -2660, (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'EG'), 'Imhotep, selon la tradition', NULL,
        'La pyramide à degrés du roi Djéser se dresse à Saqqarah, en Égypte, vers 2670–2650 avant notre ère. La tradition l''attribue à Imhotep, conseiller du roi, dont le nom figure sur une base de statue trouvée sur le site. C''est le plus ancien édifice colossal en pierre taillée d''Égypte.', '/images/jeu/decouvertes/pyramide-djeser.svg', 'Un banc rectangulaire en pierre, puis des terrasses de plus en plus petites empilées au-dessus, formant un escalier géant.',
        ARRAY['Pyramide de Djéser — Wikipédia']::text[], ARRAY['https://fr.wikipedia.org/wiki/Pyramide_de_Dj%C3%A9ser']::text[], 'publiee')
ON CONFLICT (slug) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'pyramide-djeser'), 1, 'Le mastaba', 'Les rois étaient d''abord enterrés sous des mastabas : des bancs de briques crues, plats et rectangulaires, au-dessus d''un puits funéraire.', 'Un mastaba bas et rectangulaire apparaît.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'pyramide-djeser'), 2, 'La pierre taillée', 'Pour Djéser, on bâtit en blocs de calcaire taillés : un matériau qui dure, mais qu''il faut extraire, tailler et hisser.', 'Le mastaba devient de pierre, ses blocs dessinés.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'pyramide-djeser'), 3, 'Empiler des terrasses', 'Les bâtisseurs posent sur le premier banc des terrasses de plus en plus petites. La pyramide en compte d''abord quatre, puis six.', 'Des terrasses s''empilent au-dessus du mastaba.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'pyramide-djeser'), 4, 'Un escalier vers le ciel', 'Le monument atteint une soixantaine de mètres. Ses degrés évoquent un escalier par lequel le roi monte vers le ciel.', 'La pyramide à six degrés est complète.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'pyramide-djeser'), 5, 'Vers les pyramides lisses', 'Les rois suivants comblent les degrés pour obtenir des faces lisses : à Gizeh, un siècle plus tard, les grandes pyramides sont nées de cette première expérience.', 'Le contour d''une pyramide lisse se dessine en pointillé autour de l''escalier.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, bonne_reponse, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'architecture', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'EG'), (SELECT id FROM jeu.decouverte WHERE slug = 'pyramide-djeser'), 'choix', 'Quelle forme de tombeau la pyramide de Djéser a-t-elle prolongée ?', ARRAY['La grotte creusée', 'Le mastaba', 'Le tumulus de terre', 'La tour ronde']::text[], 2,
       'On a posé sur un premier banc funéraire, le mastaba, des terrasses de plus en plus petites.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'pyramide-djeser') AND type_reponse = 'choix');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, solution, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'architecture', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'EG'), (SELECT id FROM jeu.decouverte WHERE slug = 'pyramide-djeser'), 'ordre', 'Remettez les étapes de la construction dans l''ordre.', ARRAY['Des pyramides aux faces lisses', 'Six terrasses empilées', 'Un mastaba de pierre', 'Quatre terrasses empilées']::text[], ARRAY[3, 4, 2, 1]::smallint[],
       'Du banc funéraire aux six degrés de Djéser, puis aux pyramides lisses de Gizeh.', 2
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'pyramide-djeser') AND type_reponse = 'ordre');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, reponse_pays_id, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'architecture', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'EG'), (SELECT id FROM jeu.decouverte WHERE slug = 'pyramide-djeser'), 'carte', 'Dans quel pays se trouve la pyramide de Djéser ?', '{}'::text[], (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'EG'),
       'À Saqqarah, près du Caire, en Égypte.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'pyramide-djeser') AND type_reponse = 'carte');

-- La maison du savoir (qarawiyyin)
INSERT INTO jeu.decouverte (slug, titre, objet, accroche, domaine, epoque, annee_tri, pays_id, auteur,
                             personnalite_id, revelation, schema_url, schema_alt, sources_titres,
                             sources_urls, etat)
VALUES ('qarawiyyin', 'La maison du savoir', 'Une mosquée devenue école, au cœur de la médina de Fès', 'Où se trouve le plus ancien établissement d''enseignement encore en activité au monde ?', 'savoir',
        'Fondée en 859', 859, (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'MA'), 'Fatima al-Fihri, selon la tradition', NULL,
        'Selon la tradition, rapportée par l''historien Ibn Abi Zar au XIVᵉ siècle, Fatima al-Fihri a fondé la mosquée al-Qarawiyyin à Fès, au Maroc, en 859, avec l''héritage de son père. L''UNESCO et le Livre Guinness des records la décrivent comme le plus ancien établissement d''enseignement encore en activité.', '/images/jeu/decouvertes/qarawiyyin.svg', 'Le plan d''une mosquée avec sa cour, des salles d''étude autour, et des rayons de livres.',
        ARRAY['Université Al Quaraouiyine — Wikipédia']::text[], ARRAY['https://fr.wikipedia.org/wiki/Universit%C3%A9_Al_Quaraouiyine']::text[], 'publiee')
ON CONFLICT (slug) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'qarawiyyin'), 1, 'Une mosquée de quartier', 'Au IXᵉ siècle, Fès accueille des familles venues de Kairouan. L''une d''elles finance une mosquée dans le quartier des Kairouanais : al-Qarawiyyin.', 'Le plan de la mosquée et de sa cour apparaît.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'qarawiyyin'), 2, 'On y enseigne', 'Autour des prières, des maîtres enseignent le droit, la grammaire, la théologie. L''enseignement y est attesté au plus tard au XIIᵉ siècle.', 'Des salles d''étude se dessinent autour de la cour.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'qarawiyyin'), 3, 'Une bibliothèque', 'La mosquée réunit des manuscrits de toutes les disciplines, de l''astronomie à la médecine. Sa bibliothèque, restaurée, est l''une des plus anciennes d''Afrique.', 'Des rayons de livres apparaissent dans une salle.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'qarawiyyin'), 4, 'Des savants de passage', 'Des savants du Maghreb et d''al-Andalus y étudient ou y enseignent ; on y délivre une licence d''enseigner, l''ijaza.', 'Des flèches relient la mosquée à d''autres villes.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'qarawiyyin'), 5, 'Une université d''aujourd''hui', 'En 1963, al-Qarawiyyin devient une université d''État marocaine. Plus de onze siècles après sa fondation, on y étudie toujours.', 'L''ensemble du plan est complet, la cour au centre.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, bonne_reponse, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'savoir', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'MA'), (SELECT id FROM jeu.decouverte WHERE slug = 'qarawiyyin'), 'choix', 'Selon la tradition, qui a fondé al-Qarawiyyin en 859 ?', ARRAY['Fatima al-Fihri', 'Mansa Moussa', 'Ibn Battuta', 'Ibn Khaldoun']::text[], 1,
       'Selon la tradition, rapportée au XIVᵉ siècle, Fatima al-Fihri l''a fondée avec l''héritage de son père.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'qarawiyyin') AND type_reponse = 'choix');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, solution, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'savoir', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'MA'), (SELECT id FROM jeu.decouverte WHERE slug = 'qarawiyyin'), 'ordre', 'Remettez l''histoire d''al-Qarawiyyin dans l''ordre.', ARRAY['Université d''État en 1963', 'Enseignement attesté au XIIᵉ siècle', 'Fondation de la mosquée']::text[], ARRAY[3, 2, 1]::smallint[],
       'Fondée en 859 selon la tradition, elle enseigne au plus tard au XIIᵉ siècle et devient université d''État en 1963.', 2
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'qarawiyyin') AND type_reponse = 'ordre');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, reponse_pays_id, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'savoir', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'MA'), (SELECT id FROM jeu.decouverte WHERE slug = 'qarawiyyin'), 'carte', 'Dans quel pays se trouve al-Qarawiyyin ?', '{}'::text[], (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'MA'),
       'À Fès, au Maroc.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'qarawiyyin') AND type_reponse = 'carte');

-- Les pages sauvées (manuscrits-tombouctou)
INSERT INTO jeu.decouverte (slug, titre, objet, accroche, domaine, epoque, annee_tri, pays_id, auteur,
                             personnalite_id, revelation, schema_url, schema_alt, sources_titres,
                             sources_urls, etat)
VALUES ('manuscrits-tombouctou', 'Les pages sauvées', 'Des milliers de manuscrits sur l''astronomie, le droit, la médecine', 'En 2012, une ville a dû faire sortir en secret des centaines de milliers de livres. Lesquels, et pourquoi ?', 'savoir',
        'Du XIIIᵉ au XIXᵉ siècle', 1500, (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ML'), 'Les savants et copistes de Tombouctou', NULL,
        'Tombouctou, au Mali, fut un grand centre d''études. Ses manuscrits, la plupart des XVIIᵉ–XIXᵉ siècles et les plus anciens du XIIIᵉ, traitent d''astronomie, de mathématiques, de médecine, de droit et d''histoire. En 2012–2013, environ 350 000 manuscrits ont été évacués vers Bamako, sous la conduite d''Abdel Kader Haidara.', '/images/jeu/decouvertes/manuscrits-tombouctou.svg', 'Une page de manuscrit avec un schéma d''étoiles, des malles pleines de livres et une route vers Bamako.',
        ARRAY['Manuscrits de Tombouctou — Wikipédia']::text[], ARRAY['https://fr.wikipedia.org/wiki/Manuscrits_de_Tombouctou']::text[], 'publiee')
ON CONFLICT (slug) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'manuscrits-tombouctou'), 1, 'Une ville d''études', 'Aux XVᵉ et XVIᵉ siècles, Tombouctou attire des savants autour de ses mosquées, Sankoré et Djingareyber. On y enseigne et on y copie des livres.', 'La silhouette de la ville et d''une mosquée apparaît.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'manuscrits-tombouctou'), 2, 'Copier pour transmettre', 'Les copistes reproduisent les textes à la main, sur papier, en arabe et parfois en songhaï ou en peul. Chaque famille garde sa bibliothèque.', 'Une page manuscrite se remplit de lignes.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'manuscrits-tombouctou'), 3, 'Tous les savoirs', 'Les manuscrits parlent d''astronomie, de mathématiques, de médecine, de droit, de grammaire et d''histoire : des calculs du calendrier aux remèdes par les plantes.', 'Un schéma d''étoiles et des chiffres apparaissent sur la page.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'manuscrits-tombouctou'), 4, '2012 : les faire sortir', 'Quand la ville est occupée par des groupes armés, des bibliothécaires dirigés par Abdel Kader Haidara cachent les manuscrits dans des malles et les font passer vers Bamako.', 'Des malles pleines de livres suivent une route pointillée.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'manuscrits-tombouctou'), 5, 'Les conserver', 'Environ 350 000 manuscrits sont mis à l''abri ; quelques milliers ont été brûlés. Ils sont aujourd''hui restaurés et numérisés pour être lus partout.', 'Les malles arrivent, une page est photographiée.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, bonne_reponse, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'savoir', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ML'), (SELECT id FROM jeu.decouverte WHERE slug = 'manuscrits-tombouctou'), 'choix', 'Lequel de ces sujets trouve-t-on dans les manuscrits de Tombouctou ?', ARRAY['L''astronomie', 'La photographie', 'L''aviation', 'L''électricité']::text[], 1,
       'On y trouve de l''astronomie, des mathématiques, de la médecine, du droit, de la grammaire et de l''histoire.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'manuscrits-tombouctou') AND type_reponse = 'choix');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, solution, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'savoir', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ML'), (SELECT id FROM jeu.decouverte WHERE slug = 'manuscrits-tombouctou'), 'ordre', 'Remettez dans l''ordre le trajet des manuscrits.', ARRAY['Évacués en malles vers Bamako', 'Gardés dans des bibliothèques familiales', 'Copiés à la main à Tombouctou', 'Restaurés et numérisés']::text[], ARRAY[3, 2, 1, 4]::smallint[],
       'Copiés et gardés par les familles pendant des siècles, ils ont été évacués en 2012–2013, puis restaurés et numérisés.', 2
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'manuscrits-tombouctou') AND type_reponse = 'ordre');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, reponse_pays_id, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'savoir', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ML'), (SELECT id FROM jeu.decouverte WHERE slug = 'manuscrits-tombouctou'), 'carte', 'Dans quel pays se trouve Tombouctou ?', '{}'::text[], (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ML'),
       'Tombouctou est au Mali, au bord du fleuve Niger.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'manuscrits-tombouctou') AND type_reponse = 'carte');

-- Voir à travers le corps (tomodensitometrie-cormack)
INSERT INTO jeu.decouverte (slug, titre, objet, accroche, domaine, epoque, annee_tri, pays_id, auteur,
                             personnalite_id, revelation, schema_url, schema_alt, sources_titres,
                             sources_urls, etat)
VALUES ('tomodensitometrie-cormack', 'Voir à travers le corps', 'Une image en coupe du corps, calculée à partir de rayons X', 'Une radio classique écrase tout le corps sur une seule image. Comment voir une tranche, sans ouvrir ?', 'medecine',
        '1963–1964, prix Nobel en 1979', 1963, (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ZA'), 'Allan MacLeod Cormack', NULL,
        'Allan Cormack est né en 1924 à Johannesburg, en Afrique du Sud. En 1963 et 1964, il publie la méthode mathématique qui permet de reconstruire une coupe du corps à partir de nombreuses mesures de rayons X. Il reçoit en 1979 le prix Nobel de physiologie ou médecine, avec l''ingénieur Godfrey Hounsfield, pour la tomodensitométrie, le « scanner ».', '/images/jeu/decouvertes/tomodensitometrie-cormack.svg', 'Une coupe ronde du corps traversée par des rayons venus de plusieurs directions, et une grille de cases qui se remplit.',
        ARRAY['Allan MacLeod Cormack — Wikipédia']::text[], ARRAY['https://fr.wikipedia.org/wiki/Allan_MacLeod_Cormack']::text[], 'publiee')
ON CONFLICT (slug) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'tomodensitometrie-cormack'), 1, 'Un rayon, une mesure', 'Un rayon X traverse le corps. À la sortie, on mesure ce qu''il reste : les os en absorbent beaucoup, les tissus mous peu.', 'Un seul rayon traverse une coupe ronde du corps.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'tomodensitometrie-cormack'), 2, 'Tourner autour', 'On répète la mesure sous de nombreux angles, en tournant autour du patient. Chaque mesure résume tout ce que le rayon a traversé.', 'Des rayons venus de plusieurs directions traversent la coupe.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'tomodensitometrie-cormack'), 3, 'Découper en cases', 'On imagine la tranche découpée en petites cases. Chaque mesure est la somme de ce qu''absorbent les cases traversées par le rayon.', 'Une grille de cases recouvre la coupe.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'tomodensitometrie-cormack'), 4, 'Reconstruire l''image', 'Un physicien montre, en 1963 et 1964, qu''avec assez de mesures on peut calculer la valeur de chaque case. Les cases, mises en nuances de gris, forment l''image de la tranche.', 'Les cases se remplissent de gris, une forme apparaît au centre.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'tomodensitometrie-cormack'), 5, 'Le scanner', 'Godfrey Hounsfield construit la première machine en 1971. Le scanner montre aujourd''hui une hémorragie, une tumeur ou une fracture sans opérer.', 'L''anneau d''un scanner entoure la coupe.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, bonne_reponse, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'medecine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ZA'), (SELECT id FROM jeu.decouverte WHERE slug = 'tomodensitometrie-cormack'), 'choix', 'Qu''a apporté Allan Cormack à l''invention du scanner ?', ARRAY['La méthode mathématique pour reconstruire une coupe', 'La découverte des rayons X', 'Le premier microscope électronique', 'L''anesthésie générale']::text[], 1,
       'Cormack a montré comment calculer l''image d''une tranche du corps à partir de nombreuses mesures de rayons X.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'tomodensitometrie-cormack') AND type_reponse = 'choix');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, solution, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'medecine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ZA'), (SELECT id FROM jeu.decouverte WHERE slug = 'tomodensitometrie-cormack'), 'ordre', 'Remettez dans l''ordre le principe du scanner.', ARRAY['Répéter la mesure sous de nombreux angles', 'Afficher l''image de la tranche', 'Calculer la valeur de chaque case', 'Faire traverser le corps par un rayon X']::text[], ARRAY[4, 1, 3, 2]::smallint[],
       'Mesurer, répéter autour du patient, calculer chaque case, puis afficher la coupe.', 2
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'tomodensitometrie-cormack') AND type_reponse = 'ordre');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, reponse_pays_id, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'medecine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ZA'), (SELECT id FROM jeu.decouverte WHERE slug = 'tomodensitometrie-cormack'), 'carte', 'Dans quel pays Allan Cormack est-il né ?', '{}'::text[], (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'ZA'),
       'À Johannesburg, en Afrique du Sud, en 1924.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'tomodensitometrie-cormack') AND type_reponse = 'carte');

-- Filmer une réaction (femtochimie-zewail)
INSERT INTO jeu.decouverte (slug, titre, objet, accroche, domaine, epoque, annee_tri, pays_id, auteur,
                             personnalite_id, revelation, schema_url, schema_alt, sources_titres,
                             sources_urls, etat)
VALUES ('femtochimie-zewail', 'Filmer une réaction', 'Deux éclairs de laser, à un millionième de milliardième de seconde d''écart', 'Quand deux molécules réagissent, tout se joue en un temps si court qu''aucune caméra ne peut le voir. Sauf…', 'chimie',
        'Années 1980, prix Nobel en 1999', 1987, (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'EG'), 'Ahmed Zewail', NULL,
        'Ahmed Zewail est né en 1946 à Damanhour, en Égypte. Avec des impulsions laser d''une femtoseconde, il a pu observer les molécules pendant qu''elles réagissent. Il a reçu en 1999 le prix Nobel de chimie pour cette « femtochimie ». Il est mort en 2016.', '/images/jeu/decouvertes/femtochimie-zewail.svg', 'Une molécule qui se sépare en deux, éclairée par deux impulsions de laser successives.',
        ARRAY['Ahmed Zewail — Wikipédia']::text[], ARRAY['https://fr.wikipedia.org/wiki/Ahmed_Zewail']::text[], 'publiee')
ON CONFLICT (slug) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'femtochimie-zewail'), 1, 'Une réaction trop rapide', 'Quand une molécule se casse ou se forme, les atomes bougent en quelques femtosecondes : un millionième de milliardième de seconde.', 'Une molécule de deux atomes liés apparaît.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'femtochimie-zewail'), 2, 'Le premier éclair', 'Une première impulsion laser, très brève, « déclenche » la réaction : elle donne aux molécules l''énergie de se transformer.', 'Un premier éclair frappe la molécule.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'femtochimie-zewail'), 3, 'Le second éclair', 'Une seconde impulsion arrive un tout petit peu plus tard et « photographie » l''état de la molécule à cet instant précis.', 'Un second éclair arrive, la molécule s''étire.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'femtochimie-zewail'), 4, 'Image par image', 'En changeant à chaque fois l''écart entre les deux éclairs, on obtient une suite d''images : le film de la réaction, avec ses états de transition.', 'Une suite de petites images montre la molécule se séparer.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, bonne_reponse, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'chimie', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'EG'), (SELECT id FROM jeu.decouverte WHERE slug = 'femtochimie-zewail'), 'choix', 'Quel outil Ahmed Zewail utilisait-il pour observer les réactions chimiques ?', ARRAY['Un télescope', 'Des impulsions laser ultracourtes', 'Un microscope optique', 'Un aimant géant']::text[], 2,
       'Deux impulsions laser d''une femtoseconde : l''une déclenche la réaction, l''autre l''observe un instant plus tard.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'femtochimie-zewail') AND type_reponse = 'choix');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, solution, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'chimie', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'EG'), (SELECT id FROM jeu.decouverte WHERE slug = 'femtochimie-zewail'), 'ordre', 'Remettez dans l''ordre la méthode de la femtochimie.', ARRAY['On assemble les images en film', 'Un second éclair photographie la molécule', 'Un premier éclair déclenche la réaction', 'On change l''écart entre les éclairs']::text[], ARRAY[3, 2, 4, 1]::smallint[],
       'Déclencher, observer, recommencer à un autre instant, puis assembler les images.', 2
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'femtochimie-zewail') AND type_reponse = 'ordre');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, reponse_pays_id, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'chimie', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'EG'), (SELECT id FROM jeu.decouverte WHERE slug = 'femtochimie-zewail'), 'carte', 'Dans quel pays Ahmed Zewail est-il né ?', '{}'::text[], (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'EG'),
       'À Damanhour, en Égypte, en 1946.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'femtochimie-zewail') AND type_reponse = 'carte');

-- Le cœur à distance (cardiopad-zang)
INSERT INTO jeu.decouverte (slug, titre, objet, accroche, domaine, epoque, annee_tri, pays_id, auteur,
                             personnalite_id, revelation, schema_url, schema_alt, sources_titres,
                             sources_urls, etat)
VALUES ('cardiopad-zang', 'Le cœur à distance', 'Une tablette reliée à des électrodes', 'Comment faire examiner le cœur d''un patient de village par un cardiologue qui se trouve à des centaines de kilomètres ?', 'medecine',
        'Années 2010', 2014, (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'CM'), 'Arthur Zang', NULL,
        'Arthur Zang, ingénieur camerounais, a conçu le Cardiopad pendant ses études, en voyant combien le Cameroun comptait peu de cardiologues. Il a reçu en 2014 un prix Rolex à l''esprit d''entreprise (jeune lauréat), puis en 2016 le prix africain de l''innovation en ingénierie de la Royal Academy of Engineering. Sa société, Himore Medical, produit les tablettes.', '/images/jeu/decouvertes/cardiopad-zang.svg', 'Un patient avec des électrodes sur la poitrine, une tablette, des ondes radio vers une antenne, et un médecin devant un écran.',
        ARRAY['Arthur Zang — Wikipédia']::text[], ARRAY['https://fr.wikipedia.org/wiki/Arthur_Zang']::text[], 'publiee')
ON CONFLICT (slug) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'cardiopad-zang'), 1, 'Des électrodes', 'Un infirmier pose des électrodes sur la poitrine du patient. Elles captent l''activité électrique du cœur.', 'Un patient avec des électrodes sur la poitrine apparaît.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'cardiopad-zang'), 2, 'L''électrocardiogramme', 'La tablette enregistre l''électrocardiogramme : la courbe des battements du cœur, que le cardiologue sait lire.', 'Une courbe de battements s''affiche sur la tablette.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'cardiopad-zang'), 3, 'Par le réseau mobile', 'L''enregistrement part par le réseau téléphonique, là où il n''y a pas de cardiologue sur place.', 'Des ondes partent de la tablette vers une antenne.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'cardiopad-zang'), 4, 'Le diagnostic revient', 'Un cardiologue lit la courbe à distance et renvoie son interprétation, qui guide le soin du patient.', 'Un médecin devant un écran renvoie une réponse vers la tablette.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, bonne_reponse, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'medecine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'CM'), (SELECT id FROM jeu.decouverte WHERE slug = 'cardiopad-zang'), 'choix', 'Que transmet le Cardiopad au cardiologue ?', ARRAY['La tension artérielle seule', 'Une radio des poumons', 'Une prise de sang', 'L''électrocardiogramme du patient']::text[], 4,
       'La tablette enregistre l''électrocardiogramme et l''envoie par le réseau mobile à un cardiologue.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'cardiopad-zang') AND type_reponse = 'choix');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, solution, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'medecine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'CM'), (SELECT id FROM jeu.decouverte WHERE slug = 'cardiopad-zang'), 'ordre', 'Remettez dans l''ordre un examen avec le Cardiopad.', ARRAY['Enregistrer l''électrocardiogramme', 'L''envoyer par le réseau mobile', 'Poser les électrodes sur la poitrine', 'Recevoir l''interprétation du cardiologue']::text[], ARRAY[3, 1, 2, 4]::smallint[],
       'Électrodes, enregistrement, envoi, puis réponse du cardiologue.', 2
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'cardiopad-zang') AND type_reponse = 'ordre');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, reponse_pays_id, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'medecine', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'CM'), (SELECT id FROM jeu.decouverte WHERE slug = 'cardiopad-zang'), 'carte', 'De quel pays vient Arthur Zang, l''inventeur du Cardiopad ?', '{}'::text[], (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'CM'),
       'Arthur Zang est camerounais.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'cardiopad-zang') AND type_reponse = 'carte');

-- Le vent qui éclaire (eolienne-kamkwamba)
INSERT INTO jeu.decouverte (slug, titre, objet, accroche, domaine, epoque, annee_tri, pays_id, auteur,
                             personnalite_id, revelation, schema_url, schema_alt, sources_titres,
                             sources_urls, etat)
VALUES ('eolienne-kamkwamba', 'Le vent qui éclaire', 'Une éolienne en bois de gommier et pièces de vélo', 'Un adolescent sans argent veut de la lumière chez lui. Il trouve la réponse dans un livre de bibliothèque et à la décharge.', 'energie',
        'Vers 2002', 2002, (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'MW'), 'William Kamkwamba', NULL,
        'William Kamkwamba, né en 1987 au Malawi, a dû quitter l''école pendant la famine de 2001–2002. Vers 2002, à 14 ans, il a construit sa première éolienne en s''aidant du livre Using Energy trouvé à la bibliothèque du village. Son histoire est racontée dans le livre The Boy Who Harnessed the Wind (2009).', '/images/jeu/decouvertes/eolienne-kamkwamba.svg', 'Une tour en poteaux de bois, des pales en haut, une roue de vélo et une dynamo reliées à une ampoule.',
        ARRAY['William Kamkwamba — Wikipédia']::text[], ARRAY['https://fr.wikipedia.org/wiki/William_Kamkwamba']::text[], 'publiee')
ON CONFLICT (slug) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'eolienne-kamkwamba'), 1, 'Un livre', 'À la bibliothèque du village, un adolescent trouve Using Energy, un manuel qui explique comment le vent peut produire de l''électricité.', 'Un livre ouvert avec le dessin d''une éolienne apparaît.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'eolienne-kamkwamba'), 2, 'Une tour de bois', 'Il dresse une tour avec des poteaux de gommier bleu, un bois local, pour placer les pales en hauteur, là où le vent souffle plus fort.', 'Une tour en poteaux de bois se dresse.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'eolienne-kamkwamba'), 3, 'Les pales et la roue', 'Les pales, fixées à une roue de vélo, tournent au vent. La roue entraîne une dynamo de vélo.', 'Les pales et la roue de vélo apparaissent au sommet.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'eolienne-kamkwamba'), 4, 'La dynamo', 'Une dynamo transforme le mouvement en courant électrique : plus le vent souffle, plus elle tourne vite.', 'Un fil descend de la dynamo, des éclairs le parcourent.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'eolienne-kamkwamba'), 5, 'La lumière', 'Le courant allume des ampoules et fait marcher une radio dans la maison familiale. Plus tard, d''autres éoliennes serviront à pomper l''eau d''irrigation.', 'Une ampoule s''allume au pied de la tour.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, bonne_reponse, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'energie', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'MW'), (SELECT id FROM jeu.decouverte WHERE slug = 'eolienne-kamkwamba'), 'choix', 'Quelle pièce transforme le mouvement des pales en électricité dans l''éolienne de William Kamkwamba ?', ARRAY['Un moteur à essence', 'Une dynamo de vélo', 'Une batterie de voiture', 'Un panneau solaire']::text[], 2,
       'Les pales font tourner une roue de vélo, qui entraîne une dynamo : elle produit le courant.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'eolienne-kamkwamba') AND type_reponse = 'choix');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, solution, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'energie', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'MW'), (SELECT id FROM jeu.decouverte WHERE slug = 'eolienne-kamkwamba'), 'ordre', 'Remettez dans l''ordre le chemin de l''énergie.', ARRAY['L''ampoule s''allume', 'La dynamo produit du courant', 'Les pales entraînent la roue de vélo', 'Le vent fait tourner les pales']::text[], ARRAY[4, 3, 2, 1]::smallint[],
       'Vent, pales, roue, dynamo, lumière.', 2
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'eolienne-kamkwamba') AND type_reponse = 'ordre');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, reponse_pays_id, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'energie', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'MW'), (SELECT id FROM jeu.decouverte WHERE slug = 'eolienne-kamkwamba'), 'carte', 'Dans quel pays William Kamkwamba a-t-il construit son éolienne ?', '{}'::text[], (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'MW'),
       'Dans son village de Wimbe, au Malawi.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'eolienne-kamkwamba') AND type_reponse = 'carte');

-- L'horloge des restes (carbone-14-diop)
INSERT INTO jeu.decouverte (slug, titre, objet, accroche, domaine, epoque, annee_tri, pays_id, auteur,
                             personnalite_id, revelation, schema_url, schema_alt, sources_titres,
                             sources_urls, etat)
VALUES ('carbone-14-diop', 'L''horloge des restes', 'Un laboratoire qui mesure l''âge du charbon et des os', 'Un morceau de charbon trouvé dans une fouille : comment savoir s''il a mille ans ou dix mille ?', 'datation',
        'Laboratoire en service en 1966', 1966, (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'SN'), 'Cheikh Anta Diop', (SELECT id FROM country_profile.personnalite_connue WHERE nom_complet = 'Cheikh Anta Diop' AND deleted_at IS NULL LIMIT 1),
        'L''historien et physicien sénégalais Cheikh Anta Diop a fondé le laboratoire de datation au carbone 14 de l''IFAN, à Dakar : créé en 1963, il fonctionne à partir de 1966. C''est l''un des premiers laboratoires de radiocarbone d''Afrique, pour que l''histoire du continent puisse être datée sur place.', '/images/jeu/decouvertes/carbone-14-diop.svg', 'Un arbre vivant qui absorbe du carbone, puis un morceau de charbon dont le carbone 14 diminue au fil du temps, mesuré par un compteur.',
        ARRAY['Cheikh Anta Diop — Wikipédia', 'Datation par le carbone 14 — Wikipédia']::text[], ARRAY['https://fr.wikipedia.org/wiki/Cheikh_Anta_Diop', 'https://fr.wikipedia.org/wiki/Datation_par_le_carbone_14']::text[], 'publiee')
ON CONFLICT (slug) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'carbone-14-diop'), 1, 'Le vivant absorbe du carbone', 'Tout être vivant absorbe du carbone, dont une infime part est du carbone 14, un carbone radioactif, à la même proportion que l''air.', 'Un arbre vivant et des flèches de carbone apparaissent.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'carbone-14-diop'), 2, 'À la mort, l''horloge part', 'Quand l''être meurt, il n''en absorbe plus. Le carbone 14 qu''il contient se désintègre lentement : la moitié disparaît en environ 5 700 ans.', 'Un morceau de charbon remplace l''arbre, son carbone 14 diminue.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'carbone-14-diop'), 3, 'Mesurer ce qui reste', 'Au laboratoire, on mesure le carbone 14 qui reste dans l''échantillon : charbon de foyer, os, graine.', 'Un compteur mesure l''échantillon.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'carbone-14-diop'), 4, 'En déduire l''âge', 'Moins il reste de carbone 14, plus l''échantillon est ancien. Le calcul donne son âge, jusqu''à environ 50 000 ans.', 'Une courbe de décroissance relie la mesure à un âge.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ((SELECT id FROM jeu.decouverte WHERE slug = 'carbone-14-diop'), 5, 'Dater l''Afrique en Afrique', 'Avec le laboratoire de l''IFAN, les chercheurs africains peuvent dater eux-mêmes les fouilles du continent, sans envoyer leurs échantillons à l''étranger.', 'Le laboratoire et la carte de l''Afrique apparaissent.')
ON CONFLICT (decouverte_id, ordre) DO NOTHING;
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, bonne_reponse, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'datation', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'SN'), (SELECT id FROM jeu.decouverte WHERE slug = 'carbone-14-diop'), 'choix', 'Pourquoi le carbone 14 permet-il de dater un reste ancien ?', ARRAY['Il change de couleur avec le temps', 'Il disparaît lentement après la mort, à un rythme connu', 'Il ne se trouve que dans les pierres', 'Il augmente chaque année après la mort']::text[], 2,
       'Après la mort, le carbone 14 n''est plus renouvelé et se désintègre à un rythme connu : la moitié en environ 5 700 ans.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'carbone-14-diop') AND type_reponse = 'choix');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, solution, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'datation', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'SN'), (SELECT id FROM jeu.decouverte WHERE slug = 'carbone-14-diop'), 'ordre', 'Remettez dans l''ordre le principe de la datation au carbone 14.', ARRAY['Le carbone 14 se désintègre lentement', 'L''être vivant absorbe du carbone 14', 'Il meurt et n''en absorbe plus', 'On mesure ce qui reste et on en déduit l''âge']::text[], ARRAY[2, 3, 1, 4]::smallint[],
       'Absorption pendant la vie, arrêt à la mort, désintégration, mesure.', 2
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'carbone-14-diop') AND type_reponse = 'ordre');
INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, reponse_pays_id, explication, difficulte)
SELECT 'decouvertes', 'saisie', 'jouable', 'datation', (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'SN'), (SELECT id FROM jeu.decouverte WHERE slug = 'carbone-14-diop'), 'carte', 'Dans quel pays Cheikh Anta Diop a-t-il fondé son laboratoire de datation ?', '{}'::text[], (SELECT id FROM shared.pays WHERE upper(code_iso2) = 'SN'),
       'À l''IFAN, à Dakar, au Sénégal.', 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = (SELECT id FROM jeu.decouverte WHERE slug = 'carbone-14-diop') AND type_reponse = 'carte');

COMMIT;
