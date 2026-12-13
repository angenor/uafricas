-- ============================================================================
--  CONTENU — 6 VISITES GUIDÉES DE DÉPART (feature 023, T030)
-- ============================================================================
--
--  GÉNÉRÉ par seeds/outils/generer_015_visites_depart.py : ne pas éditer à la
--  main, corriger le générateur puis relancer.
--
--  Médias libres (Wikimedia Commons : domaine public, CC0, CC BY, CC BY-SA),
--  licence vérifiée fichier par fichier (medias-jeu/LICENCES.md) ; chaque
--  arrêt porte son crédit. Points d'intérêt placés en regardant les images.
--
--  Ordre d'application (production comme local), après la migration 47 :
--    1. uafricas_backend/doc/bd/seeds/015_jeu_visites_depart.sh <conteneur du backend>
--    2. ./deploy.sh migrate uafricas_backend/doc/bd/seeds/015_jeu_visites_depart.sql
--       (local : docker exec -i uafricas_postgres psql -U uafricas -d africans_db \
--                  -v ON_ERROR_STOP=1 < …/015_jeu_visites_depart.sql)
--
--  Idempotent, aucun UUID en dur : sites, épreuves, visites, arrêts et points
--  sont retrouvés par leur clé naturelle. Crée les sites manquants dans les
--  fiches pays (Éthiopie, Zimbabwe, Mali, Afrique du Sud).
-- ============================================================================

BEGIN;

-- ── Sites manquants (fiche pays résolue par code ISO2) ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude)
SELECT f.id, 'Églises rupestres de Lalibela', 'Onze églises monolithes creusées dans la roche volcanique aux XIIᵉ et XIIIᵉ siècles, sous le règne du roi Lalibela. Lieu de pèlerinage de l''Église orthodoxe éthiopienne, inscrit au patrimoine mondial de l''UNESCO en 1978.', 'Lalibela', 12.0317, 39.0411
  FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id
 WHERE UPPER(p.code_iso2) = 'ET'
   AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique s
                    WHERE s.fiche_pays_id = f.id AND s.nom = 'Églises rupestres de Lalibela' AND s.deleted_at IS NULL)
 LIMIT 1;
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude)
SELECT f.id, 'Grand Zimbabwe', 'Ruines de la capitale d''un royaume shona prospère du XIᵉ au XVᵉ siècle : enceintes de pierres sèches assemblées sans mortier. Le site a donné son nom au pays ; inscrit au patrimoine mondial en 1986.', 'Masvingo', -20.2675, 30.9337
  FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id
 WHERE UPPER(p.code_iso2) = 'ZW'
   AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique s
                    WHERE s.fiche_pays_id = f.id AND s.nom = 'Grand Zimbabwe' AND s.deleted_at IS NULL)
 LIMIT 1;
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude)
SELECT f.id, 'Grande mosquée de Djenné', 'Plus grand édifice en terre crue du monde, reconstruit en 1907 sur le plan de la mosquée médiévale. Son enduit est refait chaque année lors d''une fête collective, le crépissage.', 'Djenné', 13.9053, -4.5552
  FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id
 WHERE UPPER(p.code_iso2) = 'ML'
   AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique s
                    WHERE s.fiche_pays_id = f.id AND s.nom = 'Grande mosquée de Djenné' AND s.deleted_at IS NULL)
 LIMIT 1;
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude)
SELECT f.id, 'Tombouctou', 'Ville caravanière aux portes du Sahara, foyer intellectuel du monde musulman aux XVᵉ et XVIᵉ siècles. Ses mosquées de terre — Djingareyber, Sankoré, Sidi Yahia — et ses manuscrits en font un site du patrimoine mondial.', 'Tombouctou', 16.7735, -3.0074
  FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id
 WHERE UPPER(p.code_iso2) = 'ML'
   AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique s
                    WHERE s.fiche_pays_id = f.id AND s.nom = 'Tombouctou' AND s.deleted_at IS NULL)
 LIMIT 1;
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude)
SELECT f.id, 'Montagne de la Table', 'Montagne au sommet plat qui domine Le Cap, souvent coiffée d''un nuage que les Capétois appellent « la nappe ». Son plateau fait partie du parc national de la Table, au cœur de la région florale du Cap.', 'Le Cap', -33.9628, 18.4098
  FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id
 WHERE UPPER(p.code_iso2) = 'ZA'
   AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique s
                    WHERE s.fiche_pays_id = f.id AND s.nom = 'Montagne de la Table' AND s.deleted_at IS NULL)
 LIMIT 1;
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude)
SELECT f.id, 'Île de Gorée', 'Petite île au large de Dakar, comptoir de la traite atlantique du XVᵉ au XIXᵉ siècle. Sa Maison des Esclaves et ses rues sans voitures en font un lieu de mémoire, inscrit au patrimoine mondial de l''UNESCO en 1978.', 'Dakar', 14.6672, -17.3986
  FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id
 WHERE UPPER(p.code_iso2) = 'SN'
   AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique s
                    WHERE s.fiche_pays_id = f.id AND s.nom = 'Île de Gorée' AND s.deleted_at IS NULL)
 LIMIT 1;

-- ── Épreuves des visites (saisies, jouables) ──
INSERT INTO jeu.epreuve (module_code, enonce, propositions, bonne_reponse, explication, difficulte, theme, pays_id, origine, etat)
SELECT 'afripulse', 'Sous le règne de quel roi les églises rupestres de Lalibela ont-elles été creusées ?', ARRAY['Ezana', 'Gebre Mesqel Lalibela', 'Fasilides', 'Menelik II']::text[], 2, 'Elles ont été creusées sous le roi Gebre Mesqel Lalibela, de la dynastie Zagwé, vers la fin du XIIᵉ et le début du XIIIᵉ siècle ; la ville porte son nom.', 2, 'Visites guidées',
       (SELECT id FROM shared.pays WHERE UPPER(code_iso2) = 'ET' LIMIT 1), 'saisie', 'jouable'
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve e WHERE e.enonce = 'Sous le règne de quel roi les églises rupestres de Lalibela ont-elles été creusées ?');
INSERT INTO jeu.epreuve (module_code, enonce, propositions, bonne_reponse, explication, difficulte, theme, pays_id, origine, etat)
SELECT 'afripulse', 'Comment les églises de Lalibela ont-elles été construites ?', ARRAY['Assemblées en blocs de pierre taillés', 'Creusées d''un seul tenant dans la roche', 'Bâties en briques de terre crue', 'Taillées dans des falaises puis déplacées']::text[], 2, 'Ce sont des églises monolithes : chacune a été creusée de haut en bas dans la roche volcanique, en dégageant d''abord une tranchée tout autour.', 1, 'Visites guidées',
       (SELECT id FROM shared.pays WHERE UPPER(code_iso2) = 'ET' LIMIT 1), 'saisie', 'jouable'
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve e WHERE e.enonce = 'Comment les églises de Lalibela ont-elles été construites ?');
INSERT INTO jeu.epreuve (module_code, enonce, propositions, bonne_reponse, explication, difficulte, theme, pays_id, origine, etat)
SELECT 'afripulse', 'Quelle est la particularité des murs du Grand Zimbabwe ?', ARRAY['Des pierres assemblées sans mortier', 'Des briques cuites liées à la chaux', 'De la terre crue sur une armature de bois', 'Des blocs de béton romain']::text[], 1, 'Les murs, hauts parfois de plus de 10 m, sont faits de blocs de granite taillés et empilés à sec, sans aucun mortier.', 2, 'Visites guidées',
       (SELECT id FROM shared.pays WHERE UPPER(code_iso2) = 'ZW' LIMIT 1), 'saisie', 'jouable'
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve e WHERE e.enonce = 'Quelle est la particularité des murs du Grand Zimbabwe ?');
INSERT INTO jeu.epreuve (module_code, enonce, propositions, bonne_reponse, explication, difficulte, theme, pays_id, origine, etat)
SELECT 'afripulse', 'Quel animal, sculpté dans la stéatite et retrouvé au Grand Zimbabwe, figure sur le drapeau du Zimbabwe ?', ARRAY['Un lion', 'Un oiseau', 'Un léopard', 'Une antilope']::text[], 2, 'Les « oiseaux du Zimbabwe », sculptés dans la stéatite, ont été retrouvés sur le site ; l''un d''eux est devenu l''emblème national et figure sur le drapeau.', 1, 'Visites guidées',
       (SELECT id FROM shared.pays WHERE UPPER(code_iso2) = 'ZW' LIMIT 1), 'saisie', 'jouable'
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve e WHERE e.enonce = 'Quel animal, sculpté dans la stéatite et retrouvé au Grand Zimbabwe, figure sur le drapeau du Zimbabwe ?');
INSERT INTO jeu.epreuve (module_code, enonce, propositions, bonne_reponse, explication, difficulte, theme, pays_id, origine, etat)
SELECT 'afripulse', 'Comment l''enduit de terre de la grande mosquée de Djenné est-il entretenu ?', ARRAY['Il est refait chaque année lors d''une fête collective', 'Il est remplacé tous les dix ans par une entreprise', 'Il est protégé par une couche de ciment', 'Il n''est jamais refait']::text[], 1, 'Chaque année, toute la ville participe au crépissage : on remonte sur les murs une couche de banco (terre crue) pour réparer les dégâts des pluies.', 1, 'Visites guidées',
       (SELECT id FROM shared.pays WHERE UPPER(code_iso2) = 'ML' LIMIT 1), 'saisie', 'jouable'
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve e WHERE e.enonce = 'Comment l''enduit de terre de la grande mosquée de Djenné est-il entretenu ?');
INSERT INTO jeu.epreuve (module_code, enonce, propositions, bonne_reponse, explication, difficulte, theme, pays_id, origine, etat)
SELECT 'afripulse', 'À quoi servent les pieux de bois (« toron ») qui hérissent les murs de la mosquée de Djenné ?', ARRAY['À éloigner les oiseaux', 'D''échafaudage permanent pour le crépissage', 'À accrocher des drapeaux', 'De simple décoration']::text[], 2, 'Les toron, en bois de palmier rônier, restent en place : ils servent d''échafaudage à ceux qui grimpent refaire l''enduit lors du crépissage.', 2, 'Visites guidées',
       (SELECT id FROM shared.pays WHERE UPPER(code_iso2) = 'ML' LIMIT 1), 'saisie', 'jouable'
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve e WHERE e.enonce = 'À quoi servent les pieux de bois (« toron ») qui hérissent les murs de la mosquée de Djenné ?');
INSERT INTO jeu.epreuve (module_code, enonce, propositions, bonne_reponse, explication, difficulte, theme, pays_id, origine, etat)
SELECT 'afripulse', 'À quel souverain du Mali attribue-t-on la construction de la mosquée Djingareyber de Tombouctou ?', ARRAY['Soundiata Keïta', 'Askia Mohammed', 'Mansa Moussa', 'Sonni Ali Ber']::text[], 3, 'Mansa Moussa la fit bâtir vers 1325, au retour de son pèlerinage à La Mecque, par l''architecte andalou Abu Ishaq es-Sahéli.', 2, 'Visites guidées',
       (SELECT id FROM shared.pays WHERE UPPER(code_iso2) = 'ML' LIMIT 1), 'saisie', 'jouable'
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve e WHERE e.enonce = 'À quel souverain du Mali attribue-t-on la construction de la mosquée Djingareyber de Tombouctou ?');
INSERT INTO jeu.epreuve (module_code, enonce, propositions, bonne_reponse, explication, difficulte, theme, pays_id, origine, etat)
SELECT 'afripulse', 'Tombouctou est célèbre dans le monde entier pour ses…', ARRAY['Manuscrits anciens', 'Pyramides', 'Mines d''or', 'Gratte-ciel de terre']::text[], 1, 'Des centaines de milliers de manuscrits — sciences, droit, astronomie, poésie — y ont été copiés et conservés, témoins d''un grand foyer intellectuel.', 1, 'Visites guidées',
       (SELECT id FROM shared.pays WHERE UPPER(code_iso2) = 'ML' LIMIT 1), 'saisie', 'jouable'
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve e WHERE e.enonce = 'Tombouctou est célèbre dans le monde entier pour ses…');
INSERT INTO jeu.epreuve (module_code, enonce, propositions, bonne_reponse, explication, difficulte, theme, pays_id, origine, etat)
SELECT 'afripulse', 'Comment appelle-t-on la porte de la Maison des Esclaves de Gorée qui ouvre sur l''océan ?', ARRAY['La porte du soleil', 'La porte du voyage sans retour', 'La porte des lions', 'La porte de la paix']::text[], 2, 'La « porte du voyage sans retour » est devenue le symbole de la mémoire de la traite atlantique.', 1, 'Visites guidées',
       (SELECT id FROM shared.pays WHERE UPPER(code_iso2) = 'SN' LIMIT 1), 'saisie', 'jouable'
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve e WHERE e.enonce = 'Comment appelle-t-on la porte de la Maison des Esclaves de Gorée qui ouvre sur l''océan ?');
INSERT INTO jeu.epreuve (module_code, enonce, propositions, bonne_reponse, explication, difficulte, theme, pays_id, origine, etat)
SELECT 'afripulse', 'En quelle année l''île de Gorée a-t-elle été inscrite au patrimoine mondial de l''UNESCO ?', ARRAY['1965', '1978', '1994', '2005']::text[], 2, 'Gorée fait partie des tout premiers sites inscrits, en 1978, comme lieu de mémoire de la traite atlantique.', 3, 'Visites guidées',
       (SELECT id FROM shared.pays WHERE UPPER(code_iso2) = 'SN' LIMIT 1), 'saisie', 'jouable'
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve e WHERE e.enonce = 'En quelle année l''île de Gorée a-t-elle été inscrite au patrimoine mondial de l''UNESCO ?');
INSERT INTO jeu.epreuve (module_code, enonce, propositions, bonne_reponse, explication, difficulte, theme, pays_id, origine, etat)
SELECT 'afripulse', 'Comment les habitants du Cap appellent-ils le nuage qui coiffe souvent la montagne de la Table ?', ARRAY['Le chapeau', 'La nappe', 'Le turban', 'Le voile']::text[], 2, 'Quand le vent du sud-est souffle, un nuage s''étale sur le plateau et déborde comme une nappe sur une table.', 1, 'Visites guidées',
       (SELECT id FROM shared.pays WHERE UPPER(code_iso2) = 'ZA' LIMIT 1), 'saisie', 'jouable'
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve e WHERE e.enonce = 'Comment les habitants du Cap appellent-ils le nuage qui coiffe souvent la montagne de la Table ?');
INSERT INTO jeu.epreuve (module_code, enonce, propositions, bonne_reponse, explication, difficulte, theme, pays_id, origine, etat)
SELECT 'afripulse', 'Quel navigateur a été le premier à contourner le cap de Bonne-Espérance, en 1488 ?', ARRAY['Vasco de Gama', 'Christophe Colomb', 'Bartolomeu Dias', 'Fernand de Magellan']::text[], 3, 'Le Portugais Bartolomeu Dias l''a doublé en 1488 ; Vasco de Gama a suivi cette route vers l''Inde dix ans plus tard.', 2, 'Visites guidées',
       (SELECT id FROM shared.pays WHERE UPPER(code_iso2) = 'ZA' LIMIT 1), 'saisie', 'jouable'
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve e WHERE e.enonce = 'Quel navigateur a été le premier à contourner le cap de Bonne-Espérance, en 1488 ?');

-- ── Visite : Lalibela, les églises taillées dans le roc ──
INSERT INTO jeu.visite (site_touristique_id, slug, titre, accroche, introduction, duree_minutes, difficulte, vignette_url, etat, publie_at)
SELECT s.id, 'lalibela-eglises-taillees-dans-le-roc', 'Lalibela, les églises taillées dans le roc', 'Descendez dans les tranchées d''une Jérusalem africaine creusée dans la pierre.', 'Bienvenue à Lalibela, dans les hauts plateaux d''Éthiopie ! Ici, il y a huit siècles, on n''a pas construit des églises : on les a creusées dans la roche, de haut en bas. Suis-moi, et garde l''œil ouvert.', 8, 2,
       '/uploads/jeu/visites/60571c85-8823-5655-9de9-0d073d071daf.jpg', 'publiee', NOW()
  FROM country_profile.site_touristique s
  JOIN country_profile.fiche_pays f ON f.id = s.fiche_pays_id JOIN shared.pays p ON p.id = f.pays_id
 WHERE s.nom = 'Églises rupestres de Lalibela' AND UPPER(p.code_iso2) = 'ET' AND s.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.visite x WHERE x.slug = 'lalibela-eglises-taillees-dans-le-roc' AND x.deleted_at IS NULL)
 LIMIT 1;
INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur, texte_alternatif,
                              vue_u, vue_v, credit_auteur, licence, licence_libelle, credit_source_url, epreuve_id)
SELECT v.id, 1, 'Bete Giyorgis, vue d''en haut', 'Voici l''église Saint-Georges, la plus célèbre. Elle a été dégagée d''un seul bloc : regarde son toit, puis la tranchée qui l''entoure.', 'photo', '/uploads/jeu/visites/60571c85-8823-5655-9de9-0d073d071daf.jpg', 1600, 1129, 'Une église taillée dans la roche, en forme de croix, vue d''en haut au fond d''une profonde tranchée, entourée d''arbres.',
       NULL, NULL, 'Bernard Gagnon', 'cc_by_sa', 'CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Bete_Giyorgis_01.jpg',
       (SELECT e.id FROM jeu.epreuve e WHERE e.enonce = 'Comment les églises de Lalibela ont-elles été construites ?' LIMIT 1)
  FROM jeu.visite v WHERE v.slug = 'lalibela-eglises-taillees-dans-le-roc' AND v.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.ordre = 1 AND a.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 1, 'La croix du toit', 'Trouvez la croix gravée sur le toit.', 'Elle est au centre de la photo, en relief.', 'Le toit porte trois croix grecques emboîtées : vue du ciel, l''église entière dessine une croix.', 0.488, 0.549, 6.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'lalibela-eglises-taillees-dans-le-roc' AND a.ordre = 1 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 1 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 2, 'Une fenêtre sculptée', 'Repérez une petite fenêtre en arc sur la façade.', 'Regardez la façade de face, en bas à droite de l''église.', 'Les fenêtres, taillées elles aussi dans la masse, laissent entrer la lumière dans la nef.', 0.6375, 0.779, 3.5, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'lalibela-eglises-taillees-dans-le-roc' AND a.ordre = 1 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 2 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 3, 'La tranchée', 'Trouvez la profonde tranchée qui isole l''église.', 'À droite, le long de la paroi rocheuse.', 'Les bâtisseurs ont d''abord creusé cette tranchée de 12 m de profondeur, puis sculpté l''église au milieu.', 0.8125, 0.664, 6.0, FALSE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'lalibela-eglises-taillees-dans-le-roc' AND a.ordre = 1 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 3 AND p.deleted_at IS NULL);
INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur, texte_alternatif,
                              vue_u, vue_v, credit_auteur, licence, licence_libelle, credit_source_url, epreuve_id)
SELECT v.id, 2, 'Bete Medhane Alem, la plus grande', 'Voici la plus grande église monolithe du monde, entourée de piliers. Le grand toit au-dessus est récent : il la protège de la pluie.', 'photo', '/uploads/jeu/visites/4186c683-c314-5491-b262-9a279593bd00.jpg', 1600, 986, 'Une grande église rouge taillée dans la roche, entourée de piliers carrés, abritée sous un vaste toit de protection soutenu par des poteaux métalliques.',
       NULL, NULL, 'Sailko', 'cc_by', 'CC BY 3.0', 'https://commons.wikimedia.org/wiki/File:Lalibela,_chiesa_di_bete_medhane_alem,_esterno_04,0.jpg',
       (SELECT e.id FROM jeu.epreuve e WHERE e.enonce = 'Sous le règne de quel roi les églises rupestres de Lalibela ont-elles été creusées ?' LIMIT 1)
  FROM jeu.visite v WHERE v.slug = 'lalibela-eglises-taillees-dans-le-roc' AND v.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.ordre = 2 AND a.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 1, 'Les piliers', 'Trouvez la rangée de piliers carrés.', 'À gauche de l''église, alignés comme une colonnade.', 'Soixante-douze piliers entourent et soutiennent l''église, tous taillés dans la même masse de roche.', 0.31, 0.55, 9.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'lalibela-eglises-taillees-dans-le-roc' AND a.ordre = 2 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 1 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 2, 'Une fenêtre en croix', 'Repérez une fenêtre découpée en forme de croix.', 'Sur la façade, au centre-droit, sous une fenêtre en arc.', 'Les fenêtres en croix ou en arc, typiques de Lalibela, mêlent symboles chrétiens et art aksoumite.', 0.586, 0.63, 4.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'lalibela-eglises-taillees-dans-le-roc' AND a.ordre = 2 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 2 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 3, 'L''abri de protection', 'Trouvez le grand toit moderne au-dessus de l''église.', 'Levez les yeux, tout en haut de la photo.', 'Ces abris, posés dans les années 2000, protègent les églises de l''érosion en attendant une solution durable.', 0.52, 0.1, 12.0, FALSE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'lalibela-eglises-taillees-dans-le-roc' AND a.ordre = 2 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 3 AND p.deleted_at IS NULL);
INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur, texte_alternatif,
                              vue_u, vue_v, credit_auteur, licence, licence_libelle, credit_source_url, epreuve_id)
SELECT v.id, 3, 'Les tranchées de Gabriel-Rufael', 'Ici, l''église est séparée du reste du monde par un fossé profond, qu''on franchit par un petit pont.', 'photo', '/uploads/jeu/visites/00b15a5d-8102-5abf-aa2b-79c2f3dc7835.jpg', 1600, 1200, 'Une façade rouge creusée dans la roche avec des arcades, au-dessus d''une profonde tranchée franchie par un petit pont, entre végétation et arbres.',
       NULL, NULL, 'Chuck Moravec', 'cc_by', 'CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:Lalibela_Bet_Gabriel-Rufael_1_(28502451205).jpg',
       NULL
  FROM jeu.visite v WHERE v.slug = 'lalibela-eglises-taillees-dans-le-roc' AND v.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.ordre = 3 AND a.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 1, 'Le petit pont', 'Trouvez le pont qui franchit la tranchée.', 'En bas, au centre-droit.', 'Les tranchées symbolisaient peut-être le Jourdain : on « traverse le fleuve » pour entrer dans l''église.', 0.657, 0.75, 6.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'lalibela-eglises-taillees-dans-le-roc' AND a.ordre = 3 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 1 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 2, 'Les arcades', 'Repérez les arcades creusées dans la façade.', 'Au centre, sur la paroi rouge.', 'Bete Gabriel-Rufael a d''abord pu être une forteresse ou un palais, avant de devenir église.', 0.49, 0.39, 7.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'lalibela-eglises-taillees-dans-le-roc' AND a.ordre = 3 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 2 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 3, 'Le genévrier', 'Un grand arbre veille sur la tranchée : trouvez-le.', 'À droite de la photo.', 'Le genévrier d''Afrique pousse sur les hauts plateaux éthiopiens, au-delà de 2 000 m.', 0.807, 0.347, 9.0, FALSE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'lalibela-eglises-taillees-dans-le-roc' AND a.ordre = 3 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 3 AND p.deleted_at IS NULL);

-- ── Visite : Grand Zimbabwe, la cité de pierre ──
INSERT INTO jeu.visite (site_touristique_id, slug, titre, accroche, introduction, duree_minutes, difficulte, vignette_url, etat, publie_at)
SELECT s.id, 'grand-zimbabwe-cite-de-pierre', 'Grand Zimbabwe, la cité de pierre', 'La capitale d''un royaume qui a donné son nom à tout un pays.', 'Nous voici au Grand Zimbabwe, au sud-est du pays. Il y a six siècles, des milliers de personnes vivaient ici, autour d''enceintes de pierres posées sans mortier. Regarde bien : tout est encore debout.', 8, 2,
       '/uploads/jeu/visites/0a911ace-ce65-5ab4-b1b9-3dc422f328ed.jpg', 'publiee', NOW()
  FROM country_profile.site_touristique s
  JOIN country_profile.fiche_pays f ON f.id = s.fiche_pays_id JOIN shared.pays p ON p.id = f.pays_id
 WHERE s.nom = 'Grand Zimbabwe' AND UPPER(p.code_iso2) = 'ZW' AND s.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.visite x WHERE x.slug = 'grand-zimbabwe-cite-de-pierre' AND x.deleted_at IS NULL)
 LIMIT 1;
INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur, texte_alternatif,
                              vue_u, vue_v, credit_auteur, licence, licence_libelle, credit_source_url, epreuve_id)
SELECT v.id, 1, 'Vue d''ensemble depuis la colline', 'Depuis la colline, on voit toute la vallée. La grande enceinte ovale domine le reste des ruines.', 'photo', '/uploads/jeu/visites/0a911ace-ce65-5ab4-b1b9-3dc422f328ed.jpg', 1600, 1063, 'Vue aérienne de ruines de pierre dans une savane : une grande enceinte ovale à gauche et de nombreux murets.',
       NULL, NULL, 'Janice Bell', 'cc_by_sa', 'CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Great-zim-aerial-looking-West.JPG',
       (SELECT e.id FROM jeu.epreuve e WHERE e.enonce = 'Quelle est la particularité des murs du Grand Zimbabwe ?' LIMIT 1)
  FROM jeu.visite v WHERE v.slug = 'grand-zimbabwe-cite-de-pierre' AND v.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.ordre = 1 AND a.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 1, 'La Grande Enceinte', 'Trouvez la grande enceinte ovale.', 'Elle est à gauche, avec des arbres à l''intérieur.', 'La Grande Enceinte, longue de 250 m de pourtour, est la plus grande construction ancienne d''Afrique subsaharienne.', 0.256, 0.602, 7.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'grand-zimbabwe-cite-de-pierre' AND a.ordre = 1 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 1 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 2, 'Une petite enceinte ronde', 'Repérez une petite enceinte circulaire en contrebas.', 'En bas, au centre-droit de la photo.', 'Les ruines de la vallée regroupaient les habitations de l''élite, chacune entourée de son mur.', 0.631, 0.828, 5.0, FALSE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'grand-zimbabwe-cite-de-pierre' AND a.ordre = 1 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 2 AND p.deleted_at IS NULL);
INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur, texte_alternatif,
                              vue_u, vue_v, credit_auteur, licence, licence_libelle, credit_source_url, epreuve_id)
SELECT v.id, 2, 'Dans la Grande Enceinte', 'Nous sommes entrés dans l''enceinte. Au centre se dresse une tour mystérieuse : pleine, sans porte ni escalier.', 'photo', '/uploads/jeu/visites/22392a91-b24e-5853-afd1-8efa3ef16f3b.jpg', 1600, 1066, 'Une grande tour conique en pierres sèches entre de hauts murs de granite, sous un arbre, au soleil couchant.',
       NULL, NULL, 'Andrew Moore from Johannesburg, South Africa', 'cc_by_sa', 'CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:Conical_Tower_-_Great_Enclosure_III_(33736918448).jpg',
       (SELECT e.id FROM jeu.epreuve e WHERE e.enonce = 'Quel animal, sculpté dans la stéatite et retrouvé au Grand Zimbabwe, figure sur le drapeau du Zimbabwe ?' LIMIT 1)
  FROM jeu.visite v WHERE v.slug = 'grand-zimbabwe-cite-de-pierre' AND v.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.ordre = 2 AND a.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 1, 'La tour conique', 'Trouvez la grande tour en forme de cône.', 'Au centre, derrière le mur courbe.', 'Haute de près de 10 m, la tour est pleine : on pense qu''elle symbolisait un grenier, signe de richesse et de pouvoir.', 0.37, 0.328, 8.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'grand-zimbabwe-cite-de-pierre' AND a.ordre = 2 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 1 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 2, 'Le passage étroit', 'Repérez l''étroit passage entre deux murs.', 'En bas, au pied de la tour.', 'Ces passages étroits, bordés de murs courbes, guidaient les visiteurs vers le cœur de l''enceinte.', 0.427, 0.82, 4.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'grand-zimbabwe-cite-de-pierre' AND a.ordre = 2 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 2 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 3, 'L''arbre', 'Un arbre a poussé au-dessus des murs : trouvez-le.', 'À droite, au-dessus du mur.', 'La végétation a recouvert le site pendant des siècles, ce qui l''a en partie protégé.', 0.677, 0.234, 9.0, FALSE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'grand-zimbabwe-cite-de-pierre' AND a.ordre = 2 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 3 AND p.deleted_at IS NULL);
INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur, texte_alternatif,
                              vue_u, vue_v, credit_auteur, licence, licence_libelle, credit_source_url, epreuve_id)
SELECT v.id, 3, 'Le complexe de la Colline', 'Sur la colline, les murs se marient aux énormes rochers de granite : c''était sans doute la résidence du roi.', 'photo', '/uploads/jeu/visites/cea92c75-86ba-5970-9f3f-02092519fea2.jpg', 1600, 975, 'Des murs de pierres sèches posés au sommet d''une falaise de granite, entre de gros rochers arrondis et des arbres.',
       NULL, NULL, 'Andrew Moore', 'cc_by_sa', 'CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:The_Great_Zimbabwe_Hill_Complex.jpg',
       NULL
  FROM jeu.visite v WHERE v.slug = 'grand-zimbabwe-cite-de-pierre' AND v.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.ordre = 3 AND a.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 1, 'Les murs du sommet', 'Trouvez les murs posés au bord de la falaise.', 'Au centre, en haut de la paroi.', 'Les bâtisseurs ont posé leurs murs directement sur la roche, en suivant les formes des rochers.', 0.458, 0.359, 8.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'grand-zimbabwe-cite-de-pierre' AND a.ordre = 3 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 1 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 2, 'Les monolithes', 'Repérez les fines pierres dressées au sommet du mur.', 'Tout en haut du mur central.', 'Des pierres dressées ornaient les murs ; les oiseaux de stéatite étaient montés sur des colonnes semblables.', 0.43, 0.244, 4.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'grand-zimbabwe-cite-de-pierre' AND a.ordre = 3 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 2 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 3, 'Le grand rocher', 'Trouvez l''énorme rocher arrondi.', 'En haut à droite.', 'Ces blocs de granite arrondis par l''érosion, les « kopjes », sont typiques des paysages du Zimbabwe.', 0.828, 0.094, 7.0, FALSE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'grand-zimbabwe-cite-de-pierre' AND a.ordre = 3 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 3 AND p.deleted_at IS NULL);

-- ── Visite : Djenné, la grande mosquée de terre ──
INSERT INTO jeu.visite (site_touristique_id, slug, titre, accroche, introduction, duree_minutes, difficulte, vignette_url, etat, publie_at)
SELECT s.id, 'djenne-la-grande-mosquee', 'Djenné, la grande mosquée de terre', 'Le plus grand édifice en terre crue du monde, refait chaque année par toute une ville.', 'Bienvenue à Djenné, au cœur du delta du Niger ! Cette mosquée est faite de banco, un mélange de terre, de paille et d''eau. Chaque année, toute la ville la recouvre d''une nouvelle couche. Approche-toi.', 7, 1,
       '/uploads/jeu/visites/e4b4b2f8-4907-5708-b890-6141f50c9a5b.jpg', 'publiee', NOW()
  FROM country_profile.site_touristique s
  JOIN country_profile.fiche_pays f ON f.id = s.fiche_pays_id JOIN shared.pays p ON p.id = f.pays_id
 WHERE s.nom = 'Grande mosquée de Djenné' AND UPPER(p.code_iso2) = 'ML' AND s.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.visite x WHERE x.slug = 'djenne-la-grande-mosquee' AND x.deleted_at IS NULL)
 LIMIT 1;
INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur, texte_alternatif,
                              vue_u, vue_v, credit_auteur, licence, licence_libelle, credit_source_url, epreuve_id)
SELECT v.id, 1, 'La façade et ses tours', 'Regarde ces tours rondes et ces pieux de bois qui sortent des murs : rien n''est là par hasard.', 'photo', '/uploads/jeu/visites/e4b4b2f8-4907-5708-b890-6141f50c9a5b.jpg', 1600, 741, 'Une immense mosquée de terre ocre, avec des tours coniques et des pieux de bois dépassant des murs, sous un ciel clair.',
       NULL, NULL, 'BluesyPete', 'cc_by_sa', 'CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:MaliDjenn%C3%A9Mosqu%C3%A9e.JPG',
       (SELECT e.id FROM jeu.epreuve e WHERE e.enonce = 'À quoi servent les pieux de bois (« toron ») qui hérissent les murs de la mosquée de Djenné ?' LIMIT 1)
  FROM jeu.visite v WHERE v.slug = 'djenne-la-grande-mosquee' AND v.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.ordre = 1 AND a.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 1, 'La porte principale', 'Trouvez la porte encadrée de rouge, au pied des tours.', 'Elle est au centre de la façade, en bas.', 'Les portes de bois, souvent cloutées, sont protégées par un encadrement peint.', 0.569, 0.708, 3.5, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'djenne-la-grande-mosquee' AND a.ordre = 1 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 1 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 2, 'Les toron', 'Repérez les pieux de bois qui dépassent d''une tour.', 'Regardez la plus haute tour, à droite.', 'Les toron restent en place toute l''année : ce sont les échelons des maçons pendant le crépissage.', 0.7625, 0.337, 6.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'djenne-la-grande-mosquee' AND a.ordre = 1 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 2 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 3, 'Un œuf d''autruche', 'Au sommet d''une tour, trouvez l''œuf d''autruche.', 'Tout en haut de la plus haute tour.', 'Des œufs d''autruche coiffent les pinacles : symboles de fertilité et de pureté.', 0.7675, 0.03, 3.0, FALSE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'djenne-la-grande-mosquee' AND a.ordre = 1 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 3 AND p.deleted_at IS NULL);
INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur, texte_alternatif,
                              vue_u, vue_v, credit_auteur, licence, licence_libelle, credit_source_url, epreuve_id)
SELECT v.id, 2, 'Le marché du lundi', 'Chaque lundi, la grande place devant la mosquée se remplit : marchands, sacs de grain, minibus venus de toute la région.', 'photo', '/uploads/jeu/visites/e4da279e-7db9-50f0-a5e3-f9e6f80c0f4c.jpg', 1600, 1066, 'La grande mosquée de terre de Djenné vue de face, avec ses trois tours, devant une place de marché animée, des sacs et deux minibus jaunes.',
       NULL, NULL, 'qiv', 'cc_by_sa', 'CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:Moschee_von_Djenn%C3%A9.jpg',
       (SELECT e.id FROM jeu.epreuve e WHERE e.enonce = 'Comment l''enduit de terre de la grande mosquée de Djenné est-il entretenu ?' LIMIT 1)
  FROM jeu.visite v WHERE v.slug = 'djenne-la-grande-mosquee' AND v.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.ordre = 2 AND a.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 1, 'Un minibus jaune', 'Trouvez un minibus jaune garé sur la place.', 'À gauche, devant la mosquée.', 'Les minibus amènent marchands et acheteurs des villages du delta pour le grand marché hebdomadaire.', 0.25, 0.704, 6.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'djenne-la-grande-mosquee' AND a.ordre = 2 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 1 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 2, 'La porte rouge', 'Repérez la petite porte rouge dans le mur de la mosquée.', 'Au pied de la tour centrale.', 'Les portes de la mosquée donnent sur une salle de prière soutenue par une forêt de piliers de terre.', 0.458, 0.653, 3.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'djenne-la-grande-mosquee' AND a.ordre = 2 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 2 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 3, 'Le haut-parleur', 'Un haut-parleur est accroché à la tour centrale : trouvez-le.', 'En haut de la tour du milieu.', 'L''appel à la prière est aujourd''hui diffusé par des haut-parleurs fixés aux minarets.', 0.504, 0.428, 2.5, FALSE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'djenne-la-grande-mosquee' AND a.ordre = 2 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 3 AND p.deleted_at IS NULL);
INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur, texte_alternatif,
                              vue_u, vue_v, credit_auteur, licence, licence_libelle, credit_source_url, epreuve_id)
SELECT v.id, 3, 'Les tours de près', 'Approchons des tours. Chaque pieu, chaque trou a une utilité.', 'photo', '/uploads/jeu/visites/de0892b7-7a90-5518-8327-098fe9a52e19.jpg', 1600, 1046, 'Gros plan sur une tour de terre de la mosquée de Djenné, hérissée de pieux de bois, avec un pinacle surmonté d''un œuf d''autruche.',
       NULL, NULL, 'Angeline A. van Achterberg', 'cc_by_sa', 'CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:ASC_Leiden_-_van_Achterberg_Collection_-_05_-_92_-_Une_tour_dans_le_mur_ext%C3%A9rieur_de_la_Grande_Mosqu%C3%A9e_-_Djenn%C3%A9,_Mali_-_Novembre-d%C3%A9cembre_1993.jpg',
       NULL
  FROM jeu.visite v WHERE v.slug = 'djenne-la-grande-mosquee' AND v.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.ordre = 3 AND a.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 1, 'L''œuf d''autruche', 'Trouvez l''œuf posé au sommet du pinacle.', 'Tout en haut, au centre.', 'L''œuf d''autruche au sommet des pinacles est un symbole de fertilité et de pureté.', 0.578, 0.211, 3.5, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'djenne-la-grande-mosquee' AND a.ordre = 3 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 1 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 2, 'Le haut-parleur', 'Repérez le haut-parleur sur la tour.', 'Au milieu de la tour centrale.', 'Le haut-parleur porte l''appel du muezzin à travers toute la ville.', 0.569, 0.657, 3.5, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'djenne-la-grande-mosquee' AND a.ordre = 3 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 2 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 3, 'Les pinacles', 'Trouvez la rangée de petits pinacles arrondis du mur.', 'En bas à gauche.', 'Ces pinacles rythment le haut des murs et protègent leur sommet de la pluie.', 0.323, 0.765, 6.0, FALSE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'djenne-la-grande-mosquee' AND a.ordre = 3 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 3 AND p.deleted_at IS NULL);

-- ── Visite : Tombouctou, la cité des savants ──
INSERT INTO jeu.visite (site_touristique_id, slug, titre, accroche, introduction, duree_minutes, difficulte, vignette_url, etat, publie_at)
SELECT s.id, 'tombouctou-cite-des-savants', 'Tombouctou, la cité des savants', 'Aux portes du Sahara, la ville des mosquées de terre et des manuscrits.', 'Nous voici à Tombouctou, là où le fleuve Niger rencontre le désert. Caravanes de sel et d''or, savants venus de loin, bibliothèques familiales : la ville a été l''une des capitales du savoir. Ouvre l''œil.', 7, 2,
       '/uploads/jeu/visites/326a8aae-de1a-5fc7-bbac-a1c8af2b0f16.jpg', 'publiee', NOW()
  FROM country_profile.site_touristique s
  JOIN country_profile.fiche_pays f ON f.id = s.fiche_pays_id JOIN shared.pays p ON p.id = f.pays_id
 WHERE s.nom = 'Tombouctou' AND UPPER(p.code_iso2) = 'ML' AND s.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.visite x WHERE x.slug = 'tombouctou-cite-des-savants' AND x.deleted_at IS NULL)
 LIMIT 1;
INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur, texte_alternatif,
                              vue_u, vue_v, credit_auteur, licence, licence_libelle, credit_source_url, epreuve_id)
SELECT v.id, 1, 'La mosquée Djingareyber', 'La plus ancienne mosquée de la ville : terre, pierre calcaire et bois, depuis le XIVᵉ siècle.', 'photo', '/uploads/jeu/visites/326a8aae-de1a-5fc7-bbac-a1c8af2b0f16.jpg', 1600, 1032, 'Les murs de terre d''une grande mosquée avec un minaret conique et un minaret pyramidal, quelques passants au pied.',
       NULL, NULL, 'upyernoz', 'cc_by', 'CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:Djinguereber_Mosque,_Timbuktu.jpg',
       (SELECT e.id FROM jeu.epreuve e WHERE e.enonce = 'À quel souverain du Mali attribue-t-on la construction de la mosquée Djingareyber de Tombouctou ?' LIMIT 1)
  FROM jeu.visite v WHERE v.slug = 'tombouctou-cite-des-savants' AND v.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.ordre = 1 AND a.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 1, 'Le minaret conique', 'Trouvez le minaret arrondi au-dessus du mur.', 'Au centre de la photo, en haut du mur.', 'Ce minaret, hérissé de pieux de bois, domine la cour intérieure.', 0.59, 0.349, 5.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'tombouctou-cite-des-savants' AND a.ordre = 1 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 1 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 2, 'La porte en bois', 'Repérez la grande porte de bois sur la droite.', 'En bas à droite, encadrée par le mur.', 'Les portes de Tombouctou, en bois cloutées de métal, sont un savoir-faire réputé.', 0.753, 0.843, 4.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'tombouctou-cite-des-savants' AND a.ordre = 1 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 2 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 3, 'Le minaret pyramidal', 'Trouvez le second minaret, en forme de pyramide.', 'À l''extrémité gauche de la mosquée.', 'Sa forme pyramidale hérissée de toron est typique de l''architecture soudano-sahélienne.', 0.225, 0.581, 5.0, FALSE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'tombouctou-cite-des-savants' AND a.ordre = 1 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 3 AND p.deleted_at IS NULL);
INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur, texte_alternatif,
                              vue_u, vue_v, credit_auteur, licence, licence_libelle, credit_source_url, epreuve_id)
SELECT v.id, 2, 'La mosquée de Sankoré', 'Voici Sankoré, autour de laquelle enseignaient des savants venus de tout le monde musulman.', 'photo', '/uploads/jeu/visites/27e14ab9-3fc9-5db9-85dd-68464f388ec2.jpg', 1600, 1066, 'Une mosquée de terre au minaret pyramidal hérissé de pieux de bois, derrière une grande place de sable, avec deux arbres et un mur d''enceinte.',
       NULL, NULL, 'Ousmane Garba Kounta', 'cc_by_sa', 'CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:La_Mosqu%C3%A9e_de_Sankor%C3%A9.jpg',
       (SELECT e.id FROM jeu.epreuve e WHERE e.enonce = 'Tombouctou est célèbre dans le monde entier pour ses…' LIMIT 1)
  FROM jeu.visite v WHERE v.slug = 'tombouctou-cite-des-savants' AND v.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.ordre = 2 AND a.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 1, 'Le minaret pyramidal', 'Trouvez le grand minaret en pyramide.', 'À gauche de la photo.', 'Le minaret de Sankoré, en terre crue, garde la forme pyramidale des mosquées anciennes de la ville.', 0.245, 0.484, 7.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'tombouctou-cite-des-savants' AND a.ordre = 2 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 1 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 2, 'Le panneau', 'Repérez le panneau qui présente la mosquée.', 'À droite, au pied du mur.', 'Le panneau rappelle que la mosquée est inscrite au patrimoine mondial de l''UNESCO, avec Djingareyber et Sidi Yahia.', 0.875, 0.676, 3.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'tombouctou-cite-des-savants' AND a.ordre = 2 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 2 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 3, 'Le petit minaret', 'Trouvez le petit minaret rond sur le mur d''enceinte.', 'Au centre-droit, au-dessus du mur.', 'Autour de Sankoré s''organisait une « université » : des maîtres enseignaient à des milliers d''élèves.', 0.729, 0.5625, 4.5, FALSE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'tombouctou-cite-des-savants' AND a.ordre = 2 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 3 AND p.deleted_at IS NULL);
INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur, texte_alternatif,
                              vue_u, vue_v, credit_auteur, licence, licence_libelle, credit_source_url, epreuve_id)
SELECT v.id, 3, 'Une porte de Tombouctou', 'Les portes des maisons de Tombouctou sont de véritables œuvres d''art : observe celle-ci de près.', 'photo', '/uploads/jeu/visites/5cd41383-7178-5a6a-993c-13c5012967a5.jpg', 1600, 2240, 'Une porte de bois ornée de clous ronds et de plaques de métal ciselées, avec un heurtoir, dans un mur de terre.',
       NULL, NULL, 'Anne and David', 'domaine_public', 'Domaine public', 'https://commons.wikimedia.org/wiki/File:Mali._Timbuktu.jpg',
       NULL
  FROM jeu.visite v WHERE v.slug = 'tombouctou-cite-des-savants' AND v.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.ordre = 3 AND a.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 1, 'Le heurtoir', 'Trouvez le heurtoir en forme d''anneau.', 'En haut, au centre de la porte.', 'Le heurtoir servait à frapper ; il est souvent orné, signe du rang de la famille.', 0.505, 0.308, 6.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'tombouctou-cite-des-savants' AND a.ordre = 3 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 1 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 2, 'Une plaque ciselée', 'Repérez une plaque de métal ciselée.', 'Au milieu de la porte, à droite.', 'Les plaques de métal découpé, à motifs géométriques, sont le travail des forgerons de la ville.', 0.597, 0.493, 5.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'tombouctou-cite-des-savants' AND a.ordre = 3 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 2 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 3, 'Un clou', 'Trouvez l''un des gros clous ronds.', 'Juste sous la plaque du milieu.', 'Les clous à tête ronde renforcent la porte et la décorent.', 0.542, 0.58, 4.0, FALSE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'tombouctou-cite-des-savants' AND a.ordre = 3 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 3 AND p.deleted_at IS NULL);

-- ── Visite : Gorée, l'île de la mémoire ──
INSERT INTO jeu.visite (site_touristique_id, slug, titre, accroche, introduction, duree_minutes, difficulte, vignette_url, etat, publie_at)
SELECT s.id, 'goree-ile-de-la-memoire', 'Gorée, l''île de la mémoire', 'Une petite île face à Dakar, lieu de mémoire de la traite atlantique.', 'Bienvenue à Gorée ! Cette île de 900 mètres de long, au large de Dakar, a vu passer pendant des siècles comptoirs et navires négriers. Aujourd''hui, c''est un lieu de mémoire et de recueillement. Approchons.', 7, 1,
       '/uploads/jeu/visites/04059a7d-e4f4-5fe2-a736-a790a09679e9.jpg', 'publiee', NOW()
  FROM country_profile.site_touristique s
  JOIN country_profile.fiche_pays f ON f.id = s.fiche_pays_id JOIN shared.pays p ON p.id = f.pays_id
 WHERE s.nom = 'Île de Gorée' AND UPPER(p.code_iso2) = 'SN' AND s.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.visite x WHERE x.slug = 'goree-ile-de-la-memoire' AND x.deleted_at IS NULL)
 LIMIT 1;
INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur, texte_alternatif,
                              vue_u, vue_v, credit_auteur, licence, licence_libelle, credit_source_url, epreuve_id)
SELECT v.id, 1, 'L''île au large', 'Voici l''île vue de la mer, à vingt minutes de chaloupe de Dakar. Avant d''accoster, repère ce qui se dessine sur l''horizon.', 'photo', '/uploads/jeu/visites/04059a7d-e4f4-5fe2-a736-a790a09679e9.jpg', 1600, 1200, 'Une petite île vue depuis la mer, ses maisons colorées et un fort sombre à gauche, sous un grand ciel bleu.',
       NULL, NULL, 'Fawaz.tairou', 'cc_by_sa', 'CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:%C3%8Ele_de_Gor%C3%A9e_vue_de_la_chaloupe_15.jpg',
       (SELECT e.id FROM jeu.epreuve e WHERE e.enonce = 'En quelle année l''île de Gorée a-t-elle été inscrite au patrimoine mondial de l''UNESCO ?' LIMIT 1)
  FROM jeu.visite v WHERE v.slug = 'goree-ile-de-la-memoire' AND v.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.ordre = 1 AND a.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 1, 'Le fort d''Estrées', 'Trouvez le fort, à la pointe gauche de l''île.', 'Regardez le bloc sombre et massif, juste au-dessus de l''eau.', 'Le fort d''Estrées, bâti au XIXᵉ siècle, abrite aujourd''hui le musée historique du Sénégal.', 0.375, 0.717, 5.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'goree-ile-de-la-memoire' AND a.ordre = 1 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 1 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 2, 'Un cargo au large', 'Un navire attend au loin : trouvez-le.', 'Suivez la ligne d''horizon, vers la gauche de l''île.', 'Les cargos mouillent au large du port autonome de Dakar, l''un des plus actifs d''Afrique de l''Ouest.', 0.203, 0.72, 4.0, FALSE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'goree-ile-de-la-memoire' AND a.ordre = 1 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 2 AND p.deleted_at IS NULL);
INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur, texte_alternatif,
                              vue_u, vue_v, credit_auteur, licence, licence_libelle, credit_source_url, epreuve_id)
SELECT v.id, 2, 'La Maison des Esclaves', 'Voici la cour de la Maison des Esclaves, construite vers 1776. En haut vivaient les marchands ; en bas, les captifs.', 'photo', '/uploads/jeu/visites/3d017677-3cfe-548c-9a22-f7ea1fa39e2c.jpg', 1600, 2133, 'La cour d''une maison ocre rouge à étage, avec une galerie à piliers et deux escaliers courbes en forme de fer à cheval.',
       NULL, NULL, 'Nina Volare', 'cc_by_sa', 'CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:La_Maison_des_Esclaves.jpg',
       (SELECT e.id FROM jeu.epreuve e WHERE e.enonce = 'Comment appelle-t-on la porte de la Maison des Esclaves de Gorée qui ouvre sur l''océan ?' LIMIT 1)
  FROM jeu.visite v WHERE v.slug = 'goree-ile-de-la-memoire' AND v.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.ordre = 2 AND a.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 1, 'Les escaliers en fer à cheval', 'Trouvez les deux escaliers courbes.', 'Au premier plan, ils montent vers la galerie.', 'Ces escaliers mènent à l''étage des marchands ; sous eux s''ouvrent les cellules où l''on enfermait les captifs.', 0.25, 0.61, 9.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'goree-ile-de-la-memoire' AND a.ordre = 2 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 1 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 2, 'Une petite ouverture', 'Repérez la minuscule fenêtre dans le mur de l''escalier.', 'Au centre, sur le mur courbe.', 'Les cellules ne recevaient l''air et la lumière que par de minuscules ouvertures.', 0.609, 0.67, 3.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'goree-ile-de-la-memoire' AND a.ordre = 2 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 2 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 3, 'L''antenne', 'Trouvez l''antenne sur le toit voisin.', 'En haut à droite.', 'Gorée est aujourd''hui une île habitée, sans voitures, d''environ 1 500 habitants.', 0.931, 0.178, 4.0, FALSE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'goree-ile-de-la-memoire' AND a.ordre = 2 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 3 AND p.deleted_at IS NULL);
INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur, texte_alternatif,
                              vue_u, vue_v, credit_auteur, licence, licence_libelle, credit_source_url, epreuve_id)
SELECT v.id, 3, 'Les ruelles de Gorée', 'Pas de voitures sur l''île : des ruelles de sable, des maisons colorées et des fleurs partout.', 'photo', '/uploads/jeu/visites/60b33963-9bbf-5054-9d56-9686bd1c570d.jpg', 1600, 2400, 'Une ruelle de sable entre des maisons colorées aux volets de bois, avec des lanternes, un balcon vert et des bougainvilliers roses.',
       NULL, NULL, 'Issiaga0', 'cc_by_sa', 'CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Rues_de_Gor%C3%A9e_S%C3%A9n%C3%A9gal.jpg',
       NULL
  FROM jeu.visite v WHERE v.slug = 'goree-ile-de-la-memoire' AND v.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.ordre = 3 AND a.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 1, 'Les bougainvilliers', 'Trouvez les fleurs roses au fond de la ruelle.', 'Au centre, derrière les passants.', 'Les bougainvilliers, aux couleurs vives, fleurissent toute l''année sur l''île.', 0.574, 0.52, 6.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'goree-ile-de-la-memoire' AND a.ordre = 3 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 1 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 2, 'Une lanterne', 'Repérez une lanterne accrochée à un mur.', 'En haut à gauche.', 'Les lanternes et les façades coloniales rappellent les siècles où l''île était un comptoir.', 0.083, 0.255, 6.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'goree-ile-de-la-memoire' AND a.ordre = 3 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 2 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 3, 'Le balcon vert', 'Trouvez le balcon en bois peint en vert.', 'À gauche, au-dessus de la ruelle.', 'Les balcons de bois des maisons de signares, les riches commerçantes métisses, sont typiques de Gorée.', 0.3, 0.319, 6.0, FALSE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'goree-ile-de-la-memoire' AND a.ordre = 3 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 3 AND p.deleted_at IS NULL);

-- ── Visite : Le Cap, de la montagne de la Table au bout de l'Afrique ──
INSERT INTO jeu.visite (site_touristique_id, slug, titre, accroche, introduction, duree_minutes, difficulte, vignette_url, etat, publie_at)
SELECT s.id, 'le-cap-montagne-de-la-table', 'Le Cap, de la montagne de la Table au bout de l''Afrique', 'Trois arrêts en 360° : le sommet plat, les Douze Apôtres, puis Cape Point.', 'Nous voici tout au sud du continent, au Cap. Je t''emmène d''abord au sommet de la montagne de la Table, puis jusqu''à Cape Point, là où l''Afrique finit. Fais glisser l''image pour regarder autour de toi !', 9, 2,
       '/uploads/jeu/visites/62d57da5-5a5a-500d-95ae-a911c24e006c.jpg', 'publiee', NOW()
  FROM country_profile.site_touristique s
  JOIN country_profile.fiche_pays f ON f.id = s.fiche_pays_id JOIN shared.pays p ON p.id = f.pays_id
 WHERE s.nom = 'Montagne de la Table' AND UPPER(p.code_iso2) = 'ZA' AND s.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.visite x WHERE x.slug = 'le-cap-montagne-de-la-table' AND x.deleted_at IS NULL)
 LIMIT 1;
INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur, texte_alternatif,
                              vue_u, vue_v, credit_auteur, licence, licence_libelle, credit_source_url, epreuve_id)
SELECT v.id, 1, 'Au sommet de la Table', 'Nous sommes sur le plateau, à plus de 1 000 mètres. Tourne-toi vers la mer : la ville est à tes pieds.', 'panorama', '/uploads/jeu/visites/62d57da5-5a5a-500d-95ae-a911c24e006c.jpg', 3840, 1920, 'Panorama à 360 degrés depuis le sommet rocheux de la montagne de la Table : rochers, buissons, la ville du Cap et la mer au coucher du soleil.',
       0.66, 0.53, 'Greg Zaal (Panorama) Rico Cilliers (Backplates)', 'cc0', 'CC0', 'https://commons.wikimedia.org/wiki/File:Table_mountain_1_%E2%80%93_Panorama_(Greg_Zaal_and_Rico_Cilliers_via_Poly_Haven).jpg',
       (SELECT e.id FROM jeu.epreuve e WHERE e.enonce = 'Comment les habitants du Cap appellent-ils le nuage qui coiffe souvent la montagne de la Table ?' LIMIT 1)
  FROM jeu.visite v WHERE v.slug = 'le-cap-montagne-de-la-table' AND v.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.ordre = 1 AND a.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 1, 'Lion''s Head', 'Trouvez le pic pointu qui se dresse au-dessus de la ville.', 'Tournez-vous vers le soleil couchant, un peu à droite.', 'Lion''s Head (669 m) doit son nom à sa silhouette de lion couché, vue depuis la ville.', 0.695, 0.555, 7.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'le-cap-montagne-de-la-table' AND a.ordre = 1 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 1 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 2, 'La station du téléphérique', 'Repérez le bâtiment au bord du plateau.', 'Il est sur l''horizon, juste à gauche du soleil.', 'Le téléphérique, ouvert en 1929, monte au sommet en cinq minutes dans une cabine qui tourne sur elle-même.', 0.611, 0.505, 5.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'le-cap-montagne-de-la-table' AND a.ordre = 1 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 2 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 3, 'La baie de la Table', 'Trouvez la grande baie où s''étend la ville.', 'À droite, derrière Lion''s Head.', 'La baie de la Table abrite le port du Cap ; Robben Island, où Nelson Mandela fut emprisonné, est au large.', 0.8, 0.53, 9.0, FALSE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'le-cap-montagne-de-la-table' AND a.ordre = 1 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 3 AND p.deleted_at IS NULL);
INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur, texte_alternatif,
                              vue_u, vue_v, credit_auteur, licence, licence_libelle, credit_source_url, epreuve_id)
SELECT v.id, 2, 'Les Douze Apôtres', 'Du bord ouest du plateau, une muraille de falaises file vers le sud le long de l''océan.', 'photo', '/uploads/jeu/visites/972cd487-b6ea-521d-be7c-5b9509001bf2.jpg', 1600, 1075, 'Vue depuis le bord de la montagne de la Table : une longue chaîne de falaises grises, l''océan Atlantique et une ville côtière en contrebas.',
       NULL, NULL, 'Dietmar Rabich', 'cc_by_sa', 'CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Cape_Town_(ZA),_Table_Mountain_--_2024_--_2762%2B64%2B66%2B68%2B70%2B72.jpg',
       NULL
  FROM jeu.visite v WHERE v.slug = 'le-cap-montagne-de-la-table' AND v.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.ordre = 2 AND a.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 1, 'Les Douze Apôtres', 'Trouvez la longue muraille de falaises.', 'Elle occupe toute la gauche de la photo.', 'Les Douze Apôtres prolongent la montagne de la Table vers le sud ; ils comptent en réalité plus de douze sommets.', 0.313, 0.465, 12.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'le-cap-montagne-de-la-table' AND a.ordre = 2 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 1 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 2, 'Camps Bay', 'Repérez la ville au bord de la plage.', 'En bas à droite, au bord de l''eau.', 'Camps Bay, quartier balnéaire du Cap, s''étend au pied des Douze Apôtres.', 0.875, 0.605, 7.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'le-cap-montagne-de-la-table' AND a.ordre = 2 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 2 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 3, 'Un petit nuage', 'Un petit nuage s''accroche à un sommet : trouvez-le.', 'Tout au loin, au-dessus de la crête.', 'Ces nuages accrochés aux sommets annoncent souvent « la nappe » qui recouvre la montagne.', 0.525, 0.284, 4.0, FALSE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'le-cap-montagne-de-la-table' AND a.ordre = 2 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 3 AND p.deleted_at IS NULL);
INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur, texte_alternatif,
                              vue_u, vue_v, credit_auteur, licence, licence_libelle, credit_source_url, epreuve_id)
SELECT v.id, 3, 'Cape Point, le bout de l''Afrique', 'Nous voici au vieux phare de Cape Point. Les navigateurs portugais redoutaient ces eaux : tourne-toi vers l''océan.', 'panorama', '/uploads/jeu/visites/70924e23-c4f2-5403-ab4a-0b122db9043c.jpg', 3840, 1920, 'Panorama à 360 degrés au pied d''un phare noir et blanc, sur une pointe rocheuse au-dessus de l''océan, avec une antenne et une plage en contrebas.',
       0.32, 0.55, 'Discott', 'cc_by_sa', 'CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Wikimania_2018_scouting_trip,_Cape_Point_lighthouse-_360_degrees.jpg',
       (SELECT e.id FROM jeu.epreuve e WHERE e.enonce = 'Quel navigateur a été le premier à contourner le cap de Bonne-Espérance, en 1488 ?' LIMIT 1)
  FROM jeu.visite v WHERE v.slug = 'le-cap-montagne-de-la-table' AND v.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.ordre = 3 AND a.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 1, 'Le vieux phare', 'Trouvez le phare noir et blanc.', 'Tournez-vous vers la droite.', 'Ce phare de 1860, bâti trop haut, était souvent caché par les nuages : on en construisit un autre plus bas en 1919.', 0.796, 0.233, 9.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'le-cap-montagne-de-la-table' AND a.ordre = 3 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 1 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 2, 'L''antenne', 'Repérez la grande antenne métallique.', 'Au centre, sur la colline.', 'Les antennes de Cape Point surveillent le trafic maritime, l''un des plus denses autour de l''Afrique.', 0.51, 0.466, 6.0, TRUE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'le-cap-montagne-de-la-table' AND a.ordre = 3 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 2 AND p.deleted_at IS NULL);
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, 3, 'La plage de Dias', 'Trouvez la petite plage en contrebas.', 'À gauche, au pied des falaises.', 'La plage porte le nom de Bartolomeu Dias, premier navigateur à doubler le cap en 1488.', 0.322, 0.637, 8.0, FALSE
  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
 WHERE v.slug = 'le-cap-montagne-de-la-table' AND a.ordre = 3 AND a.deleted_at IS NULL
   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = 3 AND p.deleted_at IS NULL);

-- ── Gardes : une visite publiée sans crédit complet, ou absente, fait échouer le seed ──
DO $$
DECLARE manquantes int; sans_credit int;
BEGIN
  SELECT count(*) INTO sans_credit FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
   WHERE v.etat = 'publiee' AND v.deleted_at IS NULL AND a.deleted_at IS NULL
     AND (a.credit_auteur IS NULL OR a.licence IS NULL
          OR (a.licence <> 'cession' AND a.credit_source_url IS NULL));
  IF sans_credit > 0 THEN
    RAISE EXCEPTION '% arrêt(s) publié(s) sans crédit complet', sans_credit;
  END IF;
  SELECT 6 - count(*) INTO manquantes FROM jeu.visite WHERE slug = ANY(ARRAY['lalibela-eglises-taillees-dans-le-roc', 'grand-zimbabwe-cite-de-pierre', 'djenne-la-grande-mosquee', 'tombouctou-cite-des-savants', 'goree-ile-de-la-memoire', 'le-cap-montagne-de-la-table']) AND deleted_at IS NULL;
  IF manquantes > 0 THEN
    RAISE EXCEPTION '% visite(s) non créée(s) : site ou fiche pays introuvable', manquantes;
  END IF;
END $$;

COMMIT;
