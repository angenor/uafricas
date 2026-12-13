-- ============================================================================
--  CONTENU — fiches pays : sites, recettes et personnalités des 55 pays (Lot A)
-- ============================================================================
--
--  GÉNÉRÉ par seeds/outils/generer_016_afripulse_contenu.py depuis
--  seeds/outils/afripulse_contenu.json : ne pas éditer à la main.
--
--  110 sites, 54 recettes, 108 personnalités ; textes rédigés pour
--  UAfricas, photos libres de Wikimedia Commons (domaine public, CC0, CC BY,
--  CC BY-SA) créditées objet par objet (credit_photo, migration 49) et listées
--  dans uafricas_frontend/public/medias-afripulse/LICENCES.md.
--
--  Ordre d'application (production comme local), après la migration 49 :
--    1. uafricas_backend/doc/bd/seeds/016_afripulse_contenu.sh <conteneur du backend>
--    2. ./deploy.sh migrate uafricas_backend/doc/bd/seeds/016_afripulse_contenu.sql
--       (local : docker exec -i uafricas_postgres psql -U uafricas -d africans_db \
--                  -v ON_ERROR_STOP=1 < …/016_afripulse_contenu.sql)
--    3. Back-office : dériver les épreuves Afripulse, puis les revoir.
--
--  Idempotent, aucun UUID en dur : fiche résolue par code ISO2, objet par son
--  nom. Une photo déjà posée n'est jamais remplacée, sauf si elle est factice.
--  Auteur des recettes et personnalités : le plus ancien administrateur.
-- ============================================================================

BEGIN;

CREATE TEMP TABLE auteur ON COMMIT DROP AS
SELECT u.id FROM iam.utilisateur u
  JOIN iam.utilisateur_role ur ON ur.utilisateur_id = u.id
  JOIN iam.role r ON r.id = ur.role_id
 WHERE r.nom IN ('Super Administrateur', 'Administrateur') AND u.deleted_at IS NULL
 ORDER BY u.created_at LIMIT 1;

DO $$ BEGIN
  IF NOT EXISTS (SELECT 1 FROM auteur) THEN
    RAISE EXCEPTION 'Aucun administrateur : impossible d''attribuer recettes et personnalités';
  END IF;
END $$;

-- ── BF ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BF' LIMIT 1), 'Ruines de Loropéni', 'Une enceinte de pierre latéritique aux murs hauts de près de six mètres, élevée il y a au moins mille ans dans le sud-ouest du Burkina Faso. Liée au commerce transsaharien de l''or, elle est la mieux conservée d''une dizaine de forteresses de la région et figure depuis 2009 au patrimoine mondial de l''UNESCO.', 'Loropéni',
       10.2967, -3.5733,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/608ca000-62a3-5b08-91e4-5fa345ee08e9.jpg', 'Photo : Rik Schuiling / TropCrop-TCS · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:2016.05-441-131ap_wall_Lorop%C3%A9ni_Ruins_nr.Lorop%C3%A9ni(Poni_Prv.),BF_sun15may2016-1106h.jpg', 'https://fr.wikipedia.org/wiki/Ruines_de_Loropéni'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BF' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BF' LIMIT 1) AND x.nom = 'Ruines de Loropéni' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BF' LIMIT 1), 'Pics de Sindou', 'Une chaîne de grès sculptée par l''érosion en aiguilles, cheminées et arches, qui s''étire sur plusieurs kilomètres près de la frontière malienne, dans la région des Cascades au Burkina Faso. Les Sénoufo de la région y voient un lieu sacré où se tenaient autrefois des rites d''initiation.', 'Sindou',
       10.6573, -5.1523,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/eb6028c4-fb7b-50c5-90a9-d8cf1bc5bbb0.jpg', 'Photo : Stefan Dressler · CC BY-SA 2.5', 'https://commons.wikimedia.org/wiki/File:Pics_de_Sindou_WP32_SDr9756.JPG', 'https://fr.wikipedia.org/wiki/Pics_de_Sindou'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BF' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BF' LIMIT 1) AND x.nom = 'Pics de Sindou' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BF' LIMIT 1), 'Babenda', 'Burkina Faso (pays mossi surtout), nord du Ghana', 'Plat traditionnel des Mossi du plateau central burkinabè, longtemps préparé pendant la période de soudure, quand les greniers se vident : on y mêle feuilles sauvages ou cultivées et un peu de céréale. Jadis considéré comme une nourriture modeste, il est aujourd''hui servi fièrement dans les restaurants de Ouagadougou.',
       ARRAY['500 g de feuilles vertes (oseille de Guinée, feuilles de haricot ou de chou)', '200 g de brisures de riz ou de petit mil', '100 g de pâte ou de poudre d''arachide', '2 boules de soumbala', '100 g de poisson séché émietté', '1 oignon', '2 cuillerées d''huile ou de beurre de karité', 'sel et piment']::text[],
       ARRAY['Laver les feuilles, les couper grossièrement et les blanchir quelques minutes dans l''eau bouillante.', 'Faire revenir l''oignon émincé dans l''huile, puis ajouter le soumbala écrasé et le poisson séché.', 'Ajouter les feuilles égouttées et un peu d''eau, laisser mijoter dix minutes.', 'Verser les brisures de riz ou de mil, couvrir d''eau et cuire à feu doux en remuant de temps en temps.', 'Délayer la pâte d''arachide dans un peu de bouillon et l''incorporer quand la céréale est presque cuite.', 'Saler, pimenter et laisser épaissir jusqu''à obtenir une préparation moelleuse, puis servir chaud.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/b59072ad-604c-5e96-ae2c-8fbadd1b923c.jpg']::text[], 'Photo : Ibrahim Somgalia Guitti · CC0', 'https://commons.wikimedia.org/wiki/File:Plat_de_babenda.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BF' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BF' LIMIT 1) AND x.titre = 'Babenda' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BF' LIMIT 1), 'Joseph Ki-Zerbo', 'scientifique', 'Historien né à Toma, premier Africain agrégé d''histoire, il a publié en 1972 une Histoire de l''Afrique noire qui a fait date et dirigé le premier volume de l''Histoire générale de l''Afrique de l''UNESCO. Militant de l''indépendance et de l''éducation, il a reçu le prix Nobel alternatif en 1997.',
       1922, 2006,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Joseph_Ki-Zerbo', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BF' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BF' LIMIT 1) AND x.nom_complet = 'Joseph Ki-Zerbo' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BF' LIMIT 1), 'Alimata Salembéré', 'artiste_autre', 'Pionnière de la télévision burkinabè, où elle fut l''une des premières présentatrices, elle a participé en 1969 à la création du festival de cinéma qui deviendra le FESPACO et présidé son premier comité d''organisation. Elle a ensuite occupé de hautes fonctions dans la culture et la communication.',
       1942, NULL,
       '/uploads/opportunite-afrique/photos/f3c8f84a-23d3-5464-a48a-1a55c9b75320.jpg', 'Photo : Denise Nebie · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Alimata_Salemb%C3%A9r%C3%A9_in_FESPACO_2019.png', 'https://fr.wikipedia.org/wiki/Alimata_Salembéré', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BF' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BF' LIMIT 1) AND x.nom_complet = 'Alimata Salembéré' AND x.deleted_at IS NULL);

-- ── BJ ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BJ' LIMIT 1), 'Palais royaux d''Abomey', 'Ancienne capitale du royaume du Danhomè, Abomey conserve les palais de terre que les rois successifs ont bâtis entre le XVIIe et le XIXe siècle. Leurs bas-reliefs polychromes racontent l''histoire et les symboles de chaque souverain. L''ensemble, au centre du Bénin, est inscrit au patrimoine mondial depuis 1985.', 'Abomey',
       7.1833, 1.9833,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/428a5b6a-4eb6-5d07-8808-138ccd84578a.jpg', 'Photo : Karalyn Monteil · CC BY-SA 3.0 igo', 'https://commons.wikimedia.org/wiki/File:Royal_Palaces_of_Abomey-133470.jpg', 'https://fr.wikipedia.org/wiki/Palais_royaux_d''Abomey'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BJ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BJ' LIMIT 1) AND x.nom = 'Palais royaux d''Abomey' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BJ' LIMIT 1), 'Ganvié', 'Village lacustre bâti sur pilotis au milieu du lac Nokoué, au nord de Cotonou, au Bénin. Ses fondateurs tofinu s''y seraient réfugiés il y a plusieurs siècles pour échapper aux razzias d''esclaves, leurs poursuivants s''interdisant d''entrer dans l''eau. On s''y déplace en pirogue, du marché flottant aux maisons de bambou.', 'Sô-Ava',
       6.4677, 2.3912,
       'emblematique', 'mer_riviere', '/uploads/opportunite-afrique/photos/aae2653b-2b5e-5cd4-beca-1e407a3c97dd.jpg', 'Photo : Dr. Ondřej Havelka (cestovatel) · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:The_village_of_Ganvi%C3%A9_on_Lake_Nokou%C3%A9.jpg', 'https://fr.wikipedia.org/wiki/Ganvié'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BJ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BJ' LIMIT 1) AND x.nom = 'Ganvié' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BJ' LIMIT 1), 'Amiwô', 'Sud du Bénin (pays fon), sud du Togo', 'Pâte de maïs cuite dans un bouillon de tomate, d''oignon et de viande qui lui donne sa couleur orangée, d''où son autre nom de « pâte rouge ». Plat des grandes occasions chez les Fon du sud du Bénin, l''amiwô accompagne baptêmes, mariages et fêtes de famille, servi avec du poulet ou du poisson frit.',
       ARRAY['500 g de farine de maïs', '1 poulet découpé ou 4 poissons à frire', '4 tomates fraîches et 2 cuillerées de concentré de tomate', '2 oignons', '3 gousses d''ail et un morceau de gingembre', '10 cl d''huile', '1 cube de bouillon', 'sel et piment']::text[],
       ARRAY['Assaisonner le poulet avec ail, gingembre, sel et piment, le cuire dans un peu d''eau puis le faire dorer à l''huile en réservant le bouillon.', 'Faire revenir oignons émincés, tomates mixées et concentré dans l''huile jusqu''à ce que la sauce réduise.', 'Ajouter le bouillon de cuisson et compléter avec de l''eau pour obtenir environ un litre et demi de liquide parfumé.', 'Porter à ébullition puis verser la farine de maïs en pluie en remuant vigoureusement avec une spatule en bois.', 'Cuire à feu doux en malaxant jusqu''à obtenir une pâte lisse, ferme et orangée.', 'Servir la pâte en boules accompagnée du poulet ou du poisson et d''un peu de sauce.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/c35769a8-df69-5e6c-b87e-a0886e42812a.jpg']::text[], 'Photo : Aimeabibis · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Amiw%C3%B4_accompagn%C3%A9_de_poisson_frit.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BJ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BJ' LIMIT 1) AND x.titre = 'Amiwô' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BJ' LIMIT 1), 'Angélique Kidjo', 'artiste_musicien', 'Chanteuse née à Ouidah, installée à Paris puis à New York, elle mêle les rythmes du Bénin à la funk, au jazz et aux musiques afro-cubaines. Lauréate de plusieurs Grammy Awards, elle chante en fon, en yoruba, en français et en anglais, et s''engage pour l''éducation des filles en Afrique.',
       1960, NULL,
       '/uploads/opportunite-afrique/photos/1e1a2651-84a3-527d-a0ae-077dd09e2acb.jpg', 'Photo : Library of Congress Life · CC0', 'https://commons.wikimedia.org/wiki/File:Ang%C3%A9lique_Kidjo_2023.jpg', 'https://fr.wikipedia.org/wiki/Angélique_Kidjo', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BJ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BJ' LIMIT 1) AND x.nom_complet = 'Angélique Kidjo' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BJ' LIMIT 1), 'Béhanzin', 'militaire_historique', 'Roi du Danhomè à partir de 1889, il mena la résistance armée contre la conquête française jusqu''à sa reddition en 1894. Exilé en Martinique puis en Algérie, où il mourut, il est devenu au Bénin le symbole du refus de la colonisation ; son emblème est le requin.',
       1844, 1906,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Béhanzin', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BJ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BJ' LIMIT 1) AND x.nom_complet = 'Béhanzin' AND x.deleted_at IS NULL);

-- ── CI ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CI' LIMIT 1), 'Parc national de la Comoé', 'L''une des plus vastes aires protégées d''Afrique de l''Ouest, dans le nord-est de la Côte d''Ivoire. Traversé par le fleuve Comoé, il mêle savanes, forêts-galeries et îlots de forêt dense où vivent éléphants, hippopotames et chimpanzés. Inscrit au patrimoine mondial en 1983, il a quitté la liste en péril en 2017.', 'Bouna',
       9.1636, -3.7725,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/9fc91f2a-ef5e-50be-affc-10aa65c6d2af.jpg', 'Photo : Abdoul-Azize BOUKARY · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Fleuve_Como%C3%A9_dans_le_Parc_National_de_la_Como%C3%A9.jpg', 'https://fr.wikipedia.org/wiki/Parc_national_de_la_Comoé'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CI' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CI' LIMIT 1) AND x.nom = 'Parc national de la Comoé' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CI' LIMIT 1), 'Mosquée de Kong', 'Mosquée de terre crue hérissée de pieux de bois, caractéristique du style soudanais, à Kong, ancienne cité marchande et foyer d''enseignement islamique du nord de la Côte d''Ivoire. Elle fait partie des huit mosquées soudanaises du nord ivoirien inscrites ensemble au patrimoine mondial en 2021.', 'Kong',
       9.1492, -4.6095,
       'emblematique', 'mosquee', '/uploads/opportunite-afrique/photos/c91c5911-378d-52e6-b5f3-900b22e81fba.jpg', 'Photo : Ivoire8 · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Kong3.jpg', 'https://fr.wikipedia.org/wiki/Mosquée_de_Kong'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CI' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CI' LIMIT 1) AND x.nom = 'Mosquée de Kong' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CI' LIMIT 1), 'Kédjénou de poulet', 'Côte d''Ivoire, et dans la diaspora ivoirienne', 'Ragoût né chez les Baoulé du centre de la Côte d''Ivoire, cuit à l''étouffée dans un canari, une jarre de terre fermée par une feuille de bananier. On n''y ajoute presque pas d''eau : on secoue régulièrement le récipient pour que la viande cuise dans son propre jus avec les légumes. On le sert avec de l''attiéké ou du riz.',
       ARRAY['1 poulet fermier découpé en morceaux', '3 tomates', '2 oignons', '2 aubergines africaines (facultatif)', '1 morceau de gingembre', '3 gousses d''ail', '1 piment', '1 feuille de laurier', 'sel']::text[],
       ARRAY['Couper les tomates, les oignons et les aubergines en morceaux ; piler le gingembre, l''ail et le piment.', 'Mettre le poulet dans un canari ou une cocotte à fond épais avec tous les légumes, les aromates et le sel.', 'Fermer hermétiquement avec une feuille de bananier ou un couvercle lourd, sans ajouter d''eau.', 'Cuire à feu doux environ une heure en secouant le récipient toutes les dix minutes, sans jamais l''ouvrir.', 'Vérifier la cuisson : la viande doit être tendre et la sauce courte ; servir aussitôt avec de l''attiéké ou du riz.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/8e8b01f1-33a4-5920-8dd5-489e0a179689.jpg']::text[], 'Photo : African Hope · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Kedjenou_poulet_sauce_claire.JPG', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CI' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CI' LIMIT 1) AND x.titre = 'Kédjénou de poulet' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CI' LIMIT 1), 'Bernard Dadié', 'artiste_autre', 'Écrivain né à Assinie, poète, romancier, conteur et dramaturge, il est souvent présenté comme le père de la littérature ivoirienne. On lui doit notamment le roman Climbié et le récit Un Nègre à Paris. Militant anticolonialiste emprisonné en 1949, il fut plus tard ministre de la Culture.',
       1916, 2019,
       '/uploads/opportunite-afrique/photos/bb1ea1dd-2a4c-5828-89ec-0525ce90afc0.jpg', 'Photo : AHOSSAN Jean-Yves TANOH alias Bibi · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Bernard_Dadi%C3%A9.jpg', 'https://fr.wikipedia.org/wiki/Bernard_Dadié', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CI' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CI' LIMIT 1) AND x.nom_complet = 'Bernard Dadié' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CI' LIMIT 1), 'Marie-Josée Ta Lou', 'sportif', 'Sprinteuse née à Bouaflé, double vice-championne du monde en 2017 sur 100 et 200 mètres, elle a détenu le record d''Afrique du 100 mètres. Plusieurs fois finaliste olympique, elle est l''une des athlètes les plus titrées de l''histoire du sprint africain.',
       1988, NULL,
       '/uploads/opportunite-afrique/photos/48bcf571-b6b3-5132-9a43-7c986cd62b9d.jpg', 'Photo : Piet.Wijker · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Marie-Jos%C3%A9e_Ta_Lou,_Mount_SAC_Relays_2022.jpg', 'https://fr.wikipedia.org/wiki/Marie-Josée_Ta_Lou-Smith', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CI' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CI' LIMIT 1) AND x.nom_complet = 'Marie-Josée Ta Lou' AND x.deleted_at IS NULL);

-- ── CV ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CV' LIMIT 1), 'Pico do Fogo', 'Volcan actif qui culmine à 2 829 mètres, point le plus haut du Cap-Vert, au centre de l''île de Fogo. Son cône se dresse dans une vaste caldeira, Chã das Caldeiras, où des familles cultivent la vigne sur les cendres. Sa dernière éruption, en 2014 et 2015, a englouti deux villages du cratère.', 'Île de Fogo',
       14.95, -24.35,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/7d416159-1a64-59fd-b64a-5f49f6a9cff4.jpg', 'Photo : Cayambe · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Cape_Verde_Pico_do_Fogo_wide.jpg', 'https://fr.wikipedia.org/wiki/Pico_do_Fogo'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CV' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CV' LIMIT 1) AND x.nom = 'Pico do Fogo' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CV' LIMIT 1), 'Cidade Velha', 'Fondée vers 1462 sur l''île de Santiago, l''ancienne Ribeira Grande fut la première ville coloniale européenne sous les tropiques et une plaque tournante de la traite atlantique. Au pied de la forteresse Saint-Philippe subsistent un pilori de marbre et les ruines d''une cathédrale. Patrimoine mondial depuis 2009.', 'Ribeira Grande de Santiago',
       14.9167, -23.6042,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/5535eb7e-e1b0-5510-a33b-2b08aa20e1de.jpg', 'Photo : Cayambe · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Cidade_Velha_Pelourinho_square_b_2011.jpg', 'https://fr.wikipedia.org/wiki/Cidade_Velha'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CV' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CV' LIMIT 1) AND x.nom = 'Cidade Velha' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CV' LIMIT 1), 'Cachupa', 'Cap-Vert, et dans la diaspora cap-verdienne (Portugal, États-Unis)', 'Plat national du Cap-Vert, né de la cuisine paysanne des îles : un mijoté lent de maïs concassé et de haricots, auquel on ajoute selon les moyens légumes, poisson ou viandes. La cachupa pobre se contente du strict nécessaire, la cachupa rica s''enrichit de saucisses et de porc ; les restes se font revenir le lendemain, souvent avec un œuf.',
       ARRAY['500 g de maïs concassé (hominy) trempé la veille', '250 g de haricots secs variés trempés', '200 g de lard ou de porc', '1 chouriço (saucisse fumée)', '1 morceau de manioc', '1 patate douce', '1/4 de chou', '2 oignons et 3 gousses d''ail', '1 feuille de laurier, huile d''olive et sel']::text[],
       ARRAY['Cuire le maïs et les haricots égouttés dans une grande marmite d''eau avec le laurier pendant environ une heure.', 'Faire revenir oignons et ail dans l''huile d''olive, puis les ajouter à la marmite.', 'Ajouter le porc et le chouriço coupés en morceaux et poursuivre la cuisson trente minutes.', 'Incorporer le manioc, la patate douce et le chou en morceaux, saler et laisser mijoter jusqu''à ce que tout soit tendre.', 'Servir chaud ; le lendemain, faire revenir les restes à la poêle pour une cachupa guisada, avec un œuf au plat.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/ce08d612-0741-509b-940c-313cec6a61a0.jpg']::text[], 'Photo : Xandu · Domaine public', 'https://commons.wikimedia.org/wiki/File:Cachupa_2.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CV' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CV' LIMIT 1) AND x.titre = 'Cachupa' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CV' LIMIT 1), 'Cesária Évora', 'artiste_musicien', 'Chanteuse de Mindelo, surnommée « la diva aux pieds nus » parce qu''elle montait sur scène sans chaussures, elle a fait connaître au monde entier la morna, chant mélancolique du Cap-Vert. Révélée tardivement par l''album Miss Perfumado et la chanson Sodade, elle a reçu un Grammy Award en 2004.',
       1941, 2011,
       '/uploads/opportunite-afrique/photos/59a8b400-91d2-56a5-93aa-6eb6b9f9e736.jpg', 'Photo : As fotos da Virada! · CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:Ces%C3%A1ria_%C3%89vora_(2457851527).jpg', 'https://fr.wikipedia.org/wiki/Cesária_Évora', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CV' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CV' LIMIT 1) AND x.nom_complet = 'Cesária Évora' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CV' LIMIT 1), 'Eugénio Tavares', 'artiste_autre', 'Poète et journaliste de l''île de Brava, il a donné ses lettres de noblesse à la morna en écrivant ses chansons en créole cap-verdien, à une époque où seul le portugais passait pour une langue littéraire. Ses textes, comme Morna de despedida, sont encore chantés aujourd''hui.',
       1867, 1930,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Eugénio_Tavares', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CV' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CV' LIMIT 1) AND x.nom_complet = 'Eugénio Tavares' AND x.deleted_at IS NULL);

-- ── GH ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GH' LIMIT 1), 'Château de Cape Coast', 'Forteresse blanche dressée face à l''océan, bâtie par des marchands suédois au XVIIe siècle puis agrandie par les Britanniques. Ses cachots ont retenu des milliers de captifs avant leur départ vers les Amériques par la « porte du non-retour ». Il fait partie des forts et châteaux du Ghana inscrits au patrimoine mondial en 1979.', 'Cape Coast',
       5.1033, -1.2414,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/9d171fd2-a9b3-546a-849d-67c802743163.jpg', 'Photo : Matti Blume · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Castle,_Cape_Coast_(P1100223).jpg', 'https://fr.wikipedia.org/wiki/Château_de_Cape_Coast'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GH' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GH' LIMIT 1) AND x.nom = 'Château de Cape Coast' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GH' LIMIT 1), 'Lac Bosumtwi', 'Seul lac naturel du Ghana, large d''environ huit kilomètres, logé dans un cratère creusé par la chute d''une météorite il y a un peu plus d''un million d''années, au sud-est de Kumasi. Les Ashanti le tiennent pour sacré : la tradition y interdit les embarcations ordinaires, et les pêcheurs y glissent sur des planches.', 'Région Ashanti',
       6.5055, -1.4089,
       'emblematique', 'mer_riviere', '/uploads/opportunite-afrique/photos/49f56bf2-715f-566b-acc9-f01c186ce81d.jpg', 'Photo : Stig Nygaard from Copenhagen, Denmark · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:Lake_Bosumtwi,_Ghana.jpg', 'https://fr.wikipedia.org/wiki/Lac_Bosumtwi'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GH' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GH' LIMIT 1) AND x.nom = 'Lac Bosumtwi' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GH' LIMIT 1), 'Waakye', 'Ghana (surtout le nord et les grandes villes), Togo', 'Venu des communautés haoussa du nord du Ghana, le waakye est un riz cuit avec des haricots et des feuilles séchées de sorgho rouge, qui lui donnent sa teinte brun-rouge. Devenu un petit-déjeuner de rue dans tout le pays, il se sert sur une feuille avec du shito, du gari, des spaghettis, un œuf et parfois du poisson frit.',
       ARRAY['400 g de riz', '200 g de haricots à œil noir trempés la veille', '6 à 8 feuilles séchées de sorgho (feuilles de waakye)', '1 pincée de bicarbonate (facultatif)', 'sel', 'sauce shito pour servir', 'gari, œufs durs et spaghettis cuits pour l''accompagnement']::text[],
       ARRAY['Cuire les haricots dans une grande quantité d''eau avec les feuilles de sorgho pendant environ quarante minutes.', 'Quand l''eau est bien rouge et les haricots presque tendres, ajouter le riz lavé et saler.', 'Laisser cuire à couvert à feu doux jusqu''à absorption du liquide, en ajoutant un peu d''eau si nécessaire.', 'Retirer les feuilles et égrainer le riz.', 'Servir avec le shito, le gari, les spaghettis, un œuf et, au choix, du poisson ou de la viande.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/063f52bd-5c95-5e86-99fc-f73dad73859d.jpg']::text[], 'Photo : Hiroo Yamagata · CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:Ghanaian_Wache_(Waakye)_cuisine_food.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GH' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GH' LIMIT 1) AND x.titre = 'Waakye' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GH' LIMIT 1), 'Yaa Asantewaa', 'militaire_historique', 'Reine mère d''Ejisu, dans l''empire ashanti, elle prit la tête en 1900 du soulèvement contre les Britanniques, qui exigeaient le Tabouret d''or, symbole sacré de la nation. Capturée et exilée aux Seychelles, où elle mourut, elle reste au Ghana une figure majeure de la résistance.',
       1840, 1921,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Yaa_Asantewaa', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GH' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GH' LIMIT 1) AND x.nom_complet = 'Yaa Asantewaa' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GH' LIMIT 1), 'El Anatsui', 'artiste_autre', 'Sculpteur né à Anyako, longtemps professeur à l''université du Nigeria à Nsukka, il est célèbre pour ses immenses tentures métalliques faites de milliers de capsules de bouteilles reliées par du fil de cuivre. Il a reçu le Lion d''or de la Biennale de Venise en 2015 pour l''ensemble de sa carrière.',
       1944, NULL,
       '/uploads/opportunite-afrique/photos/0673d9c0-e042-52db-aa87-03642bcb7e38.jpg', 'Photo : U.S. Embassy Ghana · Domaine public (recadrée)', 'https://commons.wikimedia.org/wiki/File:El_Anatsui_at_US_Embassy_Ghana.jpg', 'https://fr.wikipedia.org/wiki/El_Anatsui', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GH' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GH' LIMIT 1) AND x.nom_complet = 'El Anatsui' AND x.deleted_at IS NULL);

-- ── GM ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GM' LIMIT 1), 'Île Kunta Kinteh', 'Petit îlot du fleuve Gambie où subsistent les ruines du fort James, comptoir disputé par plusieurs puissances européennes et lieu de transit de la traite atlantique. Rebaptisé en 2011 du nom du héros du roman Racines d''Alex Haley, il est inscrit au patrimoine mondial depuis 2003 avec les sites voisins de la rive.', 'Juffureh',
       13.3175, -16.3614,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/5cb4a3c2-7087-586d-8068-4823b6c73e77.jpg', 'Photo : Martijn Russchen from Nederland · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:Gambia_2010_-_St._James_island_0001.jpg', 'https://fr.wikipedia.org/wiki/Île_Kunta_Kinteh'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GM' LIMIT 1) AND x.nom = 'Île Kunta Kinteh' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GM' LIMIT 1), 'Cercles de pierres de Wassu', 'Groupes de pierres levées en latérite, disposées en cercles, qui marquent des sépultures anciennes sur la rive nord du fleuve Gambie. Ils font partie des cercles mégalithiques de Sénégambie, l''une des plus fortes concentrations de monuments de ce type au monde, inscrite au patrimoine mondial en 2006.', 'Wassu',
       13.6914, -14.8786,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/d11c0bb3-ac61-526b-b199-e7e17596173e.jpg', 'Photo : Peter van der Sluijs · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Groepen_stenen_die_een_patroon_vormen_Wassu_Gambia.jpg', 'https://fr.wikipedia.org/wiki/Cercles_mégalithiques_de_Sénégambie'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GM' LIMIT 1) AND x.nom = 'Cercles de pierres de Wassu' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GM' LIMIT 1), 'Domoda', 'Gambie, Sénégal (Casamance), Guinée-Bissau', 'Ragoût à la pâte d''arachide considéré comme le plat national de la Gambie, où l''arachide est depuis longtemps la principale culture. Préparé avec du bœuf, du poulet ou du poisson et des légumes comme la citrouille, il est servi sur un lit de riz blanc. Il appartient à la grande famille des sauces d''arachide d''Afrique de l''Ouest.',
       ARRAY['500 g de bœuf ou de poulet en morceaux', '200 g de pâte d''arachide', '2 oignons', '3 tomates et 2 cuillerées de concentré de tomate', '300 g de citrouille ou de patate douce', '1 piment', '2 cuillerées d''huile', '1 citron', 'sel et poivre', 'riz blanc pour servir']::text[],
       ARRAY['Faire dorer la viande dans l''huile avec les oignons émincés.', 'Ajouter les tomates mixées et le concentré, laisser revenir quelques minutes.', 'Délayer la pâte d''arachide dans un litre d''eau chaude et verser sur la viande.', 'Ajouter la citrouille en cubes, le piment entier, le sel et le poivre.', 'Laisser mijoter à feu doux une heure en remuant, jusqu''à ce que l''huile remonte en surface.', 'Arroser d''un filet de citron et servir sur du riz blanc.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/48bdc04d-5ca4-5cbd-a138-8daaa0719ef1.jpg']::text[], 'Photo : T.K. Naliaka · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Domoda.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GM' LIMIT 1) AND x.titre = 'Domoda' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GM' LIMIT 1), 'Foday Musa Suso', 'artiste_musicien', 'Griot mandingue et virtuose de la kora, il s''installe aux États-Unis dans les années 1970 et fonde le Mandingo Griot Society. Il a collaboré avec des musiciens comme Herbie Hancock, Philip Glass ou le Kronos Quartet, contribuant à faire connaître la kora hors d''Afrique.',
       1950, 2025,
       '/uploads/opportunite-afrique/photos/4f3a251a-cb78-5975-8fc6-a379ebb96b40.jpg', 'Photo : Milton Martínez / Secretaría de Cultura CDMX · CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:Foday_Musa_Suso.jpg', 'https://fr.wikipedia.org/wiki/Foday_Musa_Suso', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GM' LIMIT 1) AND x.nom_complet = 'Foday Musa Suso' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GM' LIMIT 1), 'Isatou Ceesay', 'entrepreneur', 'Surnommée « la reine du recyclage », elle a lancé à la fin des années 1990 dans son village de N''Jau un projet qui transforme les sacs plastiques en sacs à main et en objets tissés. Son initiative a créé des revenus pour des centaines de femmes et inspiré des projets semblables en Afrique de l''Ouest.',
       1972, NULL,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Isatou_Ceesay', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GM' LIMIT 1) AND x.nom_complet = 'Isatou Ceesay' AND x.deleted_at IS NULL);

-- ── GN ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GN' LIMIT 1), 'Chute du Voile de la Mariée', 'Cascade qui dévale une paroi rocheuse près de Kindia, en Basse-Guinée, en un rideau d''eau blanc et léger qui lui vaut son nom. Entourée de forêt, elle est l''une des excursions les plus prisées depuis Conakry, en particulier à la saison des pluies, quand son débit est le plus fort.', 'Kindia',
       9.9823, -12.7963,
       'emblematique', 'site_naturel', '/uploads/opportunite-afrique/photos/595a6765-381a-52c5-ad65-a12491610eb7.jpg', 'Photo : Fatoumata D · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Le_%22Voile%22_de_la_mari%C3%A9e_%C3%A0_Kindia.png', 'https://fr.wikipedia.org/wiki/Chute_du_Voile_de_la_Mariée_(Guinée)'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GN' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GN' LIMIT 1) AND x.nom = 'Chute du Voile de la Mariée' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GN' LIMIT 1), 'Îles de Loos', 'Petit archipel volcanique posé à quelques kilomètres au large de Conakry, en Guinée, dont les principales îles sont Kassa, Room et Tamara. On y rejoint en pirogue des plages de sable bordées de cocotiers et des criques rocheuses. L''île de Room aurait inspiré à Robert Louis Stevenson L''Île au trésor.', 'Conakry',
       9.4625, -13.795,
       'emblematique', 'plage', NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Îles_de_Loos'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GN' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GN' LIMIT 1) AND x.nom = 'Îles de Loos' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GN' LIMIT 1), 'Kansiyé', 'Guinée, notamment en Haute-Guinée et à Conakry', 'Ragoût guinéen de viande, souvent de poulet, longuement mijoté dans une sauce à la pâte d''arachide relevée de tomate et de piment. Plat de partage servi sur un grand plateau de riz, il accompagne les repas de famille et les fêtes ; chaque foyer y ajoute ses légumes et son degré de piquant.',
       ARRAY['1 poulet découpé (ou 800 g de bœuf)', '250 g de pâte d''arachide', '2 oignons', '3 tomates et 1 cuillerée de concentré', '2 gousses d''ail', '1 piment', '2 cuillerées d''huile', '1 cube de bouillon', 'sel', 'riz blanc pour servir']::text[],
       ARRAY['Assaisonner la viande avec l''ail pilé, le sel et le cube, puis la faire revenir dans l''huile.', 'Ajouter les oignons émincés, puis les tomates mixées et le concentré ; laisser réduire.', 'Délayer la pâte d''arachide dans de l''eau chaude et l''ajouter en remuant.', 'Ajouter le piment et laisser mijoter environ une heure à feu doux, en remuant pour que la sauce n''attache pas.', 'Rectifier l''assaisonnement et servir sur du riz blanc.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/cd9f065d-c98b-5118-b0c8-eeb7d3779a98.jpg']::text[], 'Photo : M keita1321 · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Kanssiy%C3%A9_tohai_22.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GN' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GN' LIMIT 1) AND x.titre = 'Kansiyé' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GN' LIMIT 1), 'Mory Kanté', 'artiste_musicien', 'Issu d''une famille de griots mandingues, chanteur et joueur de kora surnommé le « griot électrique », il a fait danser le monde entier en 1987 avec Yéké yéké, l''un des premiers grands succès internationaux de la musique africaine. Il a mêlé toute sa carrière tradition mandingue et sons modernes.',
       1950, 2020,
       '/uploads/opportunite-afrique/photos/b41f30ea-db0b-5d7b-a5be-6327796614a6.jpg', 'Photo : Aboubacarkhoraa · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Mory_Kant%C3%A9.jpg', 'https://fr.wikipedia.org/wiki/Mory_Kanté', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GN' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GN' LIMIT 1) AND x.nom_complet = 'Mory Kanté' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GN' LIMIT 1), 'Camara Laye', 'artiste_autre', 'Écrivain né à Kouroussa, en Haute-Guinée, il est l''auteur de L''Enfant noir (1953), récit de son enfance malinké devenu un classique de la littérature africaine francophone. Il a aussi écrit Le Regard du roi et Le Maître de la parole, consacré à l''épopée de Soundiata.',
       1928, 1980,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Camara_Laye', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GN' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GN' LIMIT 1) AND x.nom_complet = 'Camara Laye' AND x.deleted_at IS NULL);

-- ── GW ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GW' LIMIT 1), 'Archipel des Bijagós', 'Ensemble de près de quatre-vingt-dix îles et îlots au large de la Guinée-Bissau, dont une vingtaine seulement sont habitées. Mangroves, bancs de sable et forêts y abritent tortues marines, oiseaux migrateurs et hippopotames qui nagent en mer. Réserve de biosphère de l''UNESCO depuis 1996, l''archipel garde de fortes traditions bijago.', 'Bubaque',
       11.25, -16.0833,
       'emblematique', 'site_naturel', '/uploads/opportunite-afrique/photos/3ea5131f-0b3a-5249-ad40-1818a32d341e.jpg', 'Photo : NASA Earth Observatory/Lauren Dauphin · Domaine public', 'https://commons.wikimedia.org/wiki/File:A_Tide-Fueled_Trove_of_Biodiversity_in_Guinea-Bissau_(1257016_-_lrg).jpg', 'https://fr.wikipedia.org/wiki/Archipel_des_Bijagos'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GW' LIMIT 1) AND x.nom = 'Archipel des Bijagós' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GW' LIMIT 1), 'Forteresse de Cacheu', 'Petit fort portugais au bord du fleuve Cacheu, vestige de l''un des premiers comptoirs européens de la côte, fondé à la fin du XVIe siècle et longtemps lié à la traite. Après l''indépendance de la Guinée-Bissau, on y a regroupé les statues de figures coloniales déboulonnées dans le pays.', 'Cacheu',
       12.2667, -16.1667,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/80686b11-c1de-5476-a331-58a58a0438ee.jpg', 'Photo : Jcornelius · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Forte_de_Cacheu_4.jpg', 'https://fr.wikipedia.org/wiki/Cacheu_(ville)'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GW' LIMIT 1) AND x.nom = 'Forteresse de Cacheu' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GW' LIMIT 1), 'Caldo de mancarra', 'Guinée-Bissau', 'Dans le créole de Guinée-Bissau, « mancarra » désigne l''arachide : ce caldo est une sauce épaisse à la pâte d''arachide, cuite avec du poulet ou du poisson et servie sur du riz. Il figure parmi les plats les plus courants du pays, à côté du caldo de chabéu préparé, lui, avec la pulpe des noix de palme.',
       ARRAY['1 poulet découpé ou 800 g de poisson', '250 g de pâte d''arachide', '2 oignons', '2 tomates', '2 gousses d''ail', '1 piment', '1 citron', '2 cuillerées d''huile', 'sel', 'riz blanc pour servir']::text[],
       ARRAY['Mariner le poulet ou le poisson avec le jus de citron, l''ail pilé et le sel.', 'Faire revenir les oignons dans l''huile, ajouter les tomates et laisser fondre.', 'Ajouter la viande et la saisir de tous côtés.', 'Délayer la pâte d''arachide dans de l''eau et verser dans la marmite avec le piment.', 'Laisser mijoter à feu doux jusqu''à ce que la sauce épaississe et que la viande soit tendre ; servir avec du riz.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/494b0a70-5544-5139-9bdd-31ff1033e35a.jpg']::text[], 'Photo : Jesica Luis Mendes · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Caldo_de_Mancarra.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GW' LIMIT 1) AND x.titre = 'Caldo de mancarra' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GW' LIMIT 1), 'Amílcar Cabral', 'militaire_historique', 'Agronome né à Bafatá, il fonda le PAIGC et dirigea la lutte armée pour l''indépendance de la Guinée-Bissau et du Cap-Vert contre le Portugal. Penseur influent de la libération africaine, il fut assassiné à Conakry en janvier 1973, quelques mois avant la proclamation de l''indépendance.',
       1924, 1973,
       '/uploads/opportunite-afrique/photos/0a2a9ecd-7a49-5aae-832c-af0bec3a653b.jpg', 'Photo : Anonymous Unknown author · Domaine public', 'https://commons.wikimedia.org/wiki/File:Cabral_2.png', 'https://fr.wikipedia.org/wiki/Amílcar_Cabral', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GW' LIMIT 1) AND x.nom_complet = 'Amílcar Cabral' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GW' LIMIT 1), 'Titina Silá', 'militaire_historique', 'Combattante du PAIGC engagée très jeune dans la guerre d''indépendance, elle fut l''une des dirigeantes du mouvement dans le nord du pays. Elle fut tuée en janvier 1973 par les troupes portugaises sur le fleuve Farim, alors qu''elle se rendait aux obsèques d''Amílcar Cabral ; le 30 janvier est devenu la journée nationale de la femme.',
       1943, 1973,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Titina_Silá', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GW' LIMIT 1) AND x.nom_complet = 'Titina Silá' AND x.deleted_at IS NULL);

-- ── LR ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LR' LIMIT 1), 'Lac Piso', 'Vaste lagune côtière séparée de l''Atlantique par un étroit cordon de sable, près de Robertsport, dans le comté de Grand Cape Mount, au Liberia. Ses eaux saumâtres bordées de mangroves nourrissent les villages de pêcheurs des rives et accueillent de nombreux oiseaux d''eau ; c''est le plus grand lac du pays.', 'Robertsport',
       6.7353, -11.2511,
       'emblematique', 'mer_riviere', '/uploads/opportunite-afrique/photos/d50ec278-c8ac-5d95-8dc6-9405dacae149.jpg', 'Photo : Bethel. Anthony Chisom · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Lake_Piso.jpg', 'https://en.wikipedia.org/wiki/Lake_Piso'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LR' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LR' LIMIT 1) AND x.nom = 'Lac Piso' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LR' LIMIT 1), 'Île Providence', 'Îlot de la rivière Mesurado, au cœur de Monrovia, où débarquèrent en 1822 les premiers colons afro-américains affranchis envoyés par l''American Colonization Society. Considéré comme le lieu de naissance du Liberia moderne, il a été aménagé en site de mémoire, relié à la ville par un pont.', 'Monrovia',
       6.32, -10.802,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/26725b80-3025-5bc6-875b-5905fe655cd8.jpg', 'Photo : Jforest59 · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Providence_Island.jpg', 'https://en.wikipedia.org/wiki/Providence_Island,_Liberia'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LR' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LR' LIMIT 1) AND x.nom = 'Île Providence' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LR' LIMIT 1), 'Soupe au beurre de palme (palm butter)', 'Liberia, Sierra Leone', 'Plat emblématique de la cuisine libérienne, préparé avec la pulpe orange des noix de palme, réduite en une crème épaisse appelée « palm butter ». On y cuit viande, poisson fumé ou fruits de mer, et l''on sert le tout sur du riz, aliment de base du pays. C''est un plat de fête comme de tous les jours.',
       ARRAY['1 kg de noix de palme fraîches (ou 400 g de crème de noix de palme en conserve)', '500 g de poulet ou de viande de bœuf', '200 g de poisson fumé émietté', '1 oignon', '2 piments', '1 cube de bouillon', 'sel', 'riz blanc pour servir']::text[],
       ARRAY['Faire bouillir les noix de palme jusqu''à ce que la peau se détache, puis les piler et presser la pulpe avec de l''eau chaude pour en extraire le jus épais.', 'Cuire la viande avec l''oignon, le sel et le cube dans un peu d''eau.', 'Ajouter le jus de noix de palme filtré et laisser mijoter en remuant.', 'Incorporer le poisson fumé et les piments, puis cuire à feu doux jusqu''à ce que la sauce devienne crémeuse et que l''huile remonte.', 'Servir chaud sur du riz.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/df62e388-ca89-523a-bdc4-303ade4c01e8.jpg']::text[], 'Photo : Foundation Digital Schools Liberia · CC0', 'https://commons.wikimedia.org/wiki/File:A_prepared_dish_of_palm_butter_soup.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LR' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LR' LIMIT 1) AND x.titre = 'Soupe au beurre de palme (palm butter)' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LR' LIMIT 1), 'Leymah Gbowee', 'politique', 'Militante pour la paix, elle a uni des femmes chrétiennes et musulmanes de Monrovia dans un mouvement non violent qui a pesé sur la fin de la deuxième guerre civile libérienne en 2003. Elle a reçu le prix Nobel de la paix en 2011, avec Ellen Johnson Sirleaf et Tawakkol Karman.',
       1972, NULL,
       '/uploads/opportunite-afrique/photos/60542163-7509-5a74-8530-676f1599afee.jpg', 'Photo : Fronteiras do Pensamento · CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:Leymah_Gbowee_(cropped).jpg', 'https://fr.wikipedia.org/wiki/Leymah_Gbowee', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LR' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LR' LIMIT 1) AND x.nom_complet = 'Leymah Gbowee' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LR' LIMIT 1), 'Angie Elisabeth Brooks', 'politique', 'Juriste et diplomate, elle représenta le Liberia aux Nations unies et devint en 1969 la deuxième femme, et la première Africaine, à présider l''Assemblée générale de l''ONU. Elle fut ensuite juge à la Cour suprême de son pays.',
       1928, 2007,
       '/uploads/opportunite-afrique/photos/21b4a72b-9130-51d2-ba9b-81447379d06e.jpg', 'Photo : Françoise Foliot · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Fran%C3%A7oise_Foliot_-_Togo_-_035_-_Angie_Brooks-Randolph.jpg', 'https://fr.wikipedia.org/wiki/Angie_Elisabeth_Brooks', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LR' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LR' LIMIT 1) AND x.nom_complet = 'Angie Elisabeth Brooks' AND x.deleted_at IS NULL);

-- ── ML ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ML' LIMIT 1), 'Falaise de Bandiagara', 'Escarpement de grès long d''environ 150 kilomètres, au cœur du pays dogon, au Mali. Des villages dogon s''accrochent à son pied, tandis que la paroi conserve les anciennes habitations et greniers des Tellem, nichés dans des cavités. Le site est inscrit au patrimoine mondial, pour sa nature et sa culture, depuis 1989.', 'Bandiagara',
       14.4167, -3.3167,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/3544f1f5-b32a-5eae-a7bd-8ccb2d393672.jpg', 'Photo : Ferdinand Reus from Arnhem, the Netherlands · CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:Bandiagara_escarpment_1.jpg', 'https://fr.wikipedia.org/wiki/Falaise_de_Bandiagara'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ML' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ML' LIMIT 1) AND x.nom = 'Falaise de Bandiagara' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ML' LIMIT 1), 'Tombeau des Askia', 'Pyramide de terre crue d''environ dix-sept mètres, hérissée de pieux de bois, élevée à Gao à la fin du XVe siècle par l''empereur Askia Mohammed au retour de son pèlerinage à La Mecque. Témoin de la puissance de l''empire songhaï, l''ensemble funéraire est inscrit au patrimoine mondial depuis 2004.', 'Gao',
       16.2897, -0.0444,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/18d691d2-257f-5475-875e-e705a0286c0f.jpg', 'Photo : David Sessoms from Fribourg, Switzerland · CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:Tombeau_dAskia_in_Gao_by_David_Sessoms.jpg', 'https://fr.wikipedia.org/wiki/Tombeau_des_Askia'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ML' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ML' LIMIT 1) AND x.nom = 'Tombeau des Askia' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ML' LIMIT 1), 'Tigadèguèna (mafé)', 'Mali, Sénégal, Guinée, Gambie, et toute l''Afrique de l''Ouest', 'Son nom bambara signifie à peu près « sauce à la pâte d''arachide ». Originaire des peuples mandingues et bambara de l''actuel Mali, ce ragoût s''est diffusé dans toute l''Afrique de l''Ouest, où on le connaît surtout sous le nom de mafé. Viande, légumes et arachide y cuisent longuement avant d''être servis sur du riz.',
       ARRAY['800 g de viande de bœuf ou de mouton', '250 g de pâte d''arachide', '2 oignons', '3 tomates et 2 cuillerées de concentré', '2 carottes', '1 patate douce ou quelques morceaux de manioc', '1/4 de chou', '2 gousses d''ail et 1 piment', '3 cuillerées d''huile et sel', 'riz blanc pour servir']::text[],
       ARRAY['Faire dorer la viande en morceaux dans l''huile avec les oignons émincés et l''ail.', 'Ajouter les tomates et le concentré, puis laisser revenir quelques minutes.', 'Délayer la pâte d''arachide dans un litre d''eau chaude et verser dans la marmite.', 'Ajouter les légumes coupés en gros morceaux, le piment et le sel.', 'Laisser mijoter environ une heure, en remuant, jusqu''à ce que l''huile d''arachide remonte en surface.', 'Servir sur du riz blanc.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/b33927d1-6882-5d22-87b0-d9526fdf8deb.jpg']::text[], 'Photo : M keita1321 · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Sauce_d%27arachide_01.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ML' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ML' LIMIT 1) AND x.titre = 'Tigadèguèna (mafé)' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ML' LIMIT 1), 'Amadou Hampâté Bâ', 'artiste_autre', 'Écrivain et ethnologue peul né à Bandiagara, il a consacré sa vie à recueillir et à transmettre les traditions orales d''Afrique de l''Ouest. Auteur de L''Étrange Destin de Wangrin et d''Amkoullel, l''enfant peul, il est resté célèbre pour sa formule sur le vieillard qui meurt comme une bibliothèque qui brûle.',
       1900, 1991,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Amadou_Hampâté_Bâ', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ML' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ML' LIMIT 1) AND x.nom_complet = 'Amadou Hampâté Bâ' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ML' LIMIT 1), 'Oumou Sangaré', 'artiste_musicien', 'Chanteuse née à Bamako, surnommée « l''oiseau chanteur du Wassoulou », elle s''est fait connaître dès 1989 avec l''album Moussolou. Ses chansons défendent la liberté des femmes et dénoncent la polygamie et les mariages forcés, ce qui en a fait une voix majeure de la musique malienne.',
       1968, NULL,
       '/uploads/opportunite-afrique/photos/eddf1674-6e81-5901-9d1e-449044449822.jpg', 'Photo : Diario de Madrid · CC BY 4.0', 'https://commons.wikimedia.org/wiki/File:(Oumou_Sangar%C3%A9)_De_la_poes%C3%ADa_a_la_m%C3%BAsica_de_ra%C3%ADz,_sonidos_de_la_segunda_noche_de_San_Isidro.jpg', 'https://fr.wikipedia.org/wiki/Oumou_Sangaré', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ML' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ML' LIMIT 1) AND x.nom_complet = 'Oumou Sangaré' AND x.deleted_at IS NULL);

-- ── MR ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MR' LIMIT 1), 'Chinguetti', 'Ksar de pierre sèche fondé au Moyen Âge dans l''Adrar mauritanien, longtemps point de ralliement des caravanes et des pèlerins vers La Mecque. Sa mosquée au minaret carré et ses bibliothèques familiales de manuscrits anciens lui valent, avec trois autres ksour, une inscription au patrimoine mondial en 1996.', 'Chinguetti',
       20.4608, -12.3622,
       'emblematique', 'mosquee', '/uploads/opportunite-afrique/photos/50af8378-1695-542d-b2cd-20a1766fd818.jpg', 'Photo : Radosław Botev · CC BY 3.0 pl', 'https://commons.wikimedia.org/wiki/File:Chinguetti_desert_2007.jpg', 'https://fr.wikipedia.org/wiki/Chinguetti'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MR' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MR' LIMIT 1) AND x.nom = 'Chinguetti' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MR' LIMIT 1), 'Structure de Richat', 'Immense formation circulaire d''une quarantaine de kilomètres de diamètre dans le désert de l''Adrar, en Mauritanie, si nette vue du ciel qu''on la surnomme « l''œil de l''Afrique ». Les géologues y voient un dôme rocheux soulevé puis creusé par l''érosion, qui a mis à nu des anneaux de roches de dureté différente.', 'Ouadane',
       21.124, -11.402,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/fa65ee42-e1d5-53c5-b0db-7b3ecde7db97.jpg', 'Photo : NASA · Domaine public', 'https://commons.wikimedia.org/wiki/File:ISS-42_Richat_Structure.jpg', 'https://fr.wikipedia.org/wiki/Structure_de_Richat'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MR' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MR' LIMIT 1) AND x.nom = 'Structure de Richat' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MR' LIMIT 1), 'Méchoui de mouton', 'Mauritanie, Sahara occidental, sud du Maroc, Mali', 'Chez les nomades maures, le mouton rôti entier honore l''hôte et marque les grandes fêtes, notamment l''Aïd el-Kébir. Cuit lentement sur la braise ou dans une fosse, il se mange avec les doigts, accompagné de riz ou de couscous, et le repas se termine par les trois verres de thé à la menthe.',
       ARRAY['1 épaule ou 1 gigot de mouton (environ 2 kg)', '100 g de beurre', '4 gousses d''ail', '1 cuillerée de cumin', '1 cuillerée de paprika', '1 cuillerée de sel', 'poivre', 'riz ou couscous pour servir']::text[],
       ARRAY['Piler l''ail avec le sel, le cumin, le paprika et le poivre, puis mélanger avec le beurre ramolli.', 'Entailler la viande et la frotter partout avec ce beurre épicé ; laisser reposer au moins deux heures.', 'Cuire à la braise ou au four à feu doux, environ quatre heures, en arrosant souvent avec le jus de cuisson.', 'La viande est prête lorsqu''elle se détache à la main ; servir aussitôt avec du riz ou du couscous et un bol de cumin et de sel.']::text[],
       '{}'::text[], NULL, NULL, auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MR' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MR' LIMIT 1) AND x.titre = 'Méchoui de mouton' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MR' LIMIT 1), 'Dimi Mint Abba', 'artiste_musicien', 'Issue d''une famille de griots maures, chanteuse et joueuse d''ardine, la harpe des femmes, elle est devenue la voix la plus célèbre de la musique mauritanienne. Remarquée lors d''un concours de chant à Tunis en 1977, elle a ensuite fait connaître cette tradition sur les scènes internationales.',
       1958, 2011,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Dimi_Mint_Abba', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MR' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MR' LIMIT 1) AND x.nom_complet = 'Dimi Mint Abba' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MR' LIMIT 1), 'Abderrahmane Sissako', 'artiste_autre', 'Cinéaste né à Kiffa et formé à Moscou, il a réalisé En attendant le bonheur, Bamako puis Timbuktu, qui raconte l''occupation de Tombouctou par des djihadistes. Ce film a obtenu sept César en 2015, dont ceux du meilleur film et du meilleur réalisateur.',
       1961, NULL,
       '/uploads/opportunite-afrique/photos/97d6b76a-b894-59e2-b4f3-f6e7e22fd76e.jpg', 'Photo : Bryan Berlin · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Abderrahmane_Sissako_at_the_2025_New_York_African_Film_Festival.jpg', 'https://fr.wikipedia.org/wiki/Abderrahmane_Sissako', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MR' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MR' LIMIT 1) AND x.nom_complet = 'Abderrahmane Sissako' AND x.deleted_at IS NULL);

-- ── NE ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NE' LIMIT 1), 'Grande mosquée d''Agadez', 'Son minaret pyramidal de banco, haut d''environ vingt-sept mètres et hérissé de pieux de bois, domine la vieille ville d''Agadez, porte du Sahara. Bâtie au XVIe siècle et reconstruite au XIXe, la mosquée est le plus haut édifice en terre crue de son genre. Le centre historique est au patrimoine mondial depuis 2013.', 'Agadez',
       16.9733, 7.9911,
       'emblematique', 'mosquee', '/uploads/opportunite-afrique/photos/8d3c7818-8e6b-576f-8749-88e489be6f31.jpg', 'Photo : Vincent van Zeijst · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Niger,_Agadez_(28),_grand_mosque,_old_city.jpg', 'https://fr.wikipedia.org/wiki/Grande_mosquée_d''Agadez'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NE' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NE' LIMIT 1) AND x.nom = 'Grande mosquée d''Agadez' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NE' LIMIT 1), 'Massif de l''Aïr', 'Massif montagneux du Sahara, dans le nord du Niger, dont les sommets dépassent 2 000 mètres et dont les vallées verdoyantes, les koris, accueillent les campements touareg. Ses rochers portent de nombreuses gravures rupestres. Une partie du massif forme, avec le désert du Ténéré, une réserve naturelle inscrite au patrimoine mondial.', 'Agadez',
       18.28, 8.0,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/e97bac71-9ccf-5c28-95bd-1089de3189fe.jpg', 'Photo : MODIS Land Rapid Response Team, NASA GSFC · Domaine public', 'https://commons.wikimedia.org/wiki/File:The_A%C3%AFr_mountains_in_Niger_(MODIS_2019-12-14).jpg', 'https://fr.wikipedia.org/wiki/Massif_de_l''Aïr'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NE' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NE' LIMIT 1) AND x.nom = 'Massif de l''Aïr' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NE' LIMIT 1), 'Kilichi', 'Niger, nord du Nigeria, Tchad, nord du Cameroun', 'Viande séchée des pays haoussa, préparée en fines lanières de bœuf, de mouton ou de chameau qu''on enrobe d''une pâte d''arachide épicée avant de les sécher au soleil puis de les griller. Facile à conserver et à transporter, le kilichi est l''en-cas des voyageurs et l''une des spécialités les plus réputées du Niger.',
       ARRAY['1 kg de viande de bœuf maigre', '300 g de pâte d''arachide (labu)', '1 oignon', '2 gousses d''ail', '1 morceau de gingembre', '2 cuillerées de piment en poudre', '1 cube de bouillon', 'sel', 'un peu d''eau']::text[],
       ARRAY['Découper la viande en tranches aussi fines que possible, dans le sens des fibres.', 'Étaler les tranches sur des claies et les laisser sécher au soleil une journée.', 'Mixer l''oignon, l''ail et le gingembre, puis les mélanger avec la pâte d''arachide, le piment, le cube, le sel et un peu d''eau pour obtenir une pâte fluide.', 'Tremper chaque tranche dans la pâte et la remettre à sécher au soleil quelques heures.', 'Griller brièvement les lanières au-dessus de la braise et les laisser refroidir avant de les conserver au sec.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/7fbd4355-c5b4-50b6-8276-a0a7b7d8fe17.jpg']::text[], 'Photo : Abubakar M. Ahmad · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:%22Kilishi%22.JPG', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NE' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NE' LIMIT 1) AND x.titre = 'Kilichi' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NE' LIMIT 1), 'Bombino', 'artiste_musicien', 'Guitariste et chanteur touareg né près d''Agadez, de son vrai nom Goumour Almoctar, il a appris la guitare en exil pendant les rébellions touarègues. Héritier du blues du désert, il s''est imposé sur la scène internationale avec des albums comme Nomad, et chante en tamasheq la vie et les luttes de son peuple.',
       1980, NULL,
       '/uploads/opportunite-afrique/photos/2961b8b7-005e-5950-a6b0-202e63dc5309.jpg', 'Photo : Аркадий Зарубин · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Bombino-Niger.JPG', 'https://fr.wikipedia.org/wiki/Bombino', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NE' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NE' LIMIT 1) AND x.nom_complet = 'Bombino' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NE' LIMIT 1), 'Sarraounia Mangou', 'militaire_historique', 'Reine et prêtresse des Aznas de Lougou, dans le sud de l''actuel Niger, elle opposa en 1899 une résistance acharnée à la colonne française Voulet-Chanoine, tristement connue pour ses massacres. Son histoire, transmise par la tradition orale, a inspiré un roman d''Abdoulaye Mamani et un film de Med Hondo.',
       NULL, NULL,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Sarraounia', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NE' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NE' LIMIT 1) AND x.nom_complet = 'Sarraounia Mangou' AND x.deleted_at IS NULL);

-- ── NG ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NG' LIMIT 1), 'Zuma Rock', 'Monolithe de granite qui s''élève d''environ 300 mètres au-dessus de la plaine, au bord de la route qui mène à Abuja, au Nigeria. Sa face rappelle, selon la lumière, un visage humain. Lieu sacré pour les Gbagyi des environs, il figure sur le billet de cent nairas.', 'Madalla',
       9.1283, 7.2306,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/bb0b7675-34e3-55b7-8fa2-1a8197db77c3.jpg', 'Photo : Hui Linbo · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Zuma_Rock_in_the_dry_season.jpg', 'https://fr.wikipedia.org/wiki/Zuma_Rock'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NG' LIMIT 1) AND x.nom = 'Zuma Rock' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NG' LIMIT 1), 'Bois sacré d''Osun-Osogbo', 'Une des dernières forêts primaires du sud du Nigeria, au bord de la rivière Osun, consacrée à la divinité yoruba du même nom. Sanctuaires, sculptures et autels, en partie restaurés au XXe siècle par l''artiste Susanne Wenger, jalonnent ses sentiers. Patrimoine mondial depuis 2005, il accueille chaque année un grand festival.', 'Osogbo',
       7.7556, 4.5522,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/a06eda40-b71c-5dbf-b31f-759a95764c94.jpg', 'Photo : ExploreWithTunde · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:The_Osun_Osogbo_sacred_grove_01.jpg', 'https://fr.wikipedia.org/wiki/Osun-Oshogbo'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NG' LIMIT 1) AND x.nom = 'Bois sacré d''Osun-Osogbo' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NG' LIMIT 1), 'Riz jollof', 'Nigeria, Ghana, Sénégal, Gambie, Sierra Leone, Liberia, Cameroun', 'Son nom vient de l''ancien royaume wolof du Djolof, dans l''actuel Sénégal, d''où ce riz cuit dans une sauce de tomate et de piment se serait répandu dans toute l''Afrique de l''Ouest. Au Nigeria, il est le plat incontournable des fêtes et nourrit une rivalité amicale avec le Ghana sur la meilleure recette.',
       ARRAY['500 g de riz long étuvé', '4 tomates, 2 poivrons rouges et 2 piments', '2 oignons', '3 cuillerées de concentré de tomate', '10 cl d''huile', '50 cl de bouillon de poulet', '1 cuillerée de curry et 1 cuillerée de thym', '2 feuilles de laurier', 'sel']::text[],
       ARRAY['Mixer les tomates, les poivrons, les piments et un oignon, puis faire réduire cette purée dans une casserole.', 'Faire revenir le second oignon émincé dans l''huile, ajouter le concentré et le frire quelques minutes.', 'Ajouter la purée réduite, le curry, le thym, le laurier et le sel, et laisser mijoter quinze minutes.', 'Verser le bouillon, porter à ébullition puis ajouter le riz lavé.', 'Couvrir hermétiquement et cuire à feu très doux sans remuer jusqu''à absorption du liquide.', 'Égrainer et servir avec du poulet frit ou des bananes plantains.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/c981d109-35c9-502a-8c0c-7315c9ac2960.jpg']::text[], 'Photo : Kambai Akau · CC0', 'https://commons.wikimedia.org/wiki/File:Nigerian_Jollof_rice_@Tyap_Wiki_Zaria_Outreach.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NG' LIMIT 1) AND x.titre = 'Riz jollof' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NG' LIMIT 1), 'Chinua Achebe', 'artiste_autre', 'Romancier igbo, auteur du Monde s''effondre (Things Fall Apart, 1958), l''un des romans africains les plus lus au monde, qui décrit la société igbo au moment de l''arrivée des colons. Considéré comme le père de la littérature africaine moderne en anglais, il a reçu le Man Booker International en 2007.',
       1930, 2013,
       '/uploads/opportunite-afrique/photos/3f125b05-3d98-5651-9672-6a11fbee10cd.jpg', 'Photo : Stuart C. Shapiro · CC BY 3.0', 'https://commons.wikimedia.org/wiki/File:Chinua_Achebe_-_Buffalo_25Sep2008_crop.jpg', 'https://fr.wikipedia.org/wiki/Chinua_Achebe', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NG' LIMIT 1) AND x.nom_complet = 'Chinua Achebe' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NG' LIMIT 1), 'Funmilayo Ransome-Kuti', 'politique', 'Enseignante et militante d''Abeokuta, elle mena dans les années 1940 l''Union des femmes d''Abeokuta contre des impôts injustes et lutta pour le droit de vote des femmes et l''indépendance du Nigeria. Mère du musicien Fela Kuti, elle mourut des suites d''un raid militaire contre la maison de son fils.',
       1900, 1978,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Funmilayo_Ransome-Kuti', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NG' LIMIT 1) AND x.nom_complet = 'Funmilayo Ransome-Kuti' AND x.deleted_at IS NULL);

-- ── SL ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SL' LIMIT 1), 'Île de Bunce', 'Îlot de l''estuaire du fleuve Sierra Leone où subsistent les ruines d''un fort de traite britannique actif de la fin du XVIIe siècle jusqu''à 1807. Des dizaines de milliers de captifs y ont été embarqués, beaucoup vers les rizières de Caroline du Sud et de Géorgie, d''où les liens étroits avec la communauté gullah.', 'Freetown',
       8.5699, -13.0403,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/e2aab2f4-0885-577e-860a-cedab13a7e59.jpg', 'Photo : Joseph Corry · Domaine public', 'https://commons.wikimedia.org/wiki/File:The_slave_fort_on_Bunce_Island,_at_the_mouth_of_the_Sierra_Leone_River_in_West_Africa.jpg', 'https://fr.wikipedia.org/wiki/Île_de_Bunce'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SL' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SL' LIMIT 1) AND x.nom = 'Île de Bunce' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SL' LIMIT 1), 'Mont Bintumani', 'Sommet des monts Loma, à environ 1 945 mètres, le plus haut de la Sierra Leone et l''un des plus élevés d''Afrique de l''Ouest. Ses pentes, couvertes de forêt de montagne puis de prairies d''altitude, abritent une faune et une flore rares, aujourd''hui protégées par le parc national des monts Loma.', 'Kabala',
       9.225, -11.1167,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/d8d8c240-e792-586e-a66e-2f240946ea7f.jpg', 'Photo : Rokaso · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Mountain_Bintunami.jpg', 'https://fr.wikipedia.org/wiki/Loma_Mansa'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SL' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SL' LIMIT 1) AND x.nom = 'Mont Bintumani' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SL' LIMIT 1), 'Sauce aux feuilles de manioc', 'Sierra Leone, Liberia, Guinée', 'Plat le plus courant de Sierra Leone, où les feuilles de manioc, finement pilées, sont cuites longuement dans l''huile de palme avec de la viande et du poisson fumé. On le sert presque toujours sur du riz ; le mot krio « plasas » désigne d''ailleurs les sauces de feuilles qui accompagnent le riz.',
       ARRAY['1 kg de feuilles de manioc fraîches (ou pilées surgelées)', '500 g de bœuf ou de poulet', '200 g de poisson fumé', '20 cl d''huile de palme', '2 oignons', '2 piments', '2 cuillerées de pâte d''arachide (facultatif)', '1 cube de bouillon et sel', 'riz blanc pour servir']::text[],
       ARRAY['Piler ou mixer finement les feuilles de manioc lavées.', 'Cuire la viande avec un oignon, le sel et le cube dans un peu d''eau.', 'Ajouter les feuilles pilées et de l''eau, puis laisser cuire au moins une heure en remuant.', 'Incorporer l''huile de palme, le poisson fumé émietté, le second oignon et les piments écrasés.', 'Ajouter la pâte d''arachide si on le souhaite et poursuivre la cuisson jusqu''à ce que la sauce soit épaisse ; servir sur du riz.']::text[],
       '{}'::text[], NULL, NULL, auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SL' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SL' LIMIT 1) AND x.titre = 'Sauce aux feuilles de manioc' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SL' LIMIT 1), 'Sengbe Pieh', 'militaire_historique', 'Riziculteur mende capturé et vendu comme esclave, il mena en 1839 la révolte des captifs à bord de la goélette espagnole La Amistad. Après un procès retentissant, la Cour suprême des États-Unis reconnut leur liberté en 1841 et il put rentrer en Sierra Leone, où il est aujourd''hui un héros national.',
       1814, 1879,
       '/uploads/opportunite-afrique/photos/c9bdc4ef-a072-5246-8de9-fd8110fc315c.jpg', 'Photo : Nathaniel Jocelyn · Domaine public', 'https://commons.wikimedia.org/wiki/File:Sengbe_Pieh.jpg', 'https://fr.wikipedia.org/wiki/Joseph_Cinqué', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SL' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SL' LIMIT 1) AND x.nom_complet = 'Sengbe Pieh' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SL' LIMIT 1), 'Adelaide Casely-Hayford', 'artiste_autre', 'Née à Freetown dans une famille créole, éducatrice et écrivaine, elle ouvrit en 1923 une école professionnelle pour jeunes filles qui leur enseignait aussi la fierté de la culture africaine. Pionnière du féminisme ouest-africain, elle a également publié des nouvelles et des mémoires.',
       1868, 1960,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Adelaide_Casely-Hayford', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SL' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SL' LIMIT 1) AND x.nom_complet = 'Adelaide Casely-Hayford' AND x.deleted_at IS NULL);

-- ── SN ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SN' LIMIT 1), 'Pont Faidherbe', 'Pont métallique d''un peu plus de 500 mètres qui relie l''île de Saint-Louis au continent en enjambant le fleuve Sénégal. Inauguré en 1897, il comportait une travée tournante pour laisser passer les navires. Restauré au début des années 2010, il est l''emblème de la ville, inscrite au patrimoine mondial en 2000.', 'Saint-Louis',
       16.0258, -16.5011,
       'emblematique', 'pont', '/uploads/opportunite-afrique/photos/4c61881b-90cf-5dc3-bf54-f472b63926f0.jpg', 'Photo : Manu25 · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Saintlouis_pont_Faidherbe.jpg', 'https://fr.wikipedia.org/wiki/Pont_Faidherbe'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SN' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SN' LIMIT 1) AND x.nom = 'Pont Faidherbe' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SN' LIMIT 1), 'Delta du Saloum', 'Dédale de bras de mer, de mangroves et de plus de deux cents îles sableuses formé par la rencontre du Saloum et de l''océan, au Sénégal. Les habitants y ont accumulé pendant des siècles des amas de coquillages, dont certains portent des tumulus funéraires. Le site est inscrit au patrimoine mondial depuis 2011.', 'Foundiougne',
       13.8353, -16.4986,
       'emblematique', 'site_naturel', '/uploads/opportunite-afrique/photos/0963fd08-a1b4-590d-afab-195117fa89ae.jpg', 'Photo : Issiaga0 · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:S%C3%A9n%C3%A9gal,_dans_le_Delta_du_Sine_Saloum_01.jpg', 'https://fr.wikipedia.org/wiki/Delta_du_Saloum'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SN' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SN' LIMIT 1) AND x.nom = 'Delta du Saloum' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SN' LIMIT 1), 'Yassa au poulet', 'Sénégal (notamment la Casamance), Gambie, Mali', 'Originaire de Casamance, dans le sud du Sénégal, le yassa repose sur une longue marinade au citron et aux oignons, qui deviennent ensuite une sauce fondante et acidulée. Le poulet, d''abord grillé, termine sa cuisson dans cette sauce. Il existe aussi en version poisson et s''est imposé dans toute la Sénégambie.',
       ARRAY['1 poulet découpé', '6 gros oignons', '4 citrons', '2 cuillerées de moutarde', '3 gousses d''ail', '1 piment', '2 feuilles de laurier', '6 cuillerées d''huile', 'sel et poivre', 'riz blanc pour servir']::text[],
       ARRAY['Mélanger le jus des citrons, la moutarde, l''ail pilé, le piment, le sel et le poivre avec les oignons émincés.', 'Y faire mariner le poulet au moins quatre heures, idéalement une nuit.', 'Égoutter le poulet et le faire griller ou dorer à la poêle.', 'Faire fondre longuement les oignons de la marinade dans l''huile avec le laurier.', 'Ajouter le reste de la marinade et le poulet grillé, puis laisser mijoter trente minutes ; servir avec du riz blanc.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/b06d6c32-c7b0-5fff-969d-ef2b70346360.jpg']::text[], 'Photo : Arnaud 25 · CC0', 'https://commons.wikimedia.org/wiki/File:Poulet_yassa_01.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SN' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SN' LIMIT 1) AND x.titre = 'Yassa au poulet' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SN' LIMIT 1), 'Sadio Mané', 'sportif', 'Footballeur né à Bambali, en Casamance, attaquant vedette de Liverpool avec qui il a remporté la Ligue des champions en 2019 et le championnat d''Angleterre en 2020. Avec les Lions de la Teranga, il a gagné la Coupe d''Afrique des nations 2021, la première du pays.',
       1992, NULL,
       '/uploads/opportunite-afrique/photos/0ed621e2-ef0a-5615-a2b0-5a1d32fea7b8.jpg', 'Photo : Bryan Berlin · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Sadio_Mane_France_v_Senegal_16_June_2026-450.jpg', 'https://fr.wikipedia.org/wiki/Sadio_Mané', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SN' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SN' LIMIT 1) AND x.nom_complet = 'Sadio Mané' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SN' LIMIT 1), 'Safi Faye', 'artiste_autre', 'Cinéaste et ethnologue sérère, elle est la première femme d''Afrique subsaharienne à avoir réalisé un long métrage distribué commercialement, Kaddu Beykat (1975), qui montre la vie et les difficultés des paysans de son village. Son œuvre mêle documentaire et fiction.',
       1943, 2023,
       '/uploads/opportunite-afrique/photos/751b22ad-91e1-5a5c-a83a-68dcf293fbc5.jpg', 'Photo : Olivier Barlet · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Safi_Faye.jpg', 'https://fr.wikipedia.org/wiki/Safi_Faye', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SN' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SN' LIMIT 1) AND x.nom_complet = 'Safi Faye' AND x.deleted_at IS NULL);

-- ── TG ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TG' LIMIT 1), 'Koutammakou, pays des Batammariba', 'Paysage culturel du nord-est du Togo où les Batammariba bâtissent encore leurs takienta, maisons-tours de terre à étage coiffées de greniers, qui servent à la fois d''habitation et de lieu de culte. Les rites, la cosmogonie et l''organisation du territoire y restent vivants. Patrimoine mondial depuis 2004.', 'Nadoba',
       10.0, 1.1667,
       'emblematique', 'immeuble_edifice', '/uploads/opportunite-afrique/photos/1990ca4c-d66f-5e79-909d-25952cd44f50.jpg', 'Photo : Erik Kristensen · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:Togo_Taberma_house_02.jpg', 'https://fr.wikipedia.org/wiki/Koutammakou'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TG' LIMIT 1) AND x.nom = 'Koutammakou, pays des Batammariba' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TG' LIMIT 1), 'Mont Agou', 'Point culminant du Togo, à un peu moins de 1 000 mètres, dans la région des Plateaux près de Kpalimé. Ses pentes boisées et cultivées de caféiers et de cacaoyers accueillent de nombreux villages ; une route sinueuse mène au sommet, d''où la vue porte par temps clair jusqu''au Ghana voisin.', 'Kpalimé',
       6.8705, 0.7546,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/e342c885-7bf0-5581-82ca-1539170f6d32.jpg', 'Photo : Christophe GUILLOUX · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Mont_agou.png', 'https://fr.wikipedia.org/wiki/Mont_Agou'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TG' LIMIT 1) AND x.nom = 'Mont Agou' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TG' LIMIT 1), 'Ayimolou', 'Togo, sud du Bénin, est du Ghana', 'Mélange de riz et de haricots cuits ensemble, l''ayimolou est l''un des plats les plus populaires de la cuisine togolaise, des rues de Lomé aux villes de l''intérieur. Vendu tôt le matin et à midi par les vendeuses de rue, il se mange avec du gari, une sauce tomate pimentée, des œufs durs ou du poisson frit.',
       ARRAY['300 g de riz', '200 g de haricots blancs ou à œil noir trempés la veille', 'sel', '4 tomates et 1 oignon pour la sauce', '2 piments', '5 cl d''huile', 'gari et œufs durs pour servir']::text[],
       ARRAY['Cuire les haricots dans de l''eau salée jusqu''à ce qu''ils soient presque tendres.', 'Ajouter le riz lavé et assez d''eau pour le couvrir, puis cuire à couvert à feu doux jusqu''à absorption.', 'Pendant ce temps, faire revenir l''oignon dans l''huile, ajouter les tomates et les piments mixés et laisser réduire.', 'Servir le riz aux haricots avec la sauce pimentée, une cuillerée de gari et un œuf dur.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/9c74f736-0dee-5ad2-9d01-b4b9360eea7c.jpg']::text[], 'Photo : Adewi97 · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Du_ayimolou_(_riz_plus_haricot)_01.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TG' LIMIT 1) AND x.titre = 'Ayimolou' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TG' LIMIT 1), 'Emmanuel Adebayor', 'sportif', 'Attaquant né à Lomé, passé notamment par Monaco, Arsenal, Manchester City, le Real Madrid et Tottenham, il a été élu Ballon d''or africain en 2008. Meilleur buteur de l''histoire de la sélection togolaise, il a disputé avec elle la Coupe du monde 2006, la seule du pays.',
       1984, NULL,
       '/uploads/opportunite-afrique/photos/38c97dcf-6e80-5d9b-92b2-afba0dfda64c.jpg', 'Photo : Jan S0L0 · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Adebayor.jpg', 'https://fr.wikipedia.org/wiki/Emmanuel_Adebayor', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TG' LIMIT 1) AND x.nom_complet = 'Emmanuel Adebayor' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TG' LIMIT 1), 'Bella Bellow', 'artiste_musicien', 'Chanteuse née à Tsévié, elle a mêlé les chants traditionnels éwé aux rythmes modernes et s''est fait connaître hors du Togo, notamment au Festival mondial des arts nègres de Dakar en 1966. Sa chanson Rockia reste célèbre. Elle mourut à 28 ans dans un accident de la route.',
       1945, 1973,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Bella_Bellow', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TG' LIMIT 1) AND x.nom_complet = 'Bella Bellow' AND x.deleted_at IS NULL);

-- ── AO ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'AO' LIMIT 1), 'Chutes de Kalandula', 'Sur la rivière Lucala, dans la province angolaise de Malanje, l''eau se jette d''une falaise en arc de cercle large de plusieurs centaines de mètres. Ces chutes, parmi les plus puissantes d''Afrique par leur débit, portaient le nom de Duque de Bragança à l''époque coloniale et attirent aujourd''hui des visiteurs de tout le pays.', 'Kalandula (province de Malanje)',
       -9.0758, 16.0033,
       'emblematique', 'mer_riviere', '/uploads/opportunite-afrique/photos/fa655037-205b-50ee-a190-a61c276baa39.jpg', 'Photo : Paulo César Santos · CC0', 'https://commons.wikimedia.org/wiki/File:Kalandula_waterfalls_of_the_Lucala-River_in_Malange,_Angola.JPG', 'https://fr.wikipedia.org/wiki/Chutes_de_Kalandula'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'AO' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'AO' LIMIT 1) AND x.nom = 'Chutes de Kalandula' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'AO' LIMIT 1), 'Miradouro da Lua', 'À une quarantaine de kilomètres au sud de Luanda, sur la route des plages de Cabo Ledo, ce belvédère domine des falaises de terre ocre et blanche sculptées par la pluie et le vent. Les crêtes et ravines qui en résultent évoquent un paysage lunaire, d''où son nom, « belvédère de la Lune », très prisé au coucher du soleil.', 'Belas (province de Luanda)',
       -9.2211, 13.0897,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/99e30e1f-9087-5990-8f36-08a7bb58b04f.jpg', 'Photo : Paulo César Santos · CC0', 'https://commons.wikimedia.org/wiki/File:Miradouro_da_Lua_(Angola).jpg', 'https://pt.wikipedia.org/wiki/Miradouro_da_Lua'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'AO' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'AO' LIMIT 1) AND x.nom = 'Miradouro da Lua' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'AO' LIMIT 1), 'Muamba de galinha', 'Angola (Luanda et l''ensemble du pays), communautés angolaises du Portugal', 'Considérée comme le plat national de l''Angola, la muamba de galinha mijote du poulet dans une sauce épaisse à base de pulpe de noix de palme. On la sert traditionnellement avec le funge, une pâte de manioc ou de maïs, lors des repas de famille et des fêtes.',
       ARRAY['1 poulet (environ 1,5 kg) coupé en morceaux', '400 g de pâte de noix de palme (ou 15 cl d''huile de palme rouge)', '300 g de gombos', '300 g de courge (abóbora) en dés', '2 oignons émincés', '4 gousses d''ail écrasées', '2 tomates', '1 à 2 piments', 'le jus d''un citron', 'sel']::text[],
       ARRAY['Frotter le poulet avec l''ail, le jus de citron et le sel, puis laisser mariner 1 heure.', 'Faire revenir les morceaux de poulet dans un peu de pâte de palme jusqu''à ce qu''ils dorent.', 'Ajouter les oignons, les tomates concassées et le piment, et laisser fondre 5 minutes.', 'Délayer le reste de la pâte de palme dans 50 cl d''eau chaude, verser sur le poulet et laisser mijoter 30 minutes.', 'Ajouter la courge, cuire 10 minutes, puis les gombos coupés en tronçons et cuire encore 10 minutes.', 'Rectifier l''assaisonnement et servir bien chaud avec du funge.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/f6814b38-4fd6-5404-b0b0-f04e10553ae2.jpg']::text[], 'Photo : Rui Gabriel Correia · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Moamba_traditional_dish_in_Luanda.JPG', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'AO' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'AO' LIMIT 1) AND x.titre = 'Muamba de galinha' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'AO' LIMIT 1), 'Njinga Mbandi', 'militaire_historique', 'Reine du Ndongo puis du Matamba au XVIIe siècle, Njinga négocia en 1622 avec les Portugais de Luanda avant de leur opposer, pendant près de quarante ans, une résistance armée et diplomatique. Elle reste en Angola un symbole de la lutte contre la colonisation.',
       1583, 1663,
       '/uploads/opportunite-afrique/photos/d0c95ade-dc63-569e-99ef-e5a289b43eab.jpg', 'Photo : Laure Junot, Duchess of Abrantès · Domaine public', 'https://commons.wikimedia.org/wiki/File:Memoirs_of_Celebrated_Women_of_All_Countries_(1834)_-_Ann_Zingha.png', 'https://fr.wikipedia.org/wiki/Njinga_du_Ndongo_et_du_Matamba', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'AO' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'AO' LIMIT 1) AND x.nom_complet = 'Njinga Mbandi' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'AO' LIMIT 1), 'Bonga', 'artiste_musicien', 'De son vrai nom José Adelino Barceló de Carvalho, Bonga fut d''abord un athlète de haut niveau avant de devenir la grande voix du semba angolais. Exilé, il enregistra en 1972 l''album « Angola 72 », manifeste contre le régime colonial, et mène depuis une carrière internationale.',
       1942, NULL,
       '/uploads/opportunite-afrique/photos/247a3546-08b8-5bd1-94f3-e20ef924e8cc.jpg', 'Photo : Thesupermat · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Festival_du_bout_du_Monde_2011_-_Bonga_en_concert_le_6_ao%C3%BBt-_006.jpg', 'https://fr.wikipedia.org/wiki/Bonga_(musicien)', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'AO' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'AO' LIMIT 1) AND x.nom_complet = 'Bonga' AND x.deleted_at IS NULL);

-- ── BI ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BI' LIMIT 1), 'Chutes de Karera', 'Dans le sud-est du Burundi, près de Rutana, la rivière Karera dévale une falaise en plusieurs branches réparties sur trois paliers, au milieu d''une végétation dense. Le site, classé aire protégée en 1980 avec la grotte voisine, figure depuis 2007 sur la liste indicative du patrimoine mondial de l''UNESCO.', 'Rutana',
       -3.83, 30.08,
       'emblematique', 'mer_riviere', '/uploads/opportunite-afrique/photos/eb2f1fd2-b43a-5c91-88ed-b3e3db2e2cef.jpg', 'Photo : Zamennest · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:La_chute_de_karera_nyakayi_1_%C3%A0_Rutana.jpg', 'https://fr.wikipedia.org/wiki/Chutes_de_Karera'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BI' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BI' LIMIT 1) AND x.nom = 'Chutes de Karera' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BI' LIMIT 1), 'Source du Nil de Rutovu', 'Sur les pentes du mont Kikizi, près de Rutovu, jaillit une source considérée comme la plus méridionale du Nil. L''explorateur allemand Burkhart Waldecker l''identifia en 1934 ; une petite pyramide de pierre marque depuis l''endroit d''où l''eau rejoint la Ruvyironza puis, de rivière en lac, la Méditerranée.', 'Rutovu (Bururi)',
       -3.8911, 29.8519,
       'emblematique', 'site_naturel', '/uploads/opportunite-afrique/photos/c85577a3-17e1-5259-87b7-cfc5a2d35a57.jpg', 'Photo : Kibengado · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Source_du_Nill.jpg', 'https://fr.wikipedia.org/wiki/Rutovu'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BI' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BI' LIMIT 1) AND x.nom = 'Source du Nil de Rutovu' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BI' LIMIT 1), 'Isombe', 'Burundi, Rwanda, est de la république démocratique du Congo', 'L''isombe est un plat de feuilles de manioc pilées, longuement cuites pour éliminer leur amertume, puis enrichies d''aubergine, d''oignon et d''huile de palme. Très répandu dans la région des Grands Lacs, il accompagne le riz, la pâte de maïs ou les bananes plantains.',
       ARRAY['1 kg de feuilles de manioc fraîches (ou 500 g pilées surgelées)', '2 aubergines africaines', '1 oignon', '2 gousses d''ail', '10 cl d''huile de palme', '2 cuillerées à soupe de pâte d''arachide', '1 poivron vert', '1 piment', 'sel']::text[],
       ARRAY['Laver les feuilles de manioc, les piler finement au mortier.', 'Les faire bouillir dans une grande quantité d''eau pendant au moins 1 heure, en renouvelant l''eau une fois.', 'Ajouter les aubergines et le poivron coupés en dés, puis laisser cuire 20 minutes.', 'Faire revenir l''oignon et l''ail dans l''huile de palme, puis les verser dans la marmite.', 'Incorporer la pâte d''arachide délayée dans un peu de bouillon, saler, ajouter le piment.', 'Laisser mijoter 15 minutes à feu doux jusqu''à obtenir une purée épaisse et servir avec du riz.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/70bdbfd1-c6d9-551f-b735-cc996698d32d.jpg']::text[], 'Photo : Mutiganda · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:ISOMBE.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BI' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BI' LIMIT 1) AND x.titre = 'Isombe' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BI' LIMIT 1), 'Khadja Nin', 'artiste_musicien', 'Née près de Gitega, Khadja Nin s''installe en Europe dans les années 1980 et chante surtout en swahili et en kirundi. Le succès de « Sambolera », en 1995, la fait connaître dans toute la francophonie ; elle a aussi siégé au jury du Festival de Cannes en 2018.',
       1959, NULL,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Khadja_Nin', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BI' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BI' LIMIT 1) AND x.nom_complet = 'Khadja Nin' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BI' LIMIT 1), 'Vénuste Niyongabo', 'sportif', 'Coureur de demi-fond originaire de la province de Makamba, Vénuste Niyongabo remporte le bronze mondial du 1 500 m en 1995, puis l''or du 5 000 m aux Jeux olympiques d''Atlanta en 1996. Cette victoire reste la première médaille olympique de l''histoire du Burundi.',
       1973, NULL,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Vénuste_Niyongabo', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BI' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BI' LIMIT 1) AND x.nom_complet = 'Vénuste Niyongabo' AND x.deleted_at IS NULL);

-- ── CD ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CD' LIMIT 1), 'Nyiragongo', 'Dominant la ville de Goma dans le parc national des Virunga, ce volcan de près de 3 470 mètres abrite au fond de son cratère un lac de lave parmi les plus vastes du monde. Ses coulées très fluides ont plusieurs fois atteint la ville, notamment en 1977, 2002 et 2021, ce qui en fait l''un des volcans les plus surveillés d''Afrique.', 'Goma (Nord-Kivu)',
       -1.5167, 29.25,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/ab1ab8f0-8097-532d-9408-65476b06cdb8.jpg', 'Photo : Cai Tjeenk Willink (Caitjeenk) · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Lava_Lake_Nyiragongo_2.jpg', 'https://fr.wikipedia.org/wiki/Nyiragongo'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CD' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CD' LIMIT 1) AND x.nom = 'Nyiragongo' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CD' LIMIT 1), 'Parc national de Kahuzi-Biega', 'À l''ouest de Bukavu, ce parc tire son nom de deux anciens volcans, le Kahuzi et le Biega, et s''étend des forêts de montagne jusqu''aux basses terres. Inscrit au patrimoine mondial en 1980, il protège l''une des dernières populations de gorilles des plaines de l''Est, ainsi que de nombreuses cascades et rivières.', 'Bukavu (Sud-Kivu)',
       -2.3148, 28.7587,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/9aeaa9aa-fe94-5153-97f6-5913d397f9c5.jpg', 'Photo : Forest Service, USDA · Domaine public', 'https://commons.wikimedia.org/wiki/File:Kahuzi-Biega_National_Park_(39423247252).jpg', 'https://fr.wikipedia.org/wiki/Parc_national_de_Kahuzi-Biega'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CD' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CD' LIMIT 1) AND x.nom = 'Parc national de Kahuzi-Biega' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CD' LIMIT 1), 'Liboké de poisson', 'République démocratique du Congo (Kinshasa, bord du fleuve), république du Congo', 'En lingala, « liboké » désigne un paquet : le poisson assaisonné y cuit enfermé dans des feuilles de bananier posées sur la braise. Cette cuisson à l''étouffée garde tout le jus et les arômes ; on ouvre le paquet à table, souvent avec de la chikwangue.',
       ARRAY['1 kg de poisson (capitaine, tilapia ou silure) en tronçons', '3 tomates', '2 oignons', '3 gousses d''ail', '1 poivron', '2 piments', '1 bouquet de ciboule', 'le jus d''un citron', '4 grandes feuilles de bananier', 'sel et poivre']::text[],
       ARRAY['Nettoyer le poisson, le citronner, le saler et le poivrer.', 'Couper finement tomates, oignons, ail, poivron, piments et ciboule, puis mélanger.', 'Passer les feuilles de bananier quelques secondes sur la flamme pour les assouplir.', 'Déposer le poisson au centre des feuilles et le recouvrir du mélange de légumes.', 'Refermer les feuilles en paquet bien serré et le ficeler.', 'Cuire 30 à 40 minutes sur la braise ou au four à 200 °C, en retournant à mi-cuisson.', 'Ouvrir le paquet à table et servir avec de la chikwangue ou du riz.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/26f653eb-79be-5abc-a17c-edf3f709f386.jpg']::text[], 'Photo : Serein · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Liboke_entrouvert_01.JPG', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CD' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CD' LIMIT 1) AND x.titre = 'Liboké de poisson' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CD' LIMIT 1), 'Papa Wemba', 'artiste_musicien', 'Figure majeure de la rumba congolaise, Papa Wemba fonde en 1977 le groupe Viva la Musica et popularise la Sape, l''art de l''élégance vestimentaire. Surnommé le « roi de la rumba », il mène une carrière internationale et meurt en 2016 sur scène, lors d''un festival à Abidjan.',
       1949, 2016,
       '/uploads/opportunite-afrique/photos/e4712dab-8f25-5efe-b788-8d3328c81d30.jpg', 'Photo : Radio Okapi · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:Papa_Wemba.jpg', 'https://fr.wikipedia.org/wiki/Papa_Wemba', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CD' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CD' LIMIT 1) AND x.nom_complet = 'Papa Wemba' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CD' LIMIT 1), 'Mbilia Bel', 'artiste_musicien', 'Née à Kananga, Mbilia Bel devient dans les années 1980 l''une des premières chanteuses vedettes de la rumba congolaise aux côtés de Tabu Ley Rochereau. Des titres comme « Nakei Nairobi » la rendent célèbre dans toute l''Afrique centrale et de l''Est.',
       1959, NULL,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Mbilia_Bel', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CD' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CD' LIMIT 1) AND x.nom_complet = 'Mbilia Bel' AND x.deleted_at IS NULL);

-- ── CF ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CF' LIMIT 1), 'Chutes de Boali', 'Au nord-ouest de Bangui, la rivière Mbali se précipite d''une cinquantaine de mètres sur un front d''environ 250 mètres de large. Depuis les années 1950, l''énergie de ces chutes alimente en électricité la capitale centrafricaine, et le site reste un lieu de promenade très fréquenté pendant la saison des pluies.', 'Boali (Ombella-M''Poko)',
       4.8742, 18.0475,
       'emblematique', 'mer_riviere', '/uploads/opportunite-afrique/photos/de21153c-01cd-5e85-9336-65c43e451e00.jpg', 'Photo : The EITI from Oslo, Norway · CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:Boali_waterfalls_-_CAR%27s_only_power_plant_(4112150917).jpg', 'https://fr.wikipedia.org/wiki/Chutes_de_Boali'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CF' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CF' LIMIT 1) AND x.nom = 'Chutes de Boali' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CF' LIMIT 1), 'Parc national du Manovo-Gounda St Floris', 'Dans le nord-est de la Centrafrique, entre savanes et plaines inondables, ce parc accueille éléphants, buffles, girafes, guépards et des colonies d''oiseaux d''eau autour de ses mares. Inscrit au patrimoine mondial en 1988, il figure sur la liste du patrimoine en péril depuis 1997 en raison du braconnage.', 'Bamingui-Bangoran',
       8.5, 21.5,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/7c6bba0e-dc2b-5086-852e-a5b21b71fc51.jpg', 'Photo : Garoa larrañeta · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Manovo.jpg', 'https://fr.wikipedia.org/wiki/Parc_national_du_Manovo-Gounda_St_Floris'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CF' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CF' LIMIT 1) AND x.nom = 'Parc national du Manovo-Gounda St Floris' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CF' LIMIT 1), 'Koko ti kôndo (feuilles de koko au poulet)', 'Centrafrique, et sous d''autres noms au Cameroun, au Gabon et dans les deux Congo', 'Le koko est la feuille d''une liane forestière, le gnetum, que l''on taille en fines lanières avant de la cuire. En Centrafrique, on le prépare avec du poulet (kôndo en sango), de la viande ou du poisson fumé, et on le sert avec la boule de manioc, le gozo.',
       ARRAY['1 poulet coupé en morceaux', '300 g de feuilles de koko (gnetum) émincées très finement', '2 oignons', '3 tomates', '2 gousses d''ail', '10 cl d''huile de palme', '2 cuillerées à soupe de pâte d''arachide', '1 piment', 'sel']::text[],
       ARRAY['Saler les morceaux de poulet et les faire dorer dans l''huile de palme.', 'Ajouter les oignons, l''ail et les tomates hachés, puis laisser revenir 5 minutes.', 'Mouiller avec 50 cl d''eau et cuire 25 minutes à couvert.', 'Laver soigneusement les lanières de koko et les ajouter au poulet.', 'Incorporer la pâte d''arachide délayée et le piment, puis laisser mijoter 20 minutes en remuant.', 'Servir chaud avec le gozo (boule de manioc) ou du riz.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/a572551d-d5a7-5bc0-aec5-d346e271d0f4.jpg']::text[], 'Photo : Zakalingba · CC0', 'https://commons.wikimedia.org/wiki/File:Yabanda_ti_koko_na_kondo.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CF' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CF' LIMIT 1) AND x.titre = 'Koko ti kôndo (feuilles de koko au poulet)' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CF' LIMIT 1), 'Barthélemy Boganda', 'politique', 'Premier prêtre catholique de l''Oubangui-Chari, Barthélemy Boganda devient député à l''Assemblée nationale française en 1946 et fonde le Mouvement pour l''évolution sociale de l''Afrique noire. Il proclame la République centrafricaine le 1er décembre 1958 et meurt dans un accident d''avion en 1959.',
       1910, 1959,
       '/uploads/opportunite-afrique/photos/c8596776-a0d5-5f77-b060-b35e0d023898.jpg', 'Photo : unknown, Présence Congolaise · Domaine public', 'https://commons.wikimedia.org/wiki/File:Barth%C3%A9lemy_Boganda_in_1958.jpg', 'https://fr.wikipedia.org/wiki/Barthélemy_Boganda', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CF' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CF' LIMIT 1) AND x.nom_complet = 'Barthélemy Boganda' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CF' LIMIT 1), 'Élisabeth Domitien', 'politique', 'Militante de la première heure aux côtés de Boganda, Élisabeth Domitien est nommée Premier ministre de la Centrafrique en 1975. Elle devient ainsi la première femme à diriger un gouvernement sur le continent africain, fonction qu''elle occupe jusqu''en 1976.',
       1925, 2005,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Élisabeth_Domitien', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CF' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CF' LIMIT 1) AND x.nom_complet = 'Élisabeth Domitien' AND x.deleted_at IS NULL);

-- ── CG ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CG' LIMIT 1), 'Gorges de Diosso', 'À environ 35 kilomètres de Pointe-Noire, la pluie a creusé dans la latérite tendre de vastes cirques aux parois rouges et ocre, profonds de près de 80 mètres. Couvertes de forêt à leur base, ces gorges sont souvent comparées, à leur échelle, à un petit Grand Canyon et offrent un belvédère spectaculaire sur la côte du Kouilou.', 'Diosso (Kouilou)',
       -4.6189, 11.8353,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/87dd9574-2146-5703-8e9b-87787ce51c5a.jpg', 'Photo : Luxy keys · CC0', 'https://commons.wikimedia.org/wiki/File:Gorges_de_Diosso_,Congo_Kouilou.jpg', 'https://fr.wikipedia.org/wiki/Gorges_de_Diosso'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CG' LIMIT 1) AND x.nom = 'Gorges de Diosso' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CG' LIMIT 1), 'Basilique Sainte-Anne-du-Congo', 'Dans le quartier de Poto-Poto, cette basilique dessinée par l''architecte Roger Erell fut consacrée en 1949. Ses arcs en ogive inspirés des formes locales et son toit couvert d''environ 240 000 tuiles de céramique verte en font l''un des monuments les plus reconnaissables de Brazzaville ; son clocher n''a été achevé qu''en 2011.', 'Brazzaville',
       -4.2685, 15.2845,
       'emblematique', 'eglise', '/uploads/opportunite-afrique/photos/2893eef7-ae23-54a1-846a-09977afbc4b8.jpg', 'Photo : Henri van der Noot · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Brazzaville_-_Basilique_Sainte-Anne-du-Congo.jpg', 'https://fr.wikipedia.org/wiki/Basilique_Sainte-Anne-du-Congo_de_Brazzaville'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CG' LIMIT 1) AND x.nom = 'Basilique Sainte-Anne-du-Congo' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CG' LIMIT 1), 'Saka-saka', 'République du Congo, république démocratique du Congo (où on l''appelle aussi pondu), Angola', 'Le saka-saka est un plat de feuilles de manioc pilées puis cuites plusieurs heures, souvent avec du poisson salé ou fumé, de l''huile de palme et parfois de la pâte d''arachide. Plat du quotidien à Brazzaville comme à Pointe-Noire, il accompagne le foufou ou la chikwangue.',
       ARRAY['1 kg de feuilles de manioc pilées', '300 g de poisson salé ou fumé', '2 oignons', '3 gousses d''ail', '15 cl d''huile de palme', '2 aubergines', '1 poivron', '1 piment', 'sel']::text[],
       ARRAY['Faire tremper le poisson salé dans l''eau 1 heure pour le dessaler, puis l''émietter.', 'Mettre les feuilles pilées dans une marmite, couvrir d''eau et cuire à feu moyen pendant 1 heure 30.', 'Ajouter les aubergines et le poivron en morceaux, puis l''oignon et l''ail hachés.', 'Incorporer le poisson et l''huile de palme, puis poursuivre la cuisson 45 minutes en remuant de temps en temps.', 'Saler, ajouter le piment et laisser réduire jusqu''à une consistance épaisse.', 'Servir avec du foufou ou de la chikwangue.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/ed4761f1-f862-5379-8b90-fd33fcc62917.jpg']::text[], 'Photo : T.K. Naliaka · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Saka-saka_-_pounded_and_cooked_cassava_leaves.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CG' LIMIT 1) AND x.titre = 'Saka-saka' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CG' LIMIT 1), 'Tchicaya U Tam''si', 'artiste_autre', 'Poète, romancier et dramaturge, Gérald-Félix Tchicaya, dit Tchicaya U Tam''si, publie « Le Mauvais Sang » en 1955 et devient l''une des voix majeures de la poésie africaine d''expression française. Il travaille de longues années à l''UNESCO tout en poursuivant son œuvre.',
       1931, 1988,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Tchicaya_U_Tam''si', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CG' LIMIT 1) AND x.nom_complet = 'Tchicaya U Tam''si' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CG' LIMIT 1), 'Natacha Ngoye Akamabi', 'sportif', 'Sprinteuse née à Pointe-Noire, Natacha Ngoye Akamabi remporte le 100 m et le 200 m aux Jeux de la Francophonie de 2017, puis le bronze du 200 m aux Jeux africains de 2024. Elle a porté le drapeau congolais aux Jeux olympiques de Tokyo et de Paris.',
       1993, NULL,
       '/uploads/opportunite-afrique/photos/ba76fbd3-4597-5ab7-9fe6-d2b2c0a5415c.jpg', 'Photo : Africany · CC0', 'https://commons.wikimedia.org/wiki/File:Natacha_Ngoye.jpg', 'https://fr.wikipedia.org/wiki/Natacha_Ngoye_Akamabi', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CG' LIMIT 1) AND x.nom_complet = 'Natacha Ngoye Akamabi' AND x.deleted_at IS NULL);

-- ── GA ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GA' LIMIT 1), 'Parc national de la Lopé', 'Au centre du Gabon, le long de l''Ogooué, la Lopé mêle forêt tropicale et savanes héritées des périodes sèches. Inscrit au patrimoine mondial en 2007 pour sa nature comme pour ses vestiges archéologiques, dont de nombreuses gravures rupestres, le parc abrite éléphants de forêt, mandrills et gorilles.', 'Lopé (Ogooué-Ivindo)',
       -0.5253, 11.5428,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/983f2477-a9b8-5df9-a17b-a923a21b9aec.jpg', 'Photo : Ngangorica · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Elephants_in_Lop%C3%A9_National_Park.JPG', 'https://fr.wikipedia.org/wiki/Parc_national_de_la_Lopé'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GA' LIMIT 1) AND x.nom = 'Parc national de la Lopé' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GA' LIMIT 1), 'Parc national de Loango', 'Sur la côte atlantique du Gabon, ce parc juxtapose lagunes, mangroves, savanes et forêts qui descendent jusqu''au rivage. Il est connu pour ses scènes rares d''éléphants, de buffles et d''hippopotames sur les plages, tandis que baleines et tortues marines fréquentent ses eaux.', 'Ogooué-Maritime',
       -2.1667, 9.5667,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/ae2b1407-cbd5-5dfc-82ea-07851797b440.jpg', 'Photo : Kurt Dundy at English Wikipedia · CC BY 3.0', 'https://commons.wikimedia.org/wiki/File:Gabon_Loango_National_Park_Elephant_with_offspring.jpeg', 'https://fr.wikipedia.org/wiki/Parc_national_de_Loango'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GA' LIMIT 1) AND x.nom = 'Parc national de Loango' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GA' LIMIT 1), 'Poulet nyembwè', 'Gabon, et sous le nom de moambe dans les deux Congo', 'Plat de fête emblématique du Gabon, le poulet nyembwè cuit dans une sauce onctueuse tirée de la pulpe des noix de palme. On le sert avec du riz, des bananes plantains ou des bâtons de manioc, et on le prépare aussi avec du poisson.',
       ARRAY['1 poulet coupé en morceaux', '1 kg de noix de palme fraîches (ou 400 g de pâte de noix de palme)', '2 oignons', '3 gousses d''ail', '2 tomates', '1 piment', '1 cube de bouillon', 'sel et poivre']::text[],
       ARRAY['Faire bouillir les noix de palme 30 minutes, les piler puis les presser dans de l''eau tiède pour en extraire un jus orangé, et filtrer.', 'Assaisonner le poulet de sel, poivre et ail, puis le faire revenir dans une marmite.', 'Ajouter les oignons et les tomates hachés et laisser fondre quelques minutes.', 'Verser le jus de noix de palme sur le poulet, ajouter le bouillon et le piment.', 'Laisser mijoter à feu doux 45 minutes jusqu''à ce que la sauce épaississe et que l''huile remonte en surface.', 'Servir avec du riz, des plantains ou des bâtons de manioc.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/50e34f43-6778-5b6d-a76c-2917ab2981a6.jpg']::text[], 'Photo : Mabiala serge · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Plat_de_Nyembwe.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GA' LIMIT 1) AND x.titre = 'Poulet nyembwè' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GA' LIMIT 1), 'Angèle Rawiri', 'artiste_autre', 'Née à Port-Gentil, Angèle Rawiri est considérée comme la première romancière gabonaise. Son roman « Elonga » paraît en 1980, suivi de « G''amérakano » et de « Fureurs et cris de femmes », qui interrogent la condition féminine et les tensions de la société urbaine.',
       1954, 2010,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Angèle_Rawiri', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GA' LIMIT 1) AND x.nom_complet = 'Angèle Rawiri' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GA' LIMIT 1), 'Pierre-Emerick Aubameyang', 'sportif', 'Attaquant international gabonais, Pierre-Emerick Aubameyang est élu Ballon d''or africain en 2015. Meilleur buteur de la Bundesliga avec le Borussia Dortmund en 2017, il partage ensuite le Soulier d''or de la Premier League avec Arsenal en 2019.',
       1989, NULL,
       '/uploads/opportunite-afrique/photos/6af27917-17ce-5e5e-a25b-aca339048433.jpg', 'Photo : Chensiyuan · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:1_Pierre-Emerick_Aubameyang_(cropped).jpg', 'https://fr.wikipedia.org/wiki/Pierre-Emerick_Aubameyang', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GA' LIMIT 1) AND x.nom_complet = 'Pierre-Emerick Aubameyang' AND x.deleted_at IS NULL);

-- ── GQ ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GQ' LIMIT 1), 'Pico Basilé', 'Point culminant de la Guinée équatoriale avec environ 3 011 mètres, ce volcan occupe le nord de l''île de Bioko, non loin de Malabo. Ses pentes couvertes de forêts de montagne sont protégées par un parc national, et son sommet, souvent pris dans les nuages, offre par temps clair une vue jusqu''au mont Cameroun.', 'Île de Bioko',
       3.5833, 8.7667,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/6cb00851-a94a-576e-ace2-158b3006fb4c.jpg', 'Photo : Serge Moons · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Pico_Basil%C3%A9.jpg', 'https://fr.wikipedia.org/wiki/Pico_Basilé'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GQ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GQ' LIMIT 1) AND x.nom = 'Pico Basilé' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GQ' LIMIT 1), 'Cathédrale Sainte-Élisabeth de Malabo', 'Bâtie entre 1897 et 1916 sur les plans du père Luis Sagarra, cette cathédrale néogothique aux deux tours encadrant une façade de 40 mètres est la plus grande église du pays. Siège de l''archidiocèse de Malabo, elle a perdu sa toiture dans un incendie en janvier 2020, mais sa structure a été préservée.', 'Malabo',
       3.757, 8.7828,
       'emblematique', 'eglise', '/uploads/opportunite-afrique/photos/368fb2ed-50ac-56b6-bdcb-0f6003a9a4fd.jpg', 'Photo : Denis Barthel · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Santa_Isabel_Malabo_20131224_140204.jpg', 'https://fr.wikipedia.org/wiki/Cathédrale_Sainte-Élisabeth_de_Malabo'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GQ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GQ' LIMIT 1) AND x.nom = 'Cathédrale Sainte-Élisabeth de Malabo' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GQ' LIMIT 1), 'Pepesup', 'Guinée équatoriale (Bioko et Río Muni), et plus largement le golfe de Guinée', 'Le pepesup, dont le nom vient de l''anglais « pepper soup », est un bouillon très relevé où cuisent du poisson frais ou de la viande avec piment et épices. Servi brûlant, il est apprécié comme plat réconfortant et lors des rassemblements familiaux.',
       ARRAY['1 kg de poisson frais (bar, capitaine ou dorade) en tranches', '2 oignons', '3 gousses d''ail', '1 morceau de gingembre', '2 à 3 piments', '2 tomates', '1 bouquet de basilic africain ou de persil', '1,5 l d''eau', 'sel']::text[],
       ARRAY['Nettoyer le poisson, le couper en tranches épaisses et le saler.', 'Porter l''eau à ébullition avec les oignons, l''ail, le gingembre et les piments écrasés.', 'Ajouter les tomates coupées et laisser bouillir 10 minutes.', 'Plonger délicatement le poisson dans le bouillon et cuire 15 minutes à petit feu, sans remuer.', 'Ajouter les herbes hachées, rectifier le sel et servir aussitôt.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/ec630477-abaf-524f-81dc-eb46394d53cb.jpg']::text[], 'Photo : Miguel Obono · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Pepesup.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GQ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GQ' LIMIT 1) AND x.titre = 'Pepesup' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GQ' LIMIT 1), 'Éric Moussambani', 'sportif', 'Aux Jeux olympiques de Sydney en 2000, Éric Moussambani nage le 100 m nage libre en 1 min 52 s, quelques mois seulement après avoir appris à nager. Sa persévérance, saluée par tout le public, lui vaut le surnom d''« Eric l''anguille » et une renommée mondiale.',
       1978, NULL,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Éric_Moussambani', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GQ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GQ' LIMIT 1) AND x.nom_complet = 'Éric Moussambani' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GQ' LIMIT 1), 'Trinidad Morgades Besari', 'artiste_autre', 'Née à Malabo, Trinidad Morgades Besari est la première Équato-Guinéenne à suivre des études universitaires. Écrivaine et linguiste, elle publie en 1991 la pièce « Antígona », qui transpose la tragédie de Sophocle sous la dictature de Macías, et devient vice-rectrice de l''université nationale.',
       1931, 2019,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Trinidad_Morgades_Besari', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GQ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'GQ' LIMIT 1) AND x.nom_complet = 'Trinidad Morgades Besari' AND x.deleted_at IS NULL);

-- ── ST ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ST' LIMIT 1), 'Pico Cão Grande', 'Dans le sud de l''île, ce piton de roche volcanique se dresse d''environ 300 mètres au-dessus de la forêt, jusqu''à 663 mètres d''altitude. Il s''agit d''un ancien conduit de volcan mis à nu par l''érosion : sa silhouette d''aiguille, visible de loin, en a fait le symbole naturel de Sao Tomé-et-Principe.', 'Caué (île de São Tomé)',
       0.1181, 6.5664,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/e7082134-734d-5624-9671-798e6780b2ff.jpg', 'Photo : Helena Van Eykeren from Gent, Belgium · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:2012SaoTome-470_(8042896150).jpg', 'https://fr.wikipedia.org/wiki/Pico_Cão_Grande'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ST' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ST' LIMIT 1) AND x.nom = 'Pico Cão Grande' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ST' LIMIT 1), 'Forte de São Sebastião', 'Élevé par les Portugais en 1575 à l''extrémité sud de la baie d''Ana Chaves, ce fort fut la première construction défensive de l''île. Agrandi au fil des siècles, il abrite depuis 1976 le Musée national, consacré notamment à l''esclavage et à la vie dans les plantations de cacao et de café.', 'São Tomé (ville)',
       0.3507, 6.7475,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/dc4d246a-b08e-5e20-8734-86a23f6f4e10.jpg', 'Photo : Helena Van Eykeren from Gent, Belgium · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:Forte_de_S%C3%A3o_Sebasti%C3%A3o_(S%C3%A3o_Tom%C3%A9)_(8084248638).jpg', 'https://pt.wikipedia.org/wiki/Forte_de_São_Sebastião_(São_Tomé)'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ST' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ST' LIMIT 1) AND x.nom = 'Forte de São Sebastião' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ST' LIMIT 1), 'Calulu', 'Sao Tomé-et-Principe, Angola', 'Plat national de Sao Tomé-et-Principe, le calulu mijote longuement du poisson fumé et frais, ou du poulet, avec de l''huile de palme, des légumes et un mélange d''herbes locales. On le sert avec de l''angu, une purée de banane plantain, ou avec du riz.',
       ARRAY['600 g de poisson frais', '300 g de poisson fumé', '10 cl d''huile de palme', '2 aubergines', '200 g de gombos', '3 tomates', '2 oignons', '1 poignée d''herbes aromatiques (ossame, micocó ou basilic)', '1 piment', 'sel']::text[],
       ARRAY['Faire tremper le poisson fumé, retirer les arêtes et l''émietter grossièrement.', 'Faire revenir les oignons dans l''huile de palme, puis ajouter les tomates et le piment.', 'Ajouter les aubergines et les gombos coupés, mouiller avec 50 cl d''eau et cuire 20 minutes.', 'Incorporer le poisson fumé et les herbes hachées, puis laisser mijoter 30 minutes à feu doux.', 'Ajouter le poisson frais en morceaux et cuire encore 15 minutes sans remuer.', 'Servir avec de l''angu de banane ou du riz blanc.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/a9ee3405-212f-54d7-bbf9-2ebb6351d041.jpg']::text[], 'Photo : elingunnur · CC BY 3.0', 'https://commons.wikimedia.org/wiki/File:Calulu.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ST' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ST' LIMIT 1) AND x.titre = 'Calulu' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ST' LIMIT 1), 'Alda do Espírito Santo', 'artiste_autre', 'Poétesse engagée dans la lutte pour l''indépendance, Alda do Espírito Santo a écrit les paroles de l''hymne national « Independência total ». Après 1975, elle occupe des fonctions ministérielles dans l''éducation et la culture, puis préside l''Assemblée nationale.',
       1926, 2010,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Alda_do_Espírito_Santo', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ST' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ST' LIMIT 1) AND x.nom_complet = 'Alda do Espírito Santo' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ST' LIMIT 1), 'Francisco José Tenreiro', 'artiste_autre', 'Géographe et poète, Francisco José Tenreiro publie en 1942 le recueil « Ilha de Nome Santo », considéré comme l''un des premiers textes de la négritude en langue portugaise. Universitaire à Lisbonne, il consacre aussi des travaux de référence à la géographie de son île natale.',
       1921, 1963,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Francisco_José_Tenreiro', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ST' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ST' LIMIT 1) AND x.nom_complet = 'Francisco José Tenreiro' AND x.deleted_at IS NULL);

-- ── TD ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TD' LIMIT 1), 'Lacs d''Ounianga', 'En plein Sahara, dans le nord-est du Tchad, une vingtaine de lacs alimentés par une nappe d''eau fossile survivent sous un climat parmi les plus arides du monde. Leurs eaux douces, salées ou hypersalées prennent des teintes variées ; l''ensemble est inscrit au patrimoine mondial de l''UNESCO depuis 2012.', 'Ounianga Kébir (Ennedi-Ouest)',
       18.9833, 20.6667,
       'emblematique', 'mer_riviere', '/uploads/opportunite-afrique/photos/2aeee07c-f107-5356-9836-e1bc147c3a59.jpg', 'Photo : Jacques Taberlet · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Ounianga_Serir.jpg', 'https://fr.wikipedia.org/wiki/Lacs_d''Ounianga'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TD' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TD' LIMIT 1) AND x.nom = 'Lacs d''Ounianga' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TD' LIMIT 1), 'Guelta d''Archei', 'Encaissée entre de hautes falaises de grès du massif de l''Ennedi, cette guelta est une réserve d''eau permanente où les caravanes viennent abreuver leurs dromadaires. Elle abrite encore quelques crocodiles du désert, survivants d''une époque où le Sahara était vert, et fait partie d''un site inscrit au patrimoine mondial en 2016.', 'Massif de l''Ennedi',
       16.9042, 21.7738,
       'emblematique', 'site_naturel', '/uploads/opportunite-afrique/photos/446c258b-4637-552c-938e-e4dbac9a874a.jpg', 'Photo : Valerian Guillot · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:Guelta_d%E2%80%99Arche%C3%AF,_Chad.jpg', 'https://fr.wikipedia.org/wiki/Guelta_d''Archei'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TD' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TD' LIMIT 1) AND x.nom = 'Guelta d''Archei' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TD' LIMIT 1), 'Boule et sauce de gombo sec', 'Tchad, nord du Cameroun, Soudan, Centrafrique', 'La boule, pâte ferme de mil, de sorgho ou de maïs, est le plat de base de nombreux foyers tchadiens. On la partage à la main autour d''un plat commun, trempée dans une sauce de gombo séché, souvent relevée de kawal, un condiment de feuilles fermentées.',
       ARRAY['500 g de farine de mil ou de sorgho', '1,5 l d''eau', '100 g de gombo séché en poudre', '300 g de viande de bœuf ou de poisson séché', '1 oignon', '2 cuillerées à soupe d''huile', '1 cuillerée à café de kawal (facultatif)', '1 piment', 'sel']::text[],
       ARRAY['Couper la viande en petits morceaux, la faire revenir avec l''oignon dans l''huile, puis couvrir d''eau et cuire 40 minutes.', 'Ajouter le kawal et le piment, puis verser le gombo en poudre en fouettant pour éviter les grumeaux.', 'Laisser épaissir 10 minutes à feu doux et saler : la sauce doit être filante.', 'Pour la boule, porter 1 l d''eau à ébullition et y verser la farine en pluie en remuant avec une spatule.', 'Ajouter le reste de farine et d''eau au besoin en travaillant énergiquement jusqu''à obtenir une pâte ferme et lisse.', 'Façonner la pâte en dôme dans un bol mouillé, démouler et servir avec la sauce à part.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/49bb705d-8623-5938-b992-f63b633ddc9c.jpg']::text[], 'Photo : Abdeldjelil Souleyman · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Boule_avec_sauce_de_gombo_sec_en_plus_%22cawal%22_(Tchad).jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TD' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TD' LIMIT 1) AND x.titre = 'Boule et sauce de gombo sec' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TD' LIMIT 1), 'Kaltouma Nadjina', 'sportif', 'Née à Bol, au bord du lac Tchad, Kaltouma Nadjina est la plus grande sprinteuse de l''histoire de son pays. Double championne d''Afrique du 200 m et du 400 m en 2002, cinquième de la finale mondiale du 400 m en 2001, elle a participé à plusieurs Jeux olympiques.',
       1977, NULL,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Kaltouma_Nadjina', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TD' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TD' LIMIT 1) AND x.nom_complet = 'Kaltouma Nadjina' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TD' LIMIT 1), 'Mahamat Saleh Haroun', 'artiste_autre', 'Né à Abéché, Mahamat Saleh Haroun est le cinéaste tchadien le plus reconnu. Après « Abouna » et « Daratt », récompensé à Venise en 2006, il obtient le prix du jury du Festival de Cannes en 2010 avec « Un homme qui crie », premier film tchadien en compétition officielle.',
       1961, NULL,
       '/uploads/opportunite-afrique/photos/16a8a306-24be-5bdd-abf6-63c8cfe3329c.jpg', 'Photo : Masha Kuvshinova at https://www.flickr.com/photos/kuvshinova/ · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:MahametSalehHarounCannesMay10.jpg', 'https://fr.wikipedia.org/wiki/Mahamat_Saleh_Haroun', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TD' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TD' LIMIT 1) AND x.nom_complet = 'Mahamat Saleh Haroun' AND x.deleted_at IS NULL);

-- ── CM ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CM' LIMIT 1), 'Rhumsiki', 'Dans les monts Mandara, près de la frontière nigériane, le village kapsiki de Rhumsiki fait face à un paysage de pitons volcaniques dressés au-dessus d''un plateau aride. Ces aiguilles de roche volcanique, restes de cheminées de volcans dégagées par l''érosion, comptent parmi les panoramas les plus photographiés du Cameroun.', 'Rhumsiki (Mayo-Tsanaga, Extrême-Nord)',
       10.4833, 13.6,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/410b5980-77c2-54d5-b47f-5c6c756e83d0.jpg', 'Photo : krishna naudin · CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:Rhumsiki_peak,_North_Cameroon_(25989204581).jpg', 'https://fr.wikipedia.org/wiki/Rhumsiki'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CM' LIMIT 1) AND x.nom = 'Rhumsiki' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CM' LIMIT 1), 'Palais des sultans bamouns', 'Achevé en 1917 à Foumban, ce palais de briques aux galeries en arcades est toujours la résidence du sultan, roi des Bamouns. Il abrite un musée retraçant la dynastie depuis 1394, notamment le règne d''Ibrahim Njoya, souverain qui inventa à la fin du XIXe siècle une écriture propre à son peuple.', 'Foumban',
       5.7329, 10.9013,
       'emblematique', 'immeuble_edifice', '/uploads/opportunite-afrique/photos/08ef8abb-2a58-58e3-9d23-8c81b0e01d06.jpg', 'Photo : Elin · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:The_Sultans_Palace,_Foumban.jpg', 'https://fr.wikipedia.org/wiki/Palais_des_sultans_bamouns'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CM' LIMIT 1) AND x.nom = 'Palais des sultans bamouns' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CM' LIMIT 1), 'Eru', 'Cameroun (Sud-Ouest et Nord-Ouest, notamment le département de la Manyu), Nigeria (État de Cross River)', 'L''eru associe les feuilles finement émincées du gnetum (eru) à la feuille de waterleaf, à l''huile de palme, aux écrevisses séchées et à diverses viandes. Originaire du pays bayangi, dans le Sud-Ouest, il se mange traditionnellement avec le water fufu, une pâte de manioc fermenté.',
       ARRAY['300 g de feuilles d''eru émincées', '500 g de waterleaf (ou d''épinards)', '300 g de peau de bœuf (kanda) et de viande', '150 g de poisson séché (stockfish)', '3 cuillerées à soupe d''écrevisses séchées moulues', '25 cl d''huile de palme', '1 piment', '1 cube de bouillon', 'sel']::text[],
       ARRAY['Cuire la viande, la peau de bœuf et le poisson séché dans un peu d''eau salée pendant 40 minutes.', 'Laver et émincer très finement le waterleaf, puis l''ajouter à la viande et laisser réduire jusqu''à évaporation de son eau.', 'Ajouter l''eru lavé et les écrevisses moulues, puis bien mélanger.', 'Verser l''huile de palme, ajouter le piment et le bouillon, puis laisser mijoter 15 minutes en remuant.', 'Rectifier l''assaisonnement et servir avec du water fufu ou du garri.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/d623a18e-21ca-5060-8ee9-efa76d98818f.jpg']::text[], 'Photo : Minette Lontsie · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Water_fufu_and_Eru.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CM' LIMIT 1) AND x.titre = 'Eru' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CM' LIMIT 1), 'Françoise Mbango Etone', 'sportif', 'Née à Yaoundé, Françoise Mbango Etone devient en 2004 la première championne olympique de l''histoire du Cameroun, au triple saut, à Athènes. Elle conserve son titre à Pékin en 2008 avec un bond de 15,39 mètres, record olympique.',
       1976, NULL,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Françoise_Mbango_Etone', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CM' LIMIT 1) AND x.nom_complet = 'Françoise Mbango Etone' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CM' LIMIT 1), 'Mongo Beti', 'artiste_autre', 'De son vrai nom Alexandre Biyidi Awala, Mongo Beti est l''un des grands romanciers africains du XXe siècle. Auteur du « Pauvre Christ de Bomba » (1956), il dénonce le colonialisme puis le néocolonialisme ; son essai « Main basse sur le Cameroun » fut saisi en France en 1972.',
       1932, 2001,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Mongo_Beti', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CM' LIMIT 1) AND x.nom_complet = 'Mongo Beti' AND x.deleted_at IS NULL);

-- ── DJ ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DJ' LIMIT 1), 'Lac Assal', 'Lac salé niché au fond d''une dépression volcanique, à environ 155 mètres sous le niveau de la mer : c''est le point le plus bas du continent africain. Ses eaux turquoise, bien plus salées que l''océan, sont bordées d''une vaste croûte de sel blanc que les caravanes afar exploitent depuis des siècles.', 'Tadjourah (région)',
       11.65, 42.4167,
       'emblematique', 'site_naturel', '/uploads/opportunite-afrique/photos/709fb19f-4f19-54ab-a8d3-bff322a174d6.jpg', 'Photo : Fishercd · Domaine public', 'https://commons.wikimedia.org/wiki/File:Lake_Assal_1-Djibouti.jpg', 'https://fr.wikipedia.org/wiki/Lac_Assal'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DJ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DJ' LIMIT 1) AND x.nom = 'Lac Assal' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DJ' LIMIT 1), 'Ghoubbet el-Kharab', 'Baie profonde d''environ 200 mètres, reliée au golfe de Tadjourah par une passe étroite aux courants violents. Son nom arabe signifie « le gouffre des démons ». Encerclée de falaises et dominée par le volcan Ardoukôba, qui la sépare du lac Assal, elle attire pêcheurs, plongeurs et scientifiques, dont l''équipe du commandant Cousteau.', 'Tadjourah (région)',
       11.5261, 42.6036,
       'emblematique', 'mer_riviere', '/uploads/opportunite-afrique/photos/d6f1cd93-2b20-5841-b9fd-9e2e8e8ab59c.jpg', 'Photo : Benlilkon93 · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Goubet.jpg', 'https://fr.wikipedia.org/wiki/Ghoubbet-el-Kharab'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DJ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DJ' LIMIT 1) AND x.nom = 'Ghoubbet el-Kharab' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DJ' LIMIT 1), 'Skoudehkaris', 'Djibouti, et plus largement les familles somalies et afar de la Corne de l''Afrique', 'Considéré comme le plat national de Djibouti, le skoudehkaris est un riz cuit dans la même marmite que la viande, à la manière d''un pilaf. Ses épices (cardamome, cumin, clou de girofle, cannelle) rappellent les échanges anciens entre la Corne de l''Afrique, la péninsule Arabique et l''Inde.',
       ARRAY['500 g d''épaule d''agneau ou de chevreau en morceaux', '400 g de riz basmati', '2 oignons émincés', '3 tomates concassées', '2 gousses d''ail écrasées', '1 cuillère à café de cumin moulu', '4 gousses de cardamome', '3 clous de girofle et 1 bâton de cannelle', '3 cuillères à soupe d''huile', 'Sel et 1 litre d''eau chaude']::text[],
       ARRAY['Rincer le riz jusqu''à ce que l''eau soit claire, puis le laisser tremper 20 minutes.', 'Faire revenir les oignons dans l''huile, ajouter l''ail et les épices entières, puis la viande, et la dorer sur toutes les faces.', 'Ajouter les tomates et le cumin, saler, couvrir d''eau chaude et laisser mijoter 45 minutes jusqu''à ce que la viande soit tendre.', 'Égoutter le riz, le verser dans la marmite et compléter le bouillon pour qu''il dépasse le riz d''un centimètre.', 'Couvrir et cuire à feu très doux 20 minutes, sans remuer, jusqu''à absorption du liquide.', 'Aérer le riz à la fourchette et servir avec une banane et une salade de piments verts.']::text[],
       '{}'::text[], NULL, NULL, auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DJ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DJ' LIMIT 1) AND x.titre = 'Skoudehkaris' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DJ' LIMIT 1), 'Abdourahman Waberi', 'artiste_autre', 'Écrivain né à Djibouti en 1965, il s''est fait connaître avec le recueil de nouvelles « Le Pays sans ombre » (1994). Romancier, poète et essayiste de langue française, il a notamment imaginé une Afrique prospère dans « Aux États-Unis d''Afrique » (2006) et enseigne la littérature aux États-Unis.',
       1965, NULL,
       '/uploads/opportunite-afrique/photos/5844f801-a1ea-5376-8d66-090a140064c4.jpg', 'Photo : Béka · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Abdourahman_Waberi.JPG', 'https://fr.wikipedia.org/wiki/Abdourahman_Waberi', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DJ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DJ' LIMIT 1) AND x.nom_complet = 'Abdourahman Waberi' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DJ' LIMIT 1), 'Ayanleh Souleiman', 'sportif', 'Coureur de demi-fond né en 1992 à Djibouti, spécialiste du 1 500 mètres. Champion du monde en salle de la distance en 2014, il détient les records nationaux du 1 500 m et du 3 000 m, ainsi que la meilleure performance mondiale en salle du 1 000 mètres, établie à Stockholm en 2016.',
       1992, NULL,
       '/uploads/opportunite-afrique/photos/d3215bce-9643-57a4-8c92-a3a8d4546aaf.jpg', 'Photo : Frankie Fouganthin · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Ayanleh_Souleiman_in_2015.jpg', 'https://fr.wikipedia.org/wiki/Ayanleh_Souleiman', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DJ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DJ' LIMIT 1) AND x.nom_complet = 'Ayanleh Souleiman' AND x.deleted_at IS NULL);

-- ── ER ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ER' LIMIT 1), 'Fiat Tagliero', 'Station-service bâtie en 1938 dans un style futuriste : sa tour centrale porte deux ailes de béton en porte-à-faux d''une quinzaine de mètres, qui évoquent un avion prêt à décoller. Elle est l''un des emblèmes du patrimoine moderniste d''Asmara, ville inscrite au patrimoine mondial de l''UNESCO en 2017.', 'Asmara',
       15.3283, 38.9258,
       'emblematique', 'immeuble_edifice', '/uploads/opportunite-afrique/photos/f6111e8d-fa18-5226-8063-7d2180328ee9.jpg', 'Photo : Martin Schibbye · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Fiat_Tagliero_building_in_Asmara.jpg', 'https://fr.wikipedia.org/wiki/Fiat_Tagliero'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ER' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ER' LIMIT 1) AND x.nom = 'Fiat Tagliero' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ER' LIMIT 1), 'Massaoua', 'Ville portuaire de la mer Rouge dont le centre historique occupe une île reliée au continent par des chaussées. Ses maisons de corail, ses mosquées et ses arcades mêlent influences ottomanes, égyptiennes et italiennes. Deuxième port de la Corne de l''Afrique, elle est reliée à Asmara par un chemin de fer construit à l''époque coloniale.', 'Massaoua',
       15.6, 39.4333,
       'emblematique', 'immeuble_edifice', '/uploads/opportunite-afrique/photos/2569317a-c87a-5ace-bc8d-075dcb554f47.jpg', 'Photo : Reinhard Dietrich · CC0', 'https://commons.wikimedia.org/wiki/File:Historic_Center_Massawa_Panorama.JPG', 'https://fr.wikipedia.org/wiki/Massaoua'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ER' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ER' LIMIT 1) AND x.nom = 'Massaoua' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ER' LIMIT 1), 'Zigni', 'Érythrée, et nord de l''Éthiopie (Tigré) sous le nom de tsebhi ou kai wat', 'Ce ragoût rouge est regardé comme le plat national de l''Érythrée. Sa couleur et son piquant viennent du berbéré, mélange de piments et d''épices, et sa longue cuisson en fait souvent un plat de fête. On le dépose sur une galette d''injera, que l''on déchire avec les doigts pour saisir la sauce.',
       ARRAY['800 g de bœuf (ou d''agneau) en petits cubes', '4 oignons rouges finement hachés', '3 cuillères à soupe de berbéré', '3 tomates mixées ou 2 cuillères à soupe de concentré', '4 gousses d''ail et 1 morceau de gingembre râpés', '4 cuillères à soupe de beurre clarifié épicé (tesmi) ou d''huile', '1 cuillère à café de sel', '50 cl d''eau', 'Injera pour servir']::text[],
       ARRAY['Faire suer les oignons à sec dans une cocotte, à feu moyen, en remuant, jusqu''à ce qu''ils soient fondants.', 'Ajouter le beurre clarifié, puis le berbéré, et laisser cuire quelques minutes sans brûler les épices.', 'Incorporer l''ail, le gingembre et les tomates, puis mijoter 15 minutes pour obtenir une sauce épaisse.', 'Ajouter la viande, bien l''enrober de sauce, saler et verser l''eau.', 'Couvrir et laisser mijoter au moins une heure, en ajoutant un peu d''eau si nécessaire.', 'Servir chaud sur une galette d''injera.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/e3fe2a6d-6651-5385-8862-f48672726bbd.jpg']::text[], 'Photo : LittleT889 · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Zigni.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ER' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ER' LIMIT 1) AND x.titre = 'Zigni' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ER' LIMIT 1), 'Helen Meles', 'artiste_musicien', 'Chanteuse et actrice érythréenne, interprète en tigrigna parmi les plus populaires de son pays et de sa diaspora. Elle a publié plusieurs albums et tenu des rôles dans de nombreux films érythréens à succès, ce qui en fait une figure majeure de la culture populaire érythréenne contemporaine.',
       NULL, NULL,
       '/uploads/opportunite-afrique/photos/8eaf609e-3477-561c-af15-caf0448b351c.jpg', 'Photo : Shanetino · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Helen_Meles.jpg', 'https://fr.wikipedia.org/wiki/Helen_Meles', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ER' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ER' LIMIT 1) AND x.nom_complet = 'Helen Meles' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ER' LIMIT 1), 'Zersenay Tadese', 'sportif', 'Coureur de fond né en 1982, il offre à l''Érythrée sa première médaille olympique avec le bronze du 10 000 mètres à Athènes en 2004. Quintuple champion du monde de semi-marathon, record de titres, il a détenu le record du monde de la distance de 2010 à 2018.',
       1982, NULL,
       '/uploads/opportunite-afrique/photos/2b5974d1-00fd-54be-bf5e-bd69621ce843.jpg', 'Photo : Bob Ramsak · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Zersenay_Tadese_at_the_2012_World_Half_Marathon_Championships_in_Kavarna,_Bulgaria.jpg', 'https://fr.wikipedia.org/wiki/Zersenay_Tadesse', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ER' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ER' LIMIT 1) AND x.nom_complet = 'Zersenay Tadese' AND x.deleted_at IS NULL);

-- ── ET ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ET' LIMIT 1), 'Stèles d''Axoum', 'Champ de stèles monumentales taillées d''un seul bloc de granit, héritage du royaume d''Aksoum qui dominait le commerce de la mer Rouge aux premiers siècles de notre ère. Certaines imitent des tours à plusieurs étages, avec portes et fenêtres sculptées. Le site est inscrit au patrimoine mondial de l''UNESCO depuis 1980.', 'Axoum',
       14.1322, 38.7197,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/de8b9d37-2cee-5e95-a690-08e81dd076cb.jpg', 'Photo : A. Davey from Where I Live Now: Pacific Northwest · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:Stelae_Field_in_Axum,_Ethiopia_(2830293765).jpg', 'https://fr.wikipedia.org/wiki/Axoum'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ET' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ET' LIMIT 1) AND x.nom = 'Stèles d''Axoum' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ET' LIMIT 1), 'Monts Simien', 'Massif aux falaises vertigineuses et aux plateaux entaillés par l''érosion, où culmine le Ras Dashen à plus de 4 500 mètres. Le parc national abrite des espèces qu''on ne voit presque nulle part ailleurs, comme le gélada, le bouquetin d''Abyssinie et le loup d''Éthiopie. Il est inscrit au patrimoine mondial de l''UNESCO depuis 1978.', 'Debark',
       13.1833, 38.0667,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/1bd7f2ec-7ba1-5b41-ba98-dbbc54f33f2d.jpg', 'Photo : Ondřej Žváček · CC BY 2.5', 'https://commons.wikimedia.org/wiki/File:Simiensk%C3%A9_hory.jpg', 'https://fr.wikipedia.org/wiki/Parc_national_du_Simien'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ET' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ET' LIMIT 1) AND x.nom = 'Monts Simien' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ET' LIMIT 1), 'Injera', 'Éthiopie et Érythrée, ainsi que les diasporas de la Corne de l''Afrique', 'Grande galette spongieuse au goût légèrement acidulé, l''injera sert à la fois de pain, d''assiette et de couvert. On la prépare traditionnellement avec le teff, une céréale minuscule domestiquée sur les hauts plateaux éthiopiens, dont la pâte fermente plusieurs jours avant la cuisson.',
       ARRAY['500 g de farine de teff', '75 cl d''eau tiède', '1 pincée de sel', 'Un peu d''huile pour la poêle', '2 cuillères à soupe de levain d''une fournée précédente (facultatif)', 'Ragoûts (wat) et légumes pour garnir']::text[],
       ARRAY['Mélanger la farine de teff et l''eau (et le levain) pour obtenir une pâte lisse et assez liquide.', 'Couvrir d''un linge et laisser fermenter 2 à 3 jours à température ambiante, jusqu''à l''apparition de bulles et d''une odeur aigrelette.', 'Retirer l''eau remontée en surface, saler, puis détendre la pâte avec un peu d''eau pour qu''elle ait la consistance d''une pâte à crêpes.', 'Chauffer une grande poêle légèrement huilée et y verser la pâte en spirale, du bord vers le centre.', 'Laisser cuire sans retourner, à couvert, jusqu''à ce que la surface se couvre de petits trous et se dessèche.', 'Faire glisser la galette sur un linge, laisser refroidir, puis garnir de ragoûts.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/2c4a4003-b1eb-57a1-8919-9ca48eb0b3d6.jpg']::text[], 'Photo : Artem.G · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Injera_with_eight_kinds_of_stew.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ET' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ET' LIMIT 1) AND x.titre = 'Injera' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ET' LIMIT 1), 'Abebe Bikila', 'sportif', 'Marathonien né en 1932, il remporte le marathon des Jeux olympiques de Rome en 1960 en courant pieds nus, devenant le premier Africain noir champion olympique. Il conserve son titre à Tokyo en 1964. Paralysé après un accident de voiture en 1969, il meurt en 1973 à seulement 41 ans.',
       1932, 1973,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Abebe_Bikila', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ET' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ET' LIMIT 1) AND x.nom_complet = 'Abebe Bikila' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ET' LIMIT 1), 'Emahoy Tsegué-Maryam Guèbrou', 'artiste_musicien', 'Pianiste et compositrice née en 1923 à Addis-Abeba, formée en Europe, elle devient religieuse orthodoxe et prend le titre d''Emahoy. Ses pièces pour piano, entre musique classique et mélodies éthiopiennes, ont été redécouvertes dans le monde entier grâce à la série de disques Éthiopiques. Elle meurt à Jérusalem en 2023.',
       1923, 2023,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Emahoy_Tsegu%C3%A9-Maryam_Gu%C3%A8brou', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ET' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ET' LIMIT 1) AND x.nom_complet = 'Emahoy Tsegué-Maryam Guèbrou' AND x.deleted_at IS NULL);

-- ── KE ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KE' LIMIT 1), 'Fort Jésus', 'Forteresse bâtie par les Portugais entre 1593 et 1596 pour garder l''entrée du port de Mombasa. Son plan, vu du ciel, évoque une silhouette humaine. Disputée pendant des siècles entre Portugais, Omanais et Britanniques, elle abrite aujourd''hui un musée et figure au patrimoine mondial de l''UNESCO depuis 2011.', 'Mombasa',
       -4.0712, 39.6821,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/bba5c3d5-c97a-56ef-a51b-fdf3f0c1a9aa.jpg', 'Photo : Mutisya Maingi · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Fort_Jesus_Mombasa.jpg', 'https://fr.wikipedia.org/wiki/Fort_Jesus'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KE' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KE' LIMIT 1) AND x.nom = 'Fort Jésus' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KE' LIMIT 1), 'Réserve nationale du Masai Mara', 'Vaste savane prolongeant au nord l''écosystème du Serengeti, sur les terres des Maasaï. Chaque année, de juillet à octobre, plus d''un million de gnous, accompagnés de zèbres et de gazelles, y franchissent la rivière Mara sous l''œil des crocodiles. Lions, guépards et léopards y sont observés en grand nombre.', 'Narok',
       -1.49, 35.14,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/7c26a45c-76b9-595a-aee6-52d762c5dee1.jpg', 'Photo : Volodymyr Burdiak · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Three_zebras_in_Masai_Mara_National_Park,_Kenya.jpg', 'https://fr.wikipedia.org/wiki/R%C3%A9serve_nationale_du_Masai_Mara'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KE' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KE' LIMIT 1) AND x.nom = 'Réserve nationale du Masai Mara' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KE' LIMIT 1), 'Githeri', 'Kenya, surtout chez les Kikuyu, les Meru, les Embu et les Kamba du centre et de l''est du pays', 'Mélange de grains de maïs et de haricots cuits ensemble, le githeri est l''un des plats les plus ancrés dans les campagnes kényanes. Simple et nourrissant, il est servi dans les familles comme dans les cantines scolaires, et se décline en versions plus riches avec pommes de terre, légumes verts ou viande.',
       ARRAY['300 g de grains de maïs secs', '300 g de haricots rouges secs', '2 oignons émincés', '3 tomates en dés', '2 pommes de terre en cubes (facultatif)', '1 poignée de chou frisé ou d''épinards hachés', '2 cuillères à soupe d''huile', '1 cuillère à café de curry (facultatif)', 'Sel']::text[],
       ARRAY['Faire tremper le maïs et les haricots toute une nuit dans de l''eau froide.', 'Les égoutter, les couvrir d''eau fraîche et les cuire ensemble 1 h 30 à 2 heures, jusqu''à ce qu''ils soient tendres.', 'Dans une cocotte, faire dorer les oignons dans l''huile, puis ajouter les tomates et le curry.', 'Ajouter les pommes de terre, un peu d''eau, et laisser cuire 10 minutes.', 'Incorporer le maïs et les haricots égouttés, puis les légumes verts, saler et mijoter 10 minutes.', 'Servir chaud, seul ou avec un avocat.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/d95f5c53-bd8b-591b-9dd1-69873cd23bc9.jpg']::text[], 'Photo : Mukuba · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Githeri.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KE' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KE' LIMIT 1) AND x.titre = 'Githeri' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KE' LIMIT 1), 'Wangari Maathai', 'scientifique', 'Biologiste née en 1940, première femme d''Afrique de l''Est et centrale à obtenir un doctorat, elle fonde en 1977 le Mouvement de la ceinture verte, qui fait planter des dizaines de millions d''arbres par des femmes rurales. En 2004, elle devient la première Africaine lauréate du prix Nobel de la paix. Elle meurt en 2011.',
       1940, 2011,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Wangari_Muta_Maathai', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KE' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KE' LIMIT 1) AND x.nom_complet = 'Wangari Maathai' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KE' LIMIT 1), 'Ngũgĩ wa Thiong''o', 'artiste_autre', 'Romancier et dramaturge né en 1938, auteur de « Weep Not, Child » et de « The River Between ». Emprisonné sans procès en 1977 pour une pièce jouée en kikuyu, il décide ensuite d''écrire dans sa langue maternelle et défend les langues africaines dans son essai « Décoloniser l''esprit ». Il meurt en 2025.',
       1938, 2025,
       '/uploads/opportunite-afrique/photos/d7c001ee-6188-5f61-b829-ead8d4f714f5.jpg', 'Photo : Library of Congress Life · CC0', 'https://commons.wikimedia.org/wiki/File:Ng%C5%A9g%C4%A9_wa_Thiong%27o_2019_(48139052733).jpg', 'https://fr.wikipedia.org/wiki/Ngugi_wa_Thiong%27o', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KE' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KE' LIMIT 1) AND x.nom_complet = 'Ngũgĩ wa Thiong''o' AND x.deleted_at IS NULL);

-- ── KM ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KM' LIMIT 1), 'Karthala', 'Volcan bouclier de 2 361 mètres qui domine la Grande Comore et forme le point culminant de l''archipel. C''est l''un des volcans les plus actifs de l''océan Indien : une vingtaine d''éruptions ont été recensées aux XIXᵉ et XXᵉ siècles, dont certaines coulées ont atteint la mer. Son sommet abrite une immense caldeira.', 'Moroni',
       -11.7603, 43.3531,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/e8902e19-ce6b-5d66-b359-fe44e193c8d5.jpg', 'Photo : alKomor.com · CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:Karthala_volcano-Comoros.jpg', 'https://fr.wikipedia.org/wiki/Karthala'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KM' LIMIT 1) AND x.nom = 'Karthala' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KM' LIMIT 1), 'Ancienne mosquée du Vendredi', 'Mosquée blanche bâtie au bord du vieux port de Moroni, dont les origines remontent au XVᵉ siècle ; son minaret et ses arcades à deux niveaux ont été ajoutés bien plus tard. Elle se dresse face à l''océan, à l''entrée de la médina, et reste l''un des monuments les plus photographiés de la capitale.', 'Moroni',
       -11.7006, 43.256,
       'emblematique', 'mosquee', '/uploads/opportunite-afrique/photos/97f6312e-e830-5ced-ae54-93c33396cc2d.jpg', 'Photo : David Stanley from Nanaimo, Canada · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:Ancienne_Mosquee_du_Vendredi_(10886895544).jpg', 'https://fr.wikipedia.org/wiki/Moroni'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KM' LIMIT 1) AND x.nom = 'Ancienne mosquée du Vendredi' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KM' LIMIT 1), 'Mataba', 'Archipel des Comores, y compris Mayotte', 'Le mataba est un plat de feuilles de manioc pilées longuement puis mijotées dans du lait de coco. Plat du quotidien comme des grandes occasions, il accompagne souvent du poisson, du poulet ou de la viande séchée, et se sert avec des bananes vertes, du fruit à pain ou du manioc bouillis.',
       ARRAY['1 kg de jeunes feuilles de manioc', '80 cl de lait de coco', '2 oignons', '3 gousses d''ail', '1 piment (facultatif)', '300 g de poisson fumé ou de morue dessalée', 'Sel', '1 litre d''eau']::text[],
       ARRAY['Laver les feuilles de manioc et retirer les tiges dures.', 'Les piler au mortier avec l''ail et le piment jusqu''à obtenir une purée fine.', 'Cuire la purée dans l''eau à feu moyen pendant au moins une heure, en remuant de temps en temps.', 'Ajouter les oignons hachés et le poisson émietté, puis la moitié du lait de coco.', 'Laisser mijoter 30 minutes, verser le reste du lait de coco, saler et réduire jusqu''à une texture crémeuse.', 'Servir avec des bananes vertes ou du manioc bouillis.']::text[],
       '{}'::text[], NULL, NULL, auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KM' LIMIT 1) AND x.titre = 'Mataba' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KM' LIMIT 1), 'Mohamed Toihiri', 'artiste_autre', 'Écrivain né en 1955 à Mitsoudjé, en Grande Comore, il est considéré comme le premier romancier comorien publié, avec « La République des imberbes » en 1985. Enseignant de lettres, il a ensuite représenté l''Union des Comores aux Nations unies de 2007 à 2012.',
       1955, NULL,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Mohamed_Toihiri', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KM' LIMIT 1) AND x.nom_complet = 'Mohamed Toihiri' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KM' LIMIT 1), 'Salim Hatubou', 'artiste_autre', 'Conteur et écrivain né en 1972 à Hahaya, en Grande Comore, et installé à Marseille. Auteur d''une quarantaine de livres, contes, romans et albums pour la jeunesse, il a fait connaître les récits de l''archipel au public francophone. Il meurt prématurément à Marseille en 2015.',
       1972, 2015,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Salim_Hatubou', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'KM' LIMIT 1) AND x.nom_complet = 'Salim Hatubou' AND x.deleted_at IS NULL);

-- ── MG ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MG' LIMIT 1), 'Allée des baobabs', 'Une vingtaine de baobabs géants de l''espèce Adansonia grandidieri, hauts de près de 30 mètres et vieux de plusieurs siècles, alignés le long d''une piste de terre de la région du Menabe. Vestiges d''une ancienne forêt, ils offrent au coucher du soleil l''un des paysages les plus célèbres de l''île.', 'Morondava',
       -20.2508, 44.4183,
       'emblematique', 'site_naturel', '/uploads/opportunite-afrique/photos/c6ae61ef-3016-5ab0-bdbc-2f9ea928f1e2.jpg', 'Photo : Cactus0625 · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:All%C3%A9e_des_baobabs_Morondava_Madagascar.jpg', 'https://fr.wikipedia.org/wiki/All%C3%A9e_des_baobabs'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MG' LIMIT 1) AND x.nom = 'Allée des baobabs' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MG' LIMIT 1), 'Tsingy de Bemaraha', 'Forêt minérale d''aiguilles calcaires acérées, sculptées par la pluie dans un ancien plateau de corail : « tsingy » signifie à peu près « là où l''on ne peut marcher pieds nus ». Ponts suspendus et canyons y abritent des lémuriens et de nombreuses espèces endémiques. Le site est inscrit au patrimoine mondial de l''UNESCO depuis 1990.', 'Antsalova',
       -18.9006, 44.814,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/0a35547c-62a1-5ebc-a399-ee4895ffa099.jpg', 'Photo : Cactus0625 · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Relief_karstique,_Tsingy_de_Bemaraha,_Madagascar.jpg', 'https://fr.wikipedia.org/wiki/Parc_national_du_Tsingy_de_Bemaraha'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MG' LIMIT 1) AND x.nom = 'Tsingy de Bemaraha' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MG' LIMIT 1), 'Romazava', 'Madagascar, en particulier les Hautes Terres', 'Le romazava est souvent présenté comme le plat national malgache. Ce bouillon de viande de zébu et de brèdes se distingue par les brèdes mafane, dont les fleurs donnent une sensation de picotement dans la bouche. Il se sert, comme presque tout repas malgache, avec une généreuse portion de riz.',
       ARRAY['600 g de viande de zébu (ou de bœuf) en morceaux', '300 g de brèdes mafane (cresson de Para)', '200 g de brèdes morelle ou d''épinards', '2 tomates', '1 oignon', '2 gousses d''ail', '1 morceau de gingembre', '2 cuillères à soupe d''huile', 'Sel et 1 litre d''eau', 'Riz blanc pour servir']::text[],
       ARRAY['Faire dorer la viande dans l''huile au fond d''une marmite.', 'Ajouter l''oignon, l''ail et le gingembre écrasés, puis les tomates coupées.', 'Couvrir d''eau, saler et laisser mijoter environ une heure jusqu''à ce que la viande soit tendre.', 'Laver et hacher grossièrement les brèdes.', 'Les ajouter dans le bouillon et cuire encore 10 à 15 minutes.', 'Servir le bouillon et la viande à côté d''un grand bol de riz.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/26c4dee0-db53-5967-bc54-28aac16d8cd9.jpg']::text[], 'Photo : Z thomas · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Madagaskar_stew_2019-10-01.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MG' LIMIT 1) AND x.titre = 'Romazava' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MG' LIMIT 1), 'Jean-Joseph Rabearivelo', 'artiste_autre', 'Poète né à Antananarivo au début du XXᵉ siècle (1901 ou 1903 selon les sources), il est considéré comme le premier grand écrivain malgache de langue française. Autodidacte, il publie notamment « Presque-songes » et « Traduit de la nuit ». Il met fin à ses jours en 1937, à Antananarivo.',
       1901, 1937,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Jean-Joseph_Rabearivelo', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MG' LIMIT 1) AND x.nom_complet = 'Jean-Joseph Rabearivelo' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MG' LIMIT 1), 'Ranavalona III', 'politique', 'Dernière souveraine du royaume de Madagascar, née en 1861 et couronnée en 1883. Elle règne pendant la conquête française et voit l''île devenir colonie en 1896. Déposée et exilée l''année suivante, d''abord à La Réunion puis à Alger, elle y meurt en 1917 ; ses restes reviennent à Madagascar en 1938.',
       1861, 1917,
       '/uploads/opportunite-afrique/photos/86796fa3-f489-5db9-850e-82fb9c7e4f5e.jpg', 'Photo : J. Geiser. Algier phot. · Domaine public', 'https://commons.wikimedia.org/wiki/File:Ranavalona.jpg', 'https://fr.wikipedia.org/wiki/Ranavalona_III', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MG' LIMIT 1) AND x.nom_complet = 'Ranavalona III' AND x.deleted_at IS NULL);

-- ── MU ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MU' LIMIT 1), 'Le Morne Brabant', 'Montagne de basalte de plus de 500 mètres qui s''avance dans le lagon au sud-ouest de l''île. Ses grottes et ses pentes escarpées ont servi de refuge aux esclaves en fuite, les marrons, au XVIIIᵉ et au début du XIXᵉ siècle. Ce symbole de la lutte pour la liberté est inscrit au patrimoine mondial de l''UNESCO depuis 2008.', 'Le Morne',
       -20.4606, 57.3136,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/3ff7e5a9-3bd8-5e7d-bd08-80fda7dff7dc.jpg', 'Photo : Benoît Prieur · CC0', 'https://commons.wikimedia.org/wiki/File:Le_Morne_Brabant_depuis_l%27oc%C3%A9an.jpg', 'https://fr.wikipedia.org/wiki/Morne_Brabant'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MU' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MU' LIMIT 1) AND x.nom = 'Le Morne Brabant' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MU' LIMIT 1), 'Cascade de Chamarel', 'Chute d''eau d''environ cent mètres qui plonge d''une falaise basaltique dans un bassin cerné de forêt, au cœur des hauteurs du district de Rivière Noire. Elle se trouve à proximité de la Terre des Sept Couleurs, des dunes de cendres volcaniques aux teintes changeantes, et compte parmi les paysages les plus visités de l''île.', 'Chamarel',
       -20.425, 57.3911,
       'emblematique', 'mer_riviere', '/uploads/opportunite-afrique/photos/f99c49b3-4bc5-5261-a937-2633eb08c78f.jpg', 'Photo : Hansueli Krapf · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:2006-10-02_Chamarel_Waterfalls.jpg', 'https://fr.wikipedia.org/wiki/Cascade_de_Chamarel'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MU' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MU' LIMIT 1) AND x.nom = 'Cascade de Chamarel' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MU' LIMIT 1), 'Dholl puri', 'Maurice, ainsi que La Réunion et les communautés mauriciennes à l''étranger', 'Arrivée avec les travailleurs engagés venus d''Inde au XIXᵉ siècle, la galette fourrée aux pois cassés est devenue le casse-croûte le plus populaire de l''île. Vendue à chaque coin de rue, elle se plie autour d''un cari de haricots, d''un rougail de tomates et d''achards de légumes.',
       ARRAY['250 g de pois cassés jaunes', '500 g de farine', '1 cuillère à café de curcuma', '1 cuillère à café de cumin moulu', '2 cuillères à soupe d''huile, plus un peu pour la cuisson', 'Environ 25 cl d''eau', 'Sel', 'Cari de gros pois, rougail de tomates et achards pour garnir']::text[],
       ARRAY['Cuire les pois cassés à l''eau avec le curcuma jusqu''à ce qu''ils soient tendres mais encore entiers, puis bien les égoutter.', 'Les mixer finement avec le cumin et le sel pour obtenir une poudre sèche.', 'Pétrir la farine avec l''huile, une pincée de sel et l''eau jusqu''à obtenir une pâte souple, puis la laisser reposer 30 minutes.', 'Former des boules, creuser chacune, la garnir d''une cuillerée de pois et la refermer.', 'Étaler délicatement chaque boule en galette fine.', 'Cuire les galettes sur une plaque chaude légèrement huilée, une minute de chaque côté.', 'Servir chaud, garni de cari, de rougail et d''achards, puis rouler la galette.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/6a011e13-326e-578c-ac8e-c5acb0b6882c.jpg']::text[], 'Photo : Yoann74 · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Dholl_puri.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MU' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MU' LIMIT 1) AND x.titre = 'Dholl puri' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MU' LIMIT 1), 'Ananda Devi', 'artiste_autre', 'Romancière née en 1957 à Trois-Boutiques, dans le district de Grand Port, et docteure en anthropologie. Autrice d''une œuvre en français traversée par la violence faite aux femmes et la pluralité de l''île, dont « Ève de ses décombres », elle a reçu le prix Neustadt, l''une des plus hautes distinctions littéraires internationales.',
       1957, NULL,
       '/uploads/opportunite-afrique/photos/aaa574d6-f6aa-5717-a111-661c7296ee85.jpg', 'Photo : Center for the Study of Europe Boston University · CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:Photo_of_Mauritian_Writer_Ananda_Devi_(cropped).jpg', 'https://fr.wikipedia.org/wiki/Ananda_Devi', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MU' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MU' LIMIT 1) AND x.nom_complet = 'Ananda Devi' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MU' LIMIT 1), 'Seewoosagur Ramgoolam', 'politique', 'Médecin né en 1900, formé à Londres, il prend la tête du Parti travailliste et mène les négociations qui conduisent Maurice à l''indépendance en 1968. Surnommé le « père de la nation », il est Premier ministre jusqu''en 1982, puis gouverneur général. Il meurt en 1985.',
       1900, 1985,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Seewoosagur_Ramgoolam', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MU' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MU' LIMIT 1) AND x.nom_complet = 'Seewoosagur Ramgoolam' AND x.deleted_at IS NULL);

-- ── RW ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'RW' LIMIT 1), 'Parc national des Volcans', 'Chaîne de volcans des Virunga couverte de forêts de bambous et de végétation d''altitude, au nord-ouest du pays. Le parc protège une partie des derniers gorilles des montagnes ; la primatologue Dian Fossey y a mené ses recherches depuis le centre de Karisoke, fondé en 1967. Le suivi des groupes habitués est encadré par des pisteurs.', 'Musanze',
       -1.4675, 29.4925,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/5297840d-1890-57b2-b3c7-048bc291072b.jpg', 'Photo : Dave Proffer · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:Parc_National_Des_Volcans_-_Flickr_-_Dave_Proffer_(4).jpg', 'https://fr.wikipedia.org/wiki/Parc_national_des_Volcans'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'RW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'RW' LIMIT 1) AND x.nom = 'Parc national des Volcans' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'RW' LIMIT 1), 'Forêt de Nyungwe', 'Forêt tropicale de montagne parmi les mieux préservées d''Afrique, protégée en parc national depuis 2004 sur près de mille kilomètres carrés. Elle s''étend sur la ligne de partage des eaux entre le bassin du Congo et celui du Nil, dont l''une des sources la traverse. Chimpanzés, colobes et une passerelle suspendue au-dessus de la canopée y attirent les visiteurs.', 'Kamembe',
       -2.48, 29.2,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/4dbfed5e-beda-5aeb-b4b7-e2700b399d12.jpg', 'Photo : Brian Harries · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:Nyungwe_Forest_NP_20150928-DSCF4880.jpg', 'https://fr.wikipedia.org/wiki/Parc_national_de_Nyungwe'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'RW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'RW' LIMIT 1) AND x.nom = 'Forêt de Nyungwe' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'RW' LIMIT 1), 'Igisafuria', 'Tout le Rwanda, plat des repas de fête et des restaurants de Kigali', 'Son nom désigne la marmite dans laquelle il mijote et dans laquelle on le sert. Viande de chèvre ou poulet, bananes plantains et légumes cuisent ensemble à l''étouffée, si bien que chacun se sert directement au pot, au centre de la table.',
       ARRAY['1 kg de poulet ou de chèvre en morceaux', '6 bananes plantains vertes', '3 tomates', '2 oignons', '1 poivron vert', '2 carottes', '2 cuillères à soupe d''huile', '1 cube de bouillon, sel, poivre', '1 piment (facultatif)']::text[],
       ARRAY['Faire dorer la viande salée et poivrée dans l''huile, au fond d''une grande marmite.', 'Ajouter les oignons émincés et les tomates coupées, laisser fondre dix minutes.', 'Éplucher les plantains, les couper en tronçons et les disposer sur la viande avec les carottes et le poivron.', 'Mouiller d''un demi-litre d''eau avec le bouillon, couvrir hermétiquement.', 'Laisser mijoter quarante-cinq minutes à feu doux sans remuer, jusqu''à ce que les plantains soient fondants.', 'Servir dans la marmite, au centre de la table.']::text[],
       '{}'::text[], NULL, NULL, auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'RW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'RW' LIMIT 1) AND x.titre = 'Igisafuria' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'RW' LIMIT 1), 'Scholastique Mukasonga', 'artiste_autre', 'Écrivaine née en 1956 dans la province de Gikongoro, déplacée enfant avec sa famille tutsi vers le Bugesera puis exilée. Installée en France, elle consacre ses livres à la mémoire des siens, presque tous tués lors du génocide de 1994, et reçoit le prix Renaudot en 2012 pour « Notre-Dame du Nil ».',
       1956, NULL,
       '/uploads/opportunite-afrique/photos/d18a5bdb-5a5b-5f0d-b9e5-698167045d8b.jpg', 'Photo : Thibaut De Corday · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Mukasunga-e143041301148.jpg', 'https://fr.wikipedia.org/wiki/Scholastique_Mukasonga', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'RW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'RW' LIMIT 1) AND x.nom_complet = 'Scholastique Mukasonga' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'RW' LIMIT 1), 'Cécile Kayirebwa', 'artiste_musicien', 'Chanteuse et compositrice née en 1946 à Kigali, elle puise dans les chants et les danses traditionnels rwandais. Établie en Belgique, où elle élève sa famille, elle mène une carrière internationale et devient l''une des voix les plus aimées du Rwanda, à qui elle consacre l''essentiel de son répertoire.',
       1946, NULL,
       '/uploads/opportunite-afrique/photos/67fbad17-546c-5065-81be-ca7d0c66231b.jpg', 'Photo : Cnyirahabihirwe123 · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Cecile_Kayirebwa.jpg', 'https://fr.wikipedia.org/wiki/C%C3%A9cile_Kayirebwa', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'RW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'RW' LIMIT 1) AND x.nom_complet = 'Cécile Kayirebwa' AND x.deleted_at IS NULL);

-- ── SC ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SC' LIMIT 1), 'Anse Source d''Argent', 'Plage de sable blanc ponctuée d''énormes blocs de granit rose sculptés par l''érosion, au bord d''un lagon peu profond protégé par la barrière de corail. Située sur l''île de La Digue, accessible à travers une ancienne plantation de cocotiers et de vanille, elle passe pour l''une des plus photographiées au monde.', 'La Digue',
       -4.3716, 55.8272,
       'emblematique', 'plage', '/uploads/opportunite-afrique/photos/9ae174c8-f6c4-5253-a174-6933987a2ef4.jpg', 'Photo : NorbertNagel · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Anse_Source_d%27Argent_-_La_Digue_-_Seychelles_-_03.jpg', 'https://fr.wikipedia.org/wiki/Anse_Source_d%27argent'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SC' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SC' LIMIT 1) AND x.nom = 'Anse Source d''Argent' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SC' LIMIT 1), 'Vallée de Mai', 'Forêt de palmiers restée presque intacte sur l''île de Praslin, célèbre pour le coco de mer, dont la graine est la plus lourde du règne végétal. Elle abrite aussi le perroquet noir, oiseau qui ne vit qu''ici. Pour cette faune et cette flore exceptionnelles, la réserve est inscrite au patrimoine mondial de l''UNESCO depuis 1983.', 'Praslin',
       -4.3292, 55.7375,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/378db269-8553-5d8e-96c9-f37555b914f2.jpg', 'Photo : Auteur inconnu · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Valle%C3%A9_de_mai2.jpg', 'https://fr.wikipedia.org/wiki/Vall%C3%A9e_de_Mai'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SC' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SC' LIMIT 1) AND x.nom = 'Vallée de Mai' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SC' LIMIT 1), 'Chutney de requin (satini reken)', 'Seychelles', 'Préparation typique de la cuisine créole seychelloise, où le poisson tient une place centrale. La chair de requin bouillie est émiettée puis relevée de bilimbi, un petit fruit très acide, de citron vert et de curcuma. On la sert en accompagnement du riz, avec des lentilles et d''autres caris.',
       ARRAY['1 kg de requin (ou d''un autre poisson ferme) sans peau', '2 oignons finement hachés', '4 bilimbis (ou le jus de 2 citrons verts supplémentaires)', 'Le jus de 2 citrons verts', '1 cuillère à café de curcuma', '1 piment haché', '3 cuillères à soupe d''huile', 'Sel et poivre']::text[],
       ARRAY['Pocher le poisson dans de l''eau salée 10 minutes, puis l''égoutter.', 'Retirer les arêtes et écraser finement la chair à la fourchette.', 'Arroser la chair du jus de bilimbi et de citron vert, puis bien presser pour retirer l''excès de liquide.', 'Faire revenir les oignons dans l''huile jusqu''à ce qu''ils soient dorés, avec le curcuma et le piment.', 'Ajouter le poisson, saler, poivrer et mélanger à feu doux quelques minutes.', 'Servir tiède ou froid avec du riz et des lentilles.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/aee76c87-fd18-5c7f-ae59-335f533f2b29.jpg']::text[], 'Photo : Ian Taylor · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:SeychellesSharkChutney.JPG', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SC' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SC' LIMIT 1) AND x.titre = 'Chutney de requin (satini reken)' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SC' LIMIT 1), 'Antoine Abel', 'artiste_autre', 'Écrivain et poète né en 1934 et mort en 2004 à Anse Boileau, sur l''île de Mahé. Instituteur de formation, il est le premier auteur seychellois à être publié en France. Ses poèmes, contes et nouvelles, écrits en français et en créole, font de lui le père de la littérature seychelloise moderne.',
       1934, 2004,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Antoine_Abel', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SC' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SC' LIMIT 1) AND x.nom_complet = 'Antoine Abel' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SC' LIMIT 1), 'James Mancham', 'politique', 'Avocat né en 1939, fondateur du Parti démocratique seychellois, il devient le premier président de la République lors de l''indépendance en 1976. Renversé l''année suivante par un coup d''État pendant un voyage à Londres, il vit en exil avant de revenir en 1992 et de se consacrer à la réconciliation nationale. Il meurt en 2017.',
       1939, 2017,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/James_Mancham', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SC' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SC' LIMIT 1) AND x.nom_complet = 'James Mancham' AND x.deleted_at IS NULL);

-- ── SO ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SO' LIMIT 1), 'Laas Geel', 'Ensemble d''abris sous roche situé non loin d''Hargeisa, dans le nord du pays, dont les parois sont couvertes de peintures rupestres aux couleurs encore vives. Âgées d''environ 4 500 à 5 500 ans, elles représentent surtout des bovins parés et leurs gardiens, et comptent parmi les plus anciennes images d''élevage de la Corne de l''Afrique.', 'Hargeisa',
       9.7803, 44.4433,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/dc001cdc-8f05-5cef-87d3-14ab6e6f989b.jpg', 'Photo : Theodor Hoffsten · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Laas_Geel_rock_paintings.JPG', 'https://fr.wikipedia.org/wiki/Laas_Geel'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SO' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SO' LIMIT 1) AND x.nom = 'Laas Geel' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SO' LIMIT 1), 'Plage du Lido', 'Longue plage de sable clair au nord du centre de Mogadiscio, dont le nom vient du mot italien qui désigne une plage. Après des années de guerre, elle est redevenue le lieu de détente favori des habitants : familles et jeunes s''y retrouvent le vendredi et les jours de fête, entre baignade, football et restaurants de poisson alignés face à l''océan Indien.', 'Mogadiscio',
       2.0607, 45.3507,
       'emblematique', 'plage', '/uploads/opportunite-afrique/photos/41fd4c42-5c20-51db-8a3c-8a08ae56201e.jpg', 'Photo : Uncannystranger · CC0', 'https://commons.wikimedia.org/wiki/File:Liido_Beach.jpg', 'https://en.wikipedia.org/wiki/Lido_Beach,_Mogadishu'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SO' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SO' LIMIT 1) AND x.nom = 'Plage du Lido' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SO' LIMIT 1), 'Bariis iskukaris', 'Somalie, Djibouti, Somaliland et diaspora somalie', 'Son nom signifie « riz cuit tout ensemble » : le riz finit sa cuisson dans la sauce de la viande. Parfumé au xawaash, le mélange d''épices somali, il est servi lors des repas de famille et des fêtes, souvent avec une banane, des raisins secs et une sauce pimentée.',
       ARRAY['500 g de riz basmati', '600 g d''agneau ou de chevreau en morceaux', '2 oignons', '2 tomates', '3 gousses d''ail', '1 cuillère à soupe de xawaash (cumin, coriandre, cardamome, cannelle, clou de girofle, poivre)', '1 poivron vert', 'Une poignée de raisins secs', '3 cuillères à soupe d''huile', 'Sel et 1 litre d''eau']::text[],
       ARRAY['Faire tremper le riz 30 minutes.', 'Dorer la viande dans l''huile avec les oignons émincés et l''ail.', 'Ajouter les tomates, le poivron et le xawaash, couvrir d''eau, saler et mijoter 45 minutes.', 'Ajouter le riz égoutté et compléter le liquide pour qu''il le recouvre juste.', 'Couvrir et cuire 20 minutes à feu très doux.', 'Parsemer de raisins secs revenus dans un peu d''huile et servir avec une banane.']::text[],
       '{}'::text[], NULL, NULL, auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SO' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SO' LIMIT 1) AND x.titre = 'Bariis iskukaris' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SO' LIMIT 1), 'Iman', 'artiste_autre', 'Née en 1955 à Mogadiscio, elle débute comme mannequin en 1975 et devient l''une des égéries les plus célèbres de la mode, muse de Versace, Mugler et Yves Saint Laurent. Elle fonde ensuite sa propre marque de cosmétiques et s''engage dans des œuvres humanitaires. Elle a été l''épouse de David Bowie.',
       1955, NULL,
       '/uploads/opportunite-afrique/photos/9295e42e-2f4e-5e3b-bb1a-349563df8538.jpg', 'Photo : David Shankbone · CC BY 3.0', 'https://commons.wikimedia.org/wiki/File:Iman_at_the_2009_Tribeca_Film_Festival.jpg', 'https://fr.wikipedia.org/wiki/Iman_(mannequin)', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SO' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SO' LIMIT 1) AND x.nom_complet = 'Iman' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SO' LIMIT 1), 'Nuruddin Farah', 'artiste_autre', 'Romancier né en 1945 à Baidoa, il publie en 1970 « From a Crooked Rib », souvent cité comme une pierre angulaire de la littérature est-africaine moderne. Exilé depuis les années 1970, il a enseigné sur plusieurs continents et reçu en 1998 le prix international Neustadt de littérature.',
       1945, NULL,
       '/uploads/opportunite-afrique/photos/087bc067-1a9e-5ddc-9966-ef460000170e.jpg', 'Photo : Simon Fraser University Public Affairs and Media Relations · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:3Nuruddin_Farah.jpg', 'https://fr.wikipedia.org/wiki/Nuruddin_Farah', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SO' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SO' LIMIT 1) AND x.nom_complet = 'Nuruddin Farah' AND x.deleted_at IS NULL);

-- ── SS ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SS' LIMIT 1), 'Sudd', 'Immense marais formé par le Nil Blanc dans le centre du pays, l''une des plus grandes zones humides du monde. Ses îles flottantes de papyrus et de végétation ont longtemps barré la navigation sur le Nil : son nom arabe signifie « barrière ». Les pêcheurs et les éleveurs nuer et dinka y vivent au rythme des crues.', 'Bor',
       8.0, 31.0,
       'emblematique', 'mer_riviere', '/uploads/opportunite-afrique/photos/072ed935-d3a7-502d-93a2-5a18517916ba.jpg', 'Photo : Water, food and livelihoods in River Basins, Photographer: Karen Conniff · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:Fishing_in_Sudd_wetland_-_by_CPWF_Basin_Focal_Project.jpg', 'https://fr.wikipedia.org/wiki/Sudd'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SS' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SS' LIMIT 1) AND x.nom = 'Sudd' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SS' LIMIT 1), 'Parc national de Nimule', 'Parc créé en 1954 sur environ 410 kilomètres carrés, le long de la frontière ougandaise, là où le Nil Blanc entre dans le pays entre des collines boisées. Ses rapides et ses rives abritent hippopotames, éléphants et de nombreux oiseaux, à quelques kilomètres seulement de la ville de Nimule.', 'Nimule',
       3.7026, 31.9476,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/605d71ae-01e7-5fd7-8b3b-5fb1358438da.jpg', 'Photo : Bior ajang · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:The_view_of_River_Nile_from_REI_residential_areas_in_nimule_Game_Park.jpg', 'https://fr.wikipedia.org/wiki/Parc_national_de_Nimule'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SS' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SS' LIMIT 1) AND x.nom = 'Parc national de Nimule' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SS' LIMIT 1), 'Kajaik', 'Soudan du Sud, surtout les régions du Nil et du Sudd où l''on pêche', 'Ragoût de poisson séché ou fumé, cuit longuement avec des oignons, des tomates et de la pâte d''arachide. Le séchage permet de conserver le poisson du Nil pendant la saison sèche ; le kajaik se mange avec une bouillie de sorgho ou de maïs.',
       ARRAY['500 g de poisson séché ou fumé', '2 oignons', '3 tomates', '3 cuillères à soupe de pâte d''arachide', '2 cuillères à soupe d''huile', '1 cuillère à café de poudre de gombo séché', 'Sel, piment']::text[],
       ARRAY['Faire tremper le poisson séché deux heures, puis l''émietter en retirant les arêtes.', 'Faire revenir les oignons émincés dans l''huile, ajouter les tomates et cuire jusqu''à obtenir une sauce épaisse.', 'Ajouter le poisson et couvrir d''eau chaude.', 'Délayer la pâte d''arachide et la poudre de gombo dans un peu de bouillon, puis l''incorporer.', 'Laisser mijoter trente minutes en remuant, saler et pimenter.', 'Servir avec une bouillie de sorgho ou de maïs.']::text[],
       '{}'::text[], NULL, NULL, auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SS' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SS' LIMIT 1) AND x.titre = 'Kajaik' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SS' LIMIT 1), 'Alek Wek', 'artiste_autre', 'Née en 1977 à Wau, dans une famille dinka, elle fuit la guerre civile pour Londres en 1991. Repérée à 18 ans, elle devient un mannequin de renommée mondiale et bouscule les canons de beauté de la mode. Elle est aussi styliste et s''engage aux côtés des réfugiés.',
       1977, NULL,
       '/uploads/opportunite-afrique/photos/0c04c85c-8514-5a06-8d49-ba9c81eab960.jpg', 'Photo : The original uploader was Jgro888 at English Wikipedia . · CC BY-SA 2.5', 'https://commons.wikimedia.org/wiki/File:AlekWek.jpg', 'https://fr.wikipedia.org/wiki/Alek_Wek', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SS' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SS' LIMIT 1) AND x.nom_complet = 'Alek Wek' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SS' LIMIT 1), 'Manute Bol', 'sportif', 'Basketteur dinka mesurant près de 2,30 mètres, l''un des deux plus grands joueurs de l''histoire de la NBA, où il évolue de 1985 à 1995. Contreur hors pair, il est le seul joueur à avoir fini sa carrière avec plus de contres que de points. Il consacre ensuite sa fortune à aider son pays d''origine et meurt en 2010.',
       1962, 2010,
       '/uploads/opportunite-afrique/photos/8f4214f4-69c9-5332-be40-fe369cda30be.jpg', 'Photo : University of Bridgeport - Uncredited photographer · Domaine public', 'https://commons.wikimedia.org/wiki/File:Manute_Bol_at_Bridgeport_Knights_1984.jpg', 'https://fr.wikipedia.org/wiki/Manute_Bol', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SS' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SS' LIMIT 1) AND x.nom_complet = 'Manute Bol' AND x.deleted_at IS NULL);

-- ── TZ ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TZ' LIMIT 1), 'Kilimandjaro', 'Plus haut sommet d''Afrique, ce volcan isolé culmine à 5 895 mètres au pic Uhuru, sur le cône du Kibo. Ses pentes traversent tous les étages de végétation, des cultures de caféiers aux landes et aux neiges sommitales, aujourd''hui en net recul. Le parc national est inscrit au patrimoine mondial de l''UNESCO depuis 1987.', 'Moshi',
       -3.0667, 37.3592,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/247004c4-aa86-5d80-96f4-78a379f916e9.jpg', 'Photo : Sergey Pesterev · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Kilimanjaro_from_Amboseli.jpg', 'https://fr.wikipedia.org/wiki/Kilimandjaro'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TZ' LIMIT 1) AND x.nom = 'Kilimandjaro' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TZ' LIMIT 1), 'Stone Town', 'Vieille ville de pierre de corail de l''île d''Unguja, dédale de ruelles bordées de maisons aux portes de bois sculptées. Ancien grand comptoir de la côte swahilie, elle mêle influences africaines, arabes, indiennes et européennes, autour du palais des Merveilles et de l''ancien marché aux esclaves. Elle figure au patrimoine mondial depuis 2000.', 'Zanzibar',
       -6.1649, 39.1988,
       'emblematique', 'immeuble_edifice', '/uploads/opportunite-afrique/photos/8c0d9fef-e260-5993-add1-6625ca55c342.jpg', 'Photo : Diego Delso · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Puerto_de_Stone_Town,_Zanz%C3%ADbar,_Tanzania,_2024-05-31,_DD_01.jpg', 'https://fr.wikipedia.org/wiki/Stone_Town'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TZ' LIMIT 1) AND x.nom = 'Stone Town' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TZ' LIMIT 1), 'Chipsi mayai', 'Tanzanie, sur le continent comme à Zanzibar', 'Littéralement « frites et œufs » en swahili, aussi appelée zege, cette omelette garnie de frites est née dans les rues de Dar es Salaam. Préparée à la minute sur les étals, du plus petit village aux grandes villes, elle passe pour le plat national officieux du pays.',
       ARRAY['4 pommes de terre', '3 œufs', 'Huile de friture', 'Sel', 'Kachumbari : 1 tomate, 1 oignon rouge, 1/2 concombre, coriandre et jus de citron', 'Sauce pimentée (pili-pili) et ketchup pour servir']::text[],
       ARRAY['Éplucher les pommes de terre, les tailler en frites et les plonger dans l''huile chaude jusqu''à ce qu''elles soient dorées.', 'Égoutter les frites, les saler et les déposer dans une poêle légèrement huilée.', 'Battre les œufs avec une pincée de sel et les verser sur les frites.', 'Cuire à feu moyen jusqu''à ce que l''omelette prenne, puis la retourner pour dorer l''autre face.', 'Préparer le kachumbari en coupant finement la tomate, l''oignon et le concombre, assaisonnés de citron et de coriandre.', 'Servir l''omelette avec le kachumbari et la sauce pimentée.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/c41edb5d-c2b2-5d20-a621-3755d8ee8bdf.jpg']::text[], 'Photo : iamkevoo · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Chipsi_mayai_(zege).jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TZ' LIMIT 1) AND x.titre = 'Chipsi mayai' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TZ' LIMIT 1), 'Abdulrazak Gurnah', 'artiste_autre', 'Romancier né en 1948 à Zanzibar, il gagne le Royaume-Uni comme réfugié après la révolution de 1964 et y fait carrière comme professeur de littérature. Ses romans, dont « Paradis » (1994), explorent l''exil et les blessures du colonialisme. Il reçoit le prix Nobel de littérature en 2021.',
       1948, NULL,
       '/uploads/opportunite-afrique/photos/7e649536-b66d-5fb6-a02f-ce6c54979407.jpg', 'Photo : Adrian Tync · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Abdulrazak_Gurnah_2025.jpg', 'https://fr.wikipedia.org/wiki/Abdulrazak_Gurnah', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TZ' LIMIT 1) AND x.nom_complet = 'Abdulrazak Gurnah' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TZ' LIMIT 1), 'Bi Kidude', 'artiste_musicien', 'Fatuma binti Baraka, dite Bi Kidude, née vers 1910 à Zanzibar, est surnommée la reine du taarab et de l''unyago, chants d''initiation des jeunes femmes. Elle chante et joue du tambour jusqu''à un âge très avancé et reçoit en 2005 le prix WOMEX pour sa contribution aux musiques du monde. Elle meurt en 2013.',
       1910, 2013,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Bi_Kidude', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TZ' LIMIT 1) AND x.nom_complet = 'Bi Kidude' AND x.deleted_at IS NULL);

-- ── UG ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'UG' LIMIT 1), 'Forêt impénétrable de Bwindi', 'Forêt de montagne très dense du sud-ouest du pays, aux confins de la vallée du Grand Rift. Elle abrite environ la moitié des gorilles des montagnes du monde, ainsi que de nombreux autres primates et oiseaux. Le parc national qui la protège est inscrit au patrimoine mondial de l''UNESCO depuis 1994.', 'Kanungu',
       -1.05, 29.7167,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/5008f8c5-b1f8-5948-bc8c-7220613cb645.jpg', 'Photo : Diego Delso · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Gorila_de_monta%C3%B1a_(Gorilla_beringei_beringei),_parque_nacional_de_la_Selva_Impenetrable_de_Bwindi,_Uganda,_2024-02-02,_DD_80.jpg', 'https://fr.wikipedia.org/wiki/For%C3%AAt_imp%C3%A9n%C3%A9trable_de_Bwindi'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'UG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'UG' LIMIT 1) AND x.nom = 'Forêt impénétrable de Bwindi' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'UG' LIMIT 1), 'Chutes Murchison', 'À cet endroit, le Nil Victoria se resserre brutalement pour franchir une brèche de quelques mètres de large, avant de plonger d''une quarantaine de mètres dans un nuage d''écume. Les chutes donnent leur nom au plus grand parc national du pays, où vivent éléphants, girafes, hippopotames et crocodiles du Nil.', 'Masindi',
       2.2786, 31.6858,
       'emblematique', 'mer_riviere', '/uploads/opportunite-afrique/photos/c239b075-2d13-55ac-b139-c06f6a8d261e.jpg', 'Photo : Rharnisch · Domaine public', 'https://commons.wikimedia.org/wiki/File:Murchison_Falls.jpg', 'https://fr.wikipedia.org/wiki/Parc_national_Murchison_Falls'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'UG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'UG' LIMIT 1) AND x.nom = 'Chutes Murchison' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'UG' LIMIT 1), 'Rolex', 'Ouganda, d''où il gagne les pays voisins', 'Son nom vient de « rolled eggs », des œufs roulés : une omelette aux légumes enroulée dans un chapati. Imaginé par un vendeur de chapatis de la région du Busoga, il s''est répandu depuis le quartier étudiant de Wandegeya, près de l''université Makerere, jusqu''à devenir le casse-croûte national.',
       ARRAY['2 chapatis', '3 œufs', '1 tomate en dés', '1 petit oignon émincé', '1 poignée de chou finement émincé', '1/4 de poivron vert en dés', '1 cuillère à soupe d''huile', 'Sel']::text[],
       ARRAY['Battre les œufs avec le sel, puis y mélanger la tomate, l''oignon, le chou et le poivron.', 'Chauffer l''huile dans une poêle et y verser les œufs en une omelette fine de la taille du chapati.', 'Juste avant que l''omelette soit prise, poser un chapati dessus pour qu''il y adhère.', 'Retourner l''ensemble et laisser dorer le chapati une minute.', 'Rouler serré, l''omelette à l''intérieur, couper en deux et servir chaud.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/28d92470-22cc-56df-846d-a31bffcacb86.jpg']::text[], 'Photo : B722N · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:A_bitten_off_Ugandan_rolex.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'UG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'UG' LIMIT 1) AND x.titre = 'Rolex' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'UG' LIMIT 1), 'John Akii-Bua', 'sportif', 'Hurdleur né en 1949, il remporte le 400 mètres haies aux Jeux olympiques de Munich en 1972, en battant le record du monde : c''est le premier titre olympique de l''histoire de son pays. Contraint à l''exil sous le régime d''Idi Amin, il rentre ensuite en Ouganda, où il meurt en 1997.',
       1949, 1997,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/John_Akii-Bua', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'UG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'UG' LIMIT 1) AND x.nom_complet = 'John Akii-Bua' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'UG' LIMIT 1), 'Okot p''Bitek', 'artiste_autre', 'Poète né en 1931 à Gulu, il écrit d''abord en acholi « Le Chant de Lawino », publié en anglais en 1966 : la plainte d''une épouse rurale dont le mari renie les traditions. Ce long poème, suivi du « Chant d''Ocol », a fondé une poésie africaine directe et populaire. Il meurt en 1982.',
       1931, 1982,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Okot_p%27Bitek', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'UG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'UG' LIMIT 1) AND x.nom_complet = 'Okot p''Bitek' AND x.deleted_at IS NULL);

-- ── DZ ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DZ' LIMIT 1), 'Ksar de Ghardaïa', 'Bâti au XIe siècle par les Mozabites sur une colline de la vallée du M''Zab, ce ksar étage ses maisons cubiques aux teintes pastel autour d''une mosquée au minaret pyramidal. Il appartient aux cinq cités de la vallée inscrites au patrimoine mondial en 1982, un urbanisme saharien économe et égalitaire qui a fasciné bien des architectes modernes.', 'Ghardaïa',
       32.49, 3.673,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/3e33b848-c5f6-5137-9678-a6eaed7b2606.jpg', 'Photo : Bernard Gagnon · CC BY 4.0', 'https://commons.wikimedia.org/wiki/File:Ksar_Gharda%C3%AFa_06.jpg', 'https://fr.wikipedia.org/wiki/Ghardaïa'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DZ' LIMIT 1) AND x.nom = 'Ksar de Ghardaïa' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DZ' LIMIT 1), 'Timgad', 'Fondée vers l''an 100 par l''empereur Trajan pour d''anciens légionnaires, cette ville romaine au pied des Aurès a gardé son plan en damier presque parfait, ses rues dallées, son théâtre et son grand arc de triomphe. Ensevelie sous le sable pendant des siècles, elle est inscrite au patrimoine mondial de l''UNESCO depuis 1982.', 'Timgad (wilaya de Batna)',
       35.4848, 6.4687,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/17c17288-1527-55c3-a69c-79cddd3006e6.jpg', 'Photo : Xiaotong Gao · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Timgad,_Algeria_-_panoramio_(30).jpg', 'https://fr.wikipedia.org/wiki/Timgad'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DZ' LIMIT 1) AND x.nom = 'Timgad' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DZ' LIMIT 1), 'Chakhchoukha', 'Est algérien (Aurès, Biskra, Constantine, Sétif, Batna)', 'Plat de fête des Chaouis des Aurès, la chakhchoukha associe une galette fine émiettée à la main et une sauce rouge au mouton. On la sert lors des mariages, des naissances et des grandes réunions de famille, et chaque ville de l''Est revendique sa propre manière de la préparer.',
       ARRAY['500 g de semoule fine', '1 cuillère à café de sel', '25 cl d''eau tiède', '600 g d''épaule d''agneau en morceaux', '200 g de pois chiches trempés la veille', '1 oignon', '2 cuillères à soupe de concentré de tomate', '1 cuillère à café de piment doux et 1 de ras el-hanout', '4 cuillères à soupe d''huile d''olive', '2 piments verts']::text[],
       ARRAY['Mélanger la semoule, le sel et l''eau tiède jusqu''à obtenir une pâte souple, puis la laisser reposer 30 minutes sous un linge.', 'Étaler la pâte en galettes très fines et les cuire à sec sur une poêle ou un tadjine en terre, une minute de chaque côté.', 'Laisser tiédir les galettes puis les déchirer à la main en petits morceaux.', 'Faire revenir l''oignon haché et la viande dans l''huile avec le concentré de tomate et les épices.', 'Couvrir d''eau, ajouter les pois chiches et les piments, et laisser mijoter environ une heure et demie.', 'Passer les morceaux de galette à la vapeur, puis les arroser généreusement de sauce.', 'Servir dans un grand plat, la viande, les pois chiches et les piments disposés sur le dessus.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/04993470-daa5-5e2f-b395-d554a8a1ccff.jpg']::text[], 'Photo : Slothtysloth · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Chakhchoukha.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DZ' LIMIT 1) AND x.titre = 'Chakhchoukha' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DZ' LIMIT 1), 'Assia Djebar', 'artiste_autre', 'Romancière, essayiste et cinéaste née à Cherchell, Assia Djebar a été la première Algérienne admise à l''École normale supérieure de Sèvres. Son œuvre, de « La Soif » à « L''Amour, la fantasia », donne voix aux femmes et à la mémoire de l''Algérie ; elle est entrée à l''Académie française en 2005.',
       1936, 2015,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Assia_Djebar', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DZ' LIMIT 1) AND x.nom_complet = 'Assia Djebar' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DZ' LIMIT 1), 'Émir Abdelkader', 'militaire_historique', 'Chef religieux et militaire né près de Mascara, l''émir Abdelkader a mené de 1832 à 1847 la résistance à la conquête française et organisé un État doté d''une armée et d''une administration. Exilé ensuite à Damas, il y protégea des milliers de chrétiens lors des massacres de 1860, ce qui lui valut un grand prestige international.',
       1808, 1883,
       '/uploads/opportunite-afrique/photos/718c8a59-955c-5e5c-8e18-a74b3eb63076.jpg', 'Photo : Ange Tissier · Domaine public', 'https://commons.wikimedia.org/wiki/File:%D8%A7%D9%84%D8%A3%D9%85%D9%8A%D8%B1_%D8%B9%D8%A8%D8%AF_%D8%A7%D9%84%D9%82%D8%A7%D8%AF%D8%B1.jpg', 'https://fr.wikipedia.org/wiki/Abdelkader_(émir)', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'DZ' LIMIT 1) AND x.nom_complet = 'Émir Abdelkader' AND x.deleted_at IS NULL);

-- ── EG ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EG' LIMIT 1), 'Pyramides de Gizeh', 'Sur le plateau qui domine la vallée du Nil, les pyramides de Khéops, Khéphren et Mykérinos ont été élevées vers 2500 avant notre ère comme tombeaux royaux de la IVe dynastie. La plus grande, haute d''environ 146 mètres à l''origine, est la seule des Sept Merveilles du monde antique encore debout.', 'Gizeh',
       29.9792, 31.1342,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/9cd392eb-e39e-541d-8b8f-08dde099a043.jpg', 'Photo : Ricardo Liberato · CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:All_Gizah_Pyramids.jpg', 'https://fr.wikipedia.org/wiki/Pyramides_de_Gizeh'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EG' LIMIT 1) AND x.nom = 'Pyramides de Gizeh' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EG' LIMIT 1), 'Temples d''Abou Simbel', 'Taillés dans la falaise par Ramsès II au XIIIe siècle avant notre ère, ces deux temples gardent quatre colosses assis du pharaon devant le grand sanctuaire. Menacés par la montée du lac Nasser, ils ont été découpés en blocs puis remontés plus haut entre 1964 et 1968, lors d''une campagne internationale menée avec l''UNESCO.', 'Abou Simbel',
       22.3372, 31.6258,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/c67ff1d5-56e6-5d77-8cba-dfa601d1142b.jpg', 'Photo : Diego Delso · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Templo_de_Rams%C3%A9s_II,_Abu_Simbel,_Egipto,_2022-04-02,_DD_03.jpg', 'https://fr.wikipedia.org/wiki/Temples_d''Abou_Simbel'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EG' LIMIT 1) AND x.nom = 'Temples d''Abou Simbel' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EG' LIMIT 1), 'Koshari', 'Toute l''Égypte, surtout au Caire et à Alexandrie', 'Apparu au XIXe siècle, le koshari mêle des influences venues d''Inde et d''Italie pour donner un plat populaire, nourrissant et bon marché. Riz, lentilles et pâtes y sont réunis sous une sauce tomate vinaigrée et des oignons frits ; on le mange dans des échoppes spécialisées à toute heure.',
       ARRAY['200 g de riz', '200 g de lentilles brunes', '200 g de petites pâtes (coudes ou vermicelles)', '200 g de pois chiches cuits', '3 oignons émincés finement', '400 g de tomates concassées', '3 gousses d''ail', '3 cuillères à soupe de vinaigre de vin', '1 cuillère à café de cumin', 'Huile pour la friture']::text[],
       ARRAY['Faire frire les oignons émincés dans l''huile jusqu''à ce qu''ils soient bien dorés et croustillants, puis les égoutter en gardant l''huile.', 'Cuire les lentilles à l''eau 20 minutes, en les gardant fermes.', 'Faire revenir le riz dans un peu d''huile des oignons, ajouter les lentilles et l''eau, puis cuire à couvert.', 'Cuire les pâtes à part dans de l''eau salée.', 'Préparer la sauce : faire revenir l''ail, ajouter les tomates, le cumin et le vinaigre, et laisser réduire 15 minutes.', 'Dresser le riz aux lentilles, les pâtes et les pois chiches, napper de sauce et couvrir d''oignons frits.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/bfb1b61d-f289-56f6-9968-810ddf965ec3.jpg']::text[], 'Photo : Dina Said · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Egyptian_food_Koshary.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EG' LIMIT 1) AND x.titre = 'Koshari' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EG' LIMIT 1), 'Oum Kalthoum', 'artiste_musicien', 'Née dans un village du delta du Nil, Oum Kalthoum a commencé par chanter le Coran avant de devenir la voix la plus célèbre du monde arabe. Ses concerts mensuels, retransmis à la radio, pouvaient durer plusieurs heures, et des chansons comme « Enta Omri » restent écoutées dans toute la région ; on la surnommait « l''Astre de l''Orient ».',
       1898, 1975,
       '/uploads/opportunite-afrique/photos/1c5597df-f03e-53b6-b46e-7b5e2e622ff7.jpg', 'Photo : Unknown author Unknown author · Domaine public', 'https://commons.wikimedia.org/wiki/File:Umm_Kulthum_1969.jpg', 'https://fr.wikipedia.org/wiki/Oum_Kalthoum', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EG' LIMIT 1) AND x.nom_complet = 'Oum Kalthoum' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EG' LIMIT 1), 'Naguib Mahfouz', 'artiste_autre', 'Écrivain né au Caire, Naguib Mahfouz a donné au roman arabe moderne quelques-uns de ses chefs-d''œuvre, dont la « Trilogie du Caire », qui suit une famille de la ville sur trois générations. Il a reçu en 1988 le prix Nobel de littérature, une première pour un auteur de langue arabe.',
       1911, 2006,
       '/uploads/opportunite-afrique/photos/e28a8651-7210-5302-b2c0-05de9e7a4a67.jpg', 'Photo : Unknown author Unknown author · Domaine public', 'https://commons.wikimedia.org/wiki/File:Naguib_Mahfouz_HR.jpg', 'https://fr.wikipedia.org/wiki/Naguib_Mahfouz', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EG' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EG' LIMIT 1) AND x.nom_complet = 'Naguib Mahfouz' AND x.deleted_at IS NULL);

-- ── EH ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EH' LIMIT 1), 'Lagune de Dakhla', 'Baie peu profonde d''une quarantaine de kilomètres, abritée de l''océan Atlantique par une longue presqu''île sableuse. Ses eaux calmes, ses bancs de sable découverts à marée basse et ses vents réguliers en font un milieu riche en oiseaux et en coquillages, et un lieu réputé pour le kitesurf.', 'Dakhla',
       23.73, -15.86,
       'emblematique', 'mer_riviere', '/uploads/opportunite-afrique/photos/354d22b4-88f8-5bb5-b5f2-5165b4d119e5.jpg', 'Photo : Trincerone · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:FortecolorWestsaharaIII-48.jpg', 'https://fr.wikipedia.org/wiki/Baie_de_Dakhla'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EH' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EH' LIMIT 1) AND x.nom = 'Lagune de Dakhla' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EH' LIMIT 1), 'Cap Boujdour', 'Avancée rocheuse de la côte atlantique saharienne, le cap est bordé de falaises basses et de hauts-fonds où se brise une forte houle. Brouillards fréquents, courants et vents dominants du nord-est en ont longtemps fait un passage redouté des navigateurs longeant l''Afrique de l''Ouest.', 'Boujdour',
       26.1269, -14.4992,
       'emblematique', 'site_naturel', '/uploads/opportunite-afrique/photos/d690fd5e-fea4-5804-8907-cc0630f1d06e.jpg', 'Photo : Darymaister · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Atlantic_Ocean_in_Western_Sahara.jpg', 'https://fr.wikipedia.org/wiki/Cap_Boujdour'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EH' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'EH' LIMIT 1) AND x.nom = 'Cap Boujdour' AND x.deleted_at IS NULL);

-- ── LY ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LY' LIMIT 1), 'Leptis Magna', 'Comptoir phénicien devenu l''une des plus belles villes de l''Empire romain, Leptis Magna a connu son apogée sous Septime Sévère, empereur né dans la cité. Son théâtre face à la mer, son forum et son marché comptent parmi les vestiges romains les mieux conservés de Méditerranée, inscrits au patrimoine mondial en 1982.', 'Khoms',
       32.6383, 14.2906,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/db4ac4da-f574-5194-9862-31a8265d2faa.jpg', 'Photo : Aymen Aiblu · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:The_Theatre_of_Leptis_Magna.jpg', 'https://fr.wikipedia.org/wiki/Leptis_Magna'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LY' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LY' LIMIT 1) AND x.nom = 'Leptis Magna' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LY' LIMIT 1), 'Vieille ville de Ghadamès', 'Surnommée la perle du désert, cette oasis proche des frontières tunisienne et algérienne fut une étape majeure des caravanes transsahariennes. Ses maisons blanchies à la chaux, reliées par des ruelles couvertes qui gardent la fraîcheur, et ses terrasses réservées aux femmes forment un ensemble inscrit au patrimoine mondial depuis 1986.', 'Ghadamès',
       30.133, 9.5,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/48a98a91-7813-5e58-952a-68461069d63e.jpg', 'Photo : Kurt Dundy · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Libya_Ghadames_Old_Town_Rooftop_View.JPG', 'https://fr.wikipedia.org/wiki/Ghadamès'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LY' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LY' LIMIT 1) AND x.nom = 'Vieille ville de Ghadamès' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LY' LIMIT 1), 'Bazin', 'Toute la Libye, en particulier la Tripolitaine et le Fezzan', 'Le bazin est une pâte compacte d''orge, façonnée en dôme et entourée d''un ragoût épicé d''agneau, d''œufs durs et de pommes de terre. Plat de partage par excellence, il se mange à la main dans un plat commun, lors des fêtes et des rassemblements familiaux.',
       ARRAY['500 g de farine d''orge', '1 cuillère à café de sel', '600 g d''agneau en morceaux', '1 oignon', '3 cuillères à soupe de concentré de tomate', '1 cuillère à café de piment et 1 de curcuma', '4 pommes de terre', '4 œufs', '3 cuillères à soupe d''huile d''olive']::text[],
       ARRAY['Faire revenir l''oignon haché et l''agneau dans l''huile, ajouter le concentré de tomate et les épices.', 'Couvrir d''eau et laisser mijoter une heure, puis ajouter les pommes de terre coupées en gros morceaux.', 'Cuire les œufs durs et les écaler.', 'Porter de l''eau salée à ébullition, y verser la farine d''orge en une fois sans remuer et cuire 20 minutes.', 'Travailler vigoureusement la pâte avec un bâton de bois jusqu''à ce qu''elle soit lisse et ferme.', 'Façonner la pâte en dôme au centre d''un grand plat, verser le ragoût autour et disposer les œufs et les pommes de terre.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/cef8030f-26d2-599e-9622-53c2b1ec45fe.jpg']::text[], 'Photo : Libiya11 · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Bazin.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LY' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LY' LIMIT 1) AND x.titre = 'Bazin' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LY' LIMIT 1), 'Omar al-Mokhtar', 'militaire_historique', 'Enseignant coranique devenu chef de guerre, Omar al-Mokhtar a dirigé pendant près de vingt ans la résistance de la Cyrénaïque contre la colonisation italienne. Capturé en 1931, il fut pendu à Soluch à plus de soixante-dix ans ; surnommé « le Lion du désert », il demeure un héros national.',
       1858, 1931,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Omar_al-Mokhtar', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LY' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LY' LIMIT 1) AND x.nom_complet = 'Omar al-Mokhtar' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LY' LIMIT 1), 'Ibrahim al-Koni', 'artiste_autre', 'Romancier touareg né dans le Sahara libyen, Ibrahim al-Koni écrit en arabe une œuvre abondante consacrée au Sahara, à ses nomades, à ses mythes et à ses animaux. Traduit dans de nombreuses langues, il a notamment publié « Poussière d''or » et « Le Saignement de la pierre ».',
       1948, NULL,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Ibrahim_Al-Koni', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LY' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LY' LIMIT 1) AND x.nom_complet = 'Ibrahim al-Koni' AND x.deleted_at IS NULL);

-- ── MA ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MA' LIMIT 1), 'Ksar d''Aït-Ben-Haddou', 'Sur la route caravanière qui reliait le Sahara à Marrakech, ce village fortifié serre ses maisons et ses tours de terre crue contre une colline au bord de l''oued Ounila. Inscrit au patrimoine mondial en 1987, il illustre l''architecture en pisé du sud et a servi de décor à de nombreux films.', 'Ouarzazate',
       31.047, -7.1294,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/8e5da771-c3a4-5c45-aa15-6eb44bb919b5.jpg', 'Photo : Petar Milošević · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Ksar_A%C3%AFt_Benhaddou,_Marocco_(%D8%A3%D9%8A%D8%AA_%D8%A8%D9%86_%D8%AD%D8%AF%D9%88%D8%8C_%D8%A7%D9%84%D9%85%D8%BA%D8%B1%D8%A8,_%E2%B4%B0%E2%B5%A2%E2%B5%9C_%E2%B5%83%E2%B4%B0%E2%B4%B7%E2%B4%B7%E2%B5%93).jpg', 'https://fr.wikipedia.org/wiki/Aït-Ben-Haddou'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MA' LIMIT 1) AND x.nom = 'Ksar d''Aït-Ben-Haddou' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MA' LIMIT 1), 'Médina de Fès', 'Fondée par les Idrissides à la fin du VIIIe siècle, Fès el-Bali est l''une des plus vastes cités médiévales interdites aux voitures. Ses ruelles abritent des tanneries, des souks et l''université al-Quaraouiyine, créée en 859 par Fatima al-Fihriya et souvent citée comme la plus ancienne encore en activité ; elle est inscrite à l''UNESCO depuis 1981.', 'Fès',
       34.064, -4.973,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/7a0c3c41-40c8-58ac-9571-8914a9908f74.jpg', 'Photo : Jerzystrzelecki · CC BY 3.0', 'https://commons.wikimedia.org/wiki/File:Fes_el_Bali(js).jpg', 'https://fr.wikipedia.org/wiki/Fès_el-Bali'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MA' LIMIT 1) AND x.nom = 'Médina de Fès' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MA' LIMIT 1), 'Pastilla au poulet', 'Tout le Maroc, en particulier Fès, Rabat, Salé et Tétouan', 'Héritée des cuisines andalouses et citadines, la pastilla est une tourte de feuilles de pâte très fines garnie de volaille épicée, d''amandes et d''œufs. Son contraste entre le salé et le sucré, souligné par le sucre glace et la cannelle, en fait un plat d''apparat servi lors des mariages et des fêtes.',
       ARRAY['1,2 kg de cuisses de poulet (le pigeon est la version d''origine)', '2 oignons', '1 bouquet de persil et de coriandre', '1 cuillère à café de gingembre, une pincée de safran et 1 bâton de cannelle', '6 œufs', '250 g d''amandes émondées', '80 g de sucre glace et 1 cuillère à soupe de cannelle moulue', '12 feuilles de pâte warqa (ou de brick)', '100 g de beurre fondu']::text[],
       ARRAY['Cuire le poulet avec les oignons râpés, les herbes, les épices et un peu d''eau pendant une heure.', 'Retirer la viande, l''effilocher et laisser réduire la sauce.', 'Verser les œufs battus dans la sauce et remuer à feu doux jusqu''à obtenir une crème brouillée.', 'Faire griller les amandes, les concasser et les mélanger avec une partie du sucre glace et de la cannelle.', 'Tapisser un moule de feuilles beurrées en les laissant déborder, puis superposer les œufs, la viande et les amandes.', 'Refermer avec les feuilles débordantes et d''autres feuilles beurrées, puis cuire au four à 180 °C environ 25 minutes.', 'Saupoudrer de sucre glace et tracer des croisillons de cannelle avant de servir.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/e560839b-e264-5703-90c1-3a2ffab2a09f.jpg']::text[], 'Photo : Bex.Walton · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:Pastilla_au_poulet_et_sucre_glace.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MA' LIMIT 1) AND x.titre = 'Pastilla au poulet' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MA' LIMIT 1), 'Fatima Mernissi', 'scientifique', 'Sociologue née à Fès, Fatima Mernissi a enseigné à l''université Mohammed-V de Rabat et consacré ses recherches à la place des femmes dans les sociétés musulmanes. Ses livres, comme « Le Harem politique » ou « Rêves de femmes », ont été traduits dans le monde entier et ont fait d''elle une figure majeure du féminisme arabe.',
       1940, 2015,
       '/uploads/opportunite-afrique/photos/13775325-904d-5b98-831a-ed39fb5df6e5.jpg', 'Photo : Praemium Erasmianum Foundation · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Fatima_Mernissi_2004_Al_Azm_Mernissi_Soroush_Mernissi_cropped.tiff', 'https://fr.wikipedia.org/wiki/Fatima_Mernissi', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MA' LIMIT 1) AND x.nom_complet = 'Fatima Mernissi' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MA' LIMIT 1), 'Hicham El Guerrouj', 'sportif', 'Coureur de demi-fond né à Berkane, Hicham El Guerrouj détient depuis 1998 le record du monde du 1 500 mètres en 3 min 26 s. Quatre fois champion du monde de la distance, il a réalisé aux Jeux d''Athènes en 2004 le doublé 1 500 et 5 000 mètres, un exploit inédit depuis 1924.',
       1974, NULL,
       '/uploads/opportunite-afrique/photos/5041e2a0-f63f-5fd0-afbb-06311378c778.jpg', 'Photo : Sebastien from Montreal, Canada · CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:Hicham_El_Guerrouj_2010.jpg', 'https://fr.wikipedia.org/wiki/Hicham_El_Guerrouj', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MA' LIMIT 1) AND x.nom_complet = 'Hicham El Guerrouj' AND x.deleted_at IS NULL);

-- ── SD ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SD' LIMIT 1), 'Pyramides de Méroé', 'Près du Nil, à 200 km au nord de Khartoum, plus de deux cents pyramides étroites et pentues marquent les nécropoles des rois et reines de Koush, qui régnèrent depuis Méroé entre le IIIe siècle avant notre ère et le IVe siècle. Le site archéologique de l''île de Méroé est inscrit au patrimoine mondial depuis 2011.', 'Bagrawiya (État du Nil)',
       16.9383, 33.7489,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/f4a93873-c759-53be-bfe5-222ae2488415.jpg', 'Photo : Laurent de Walick · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:Meroe_Pyramids_-_33110830438.jpg', 'https://fr.wikipedia.org/wiki/Méroé'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SD' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SD' LIMIT 1) AND x.nom = 'Pyramides de Méroé' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SD' LIMIT 1), 'Djebel Barkal', 'Cette butte de grès isolée au bord du Nil, haute d''une centaine de mètres, était vénérée comme la demeure du dieu Amon. À son pied, les souverains de Napata ont bâti temples et pyramides, et le site, avec d''autres vestiges de la région napatéenne, est inscrit au patrimoine mondial depuis 2003.', 'Karima',
       18.537, 31.8285,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/08c70a1e-11aa-5ebd-8af4-0ae7306917eb.jpg', 'Photo : Hans Birger Nilsen · CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:Jebel_Barkal_(34292845132).jpg', 'https://fr.wikipedia.org/wiki/Gebel_Barkal'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SD' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SD' LIMIT 1) AND x.nom = 'Djebel Barkal' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SD' LIMIT 1), 'Kisra', 'Soudan et Soudan du Sud', 'La kisra est une galette très fine de sorgho fermenté, cuite sur une plaque en un seul passage. Aliment de base du pays, elle accompagne les ragoûts de gombo, de viande ou de légumes, et sa préparation, longue et délicate, se transmet de génération en génération.',
       ARRAY['500 g de farine de sorgho', '100 g de farine de blé', '75 cl d''eau tiède', '1 pincée de sel', '1 cuillère à soupe d''huile pour graisser la plaque', '2 cuillères à soupe de pâte d''une fournée précédente pour lancer la fermentation (facultatif)']::text[],
       ARRAY['Mélanger les farines avec l''eau tiède jusqu''à obtenir une pâte liquide et sans grumeaux.', 'Couvrir et laisser fermenter à température ambiante pendant une nuit, jusqu''à ce que la pâte prenne une odeur légèrement acide.', 'Saler et allonger si besoin avec un peu d''eau pour obtenir la consistance d''une pâte à crêpes.', 'Chauffer une plaque épaisse et la graisser légèrement.', 'Verser une louche de pâte et l''étaler d''un geste rapide en une couche très fine.', 'Décoller la galette dès qu''elle est sèche, sans la retourner, et l''empiler avec les autres sous un linge.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/e0d519a6-7336-5bdb-b650-7ec05d12b56f.jpg']::text[], 'Photo : Mohamed Elfatih Hamadien · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Kisra_maker.jpeg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SD' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SD' LIMIT 1) AND x.titre = 'Kisra' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SD' LIMIT 1), 'Tayeb Salih', 'artiste_autre', 'Écrivain né dans un village du nord du pays, Tayeb Salih a fait carrière à la radio de la BBC puis à l''UNESCO. Son roman « Saison de la migration vers le Nord », paru en 1966, confronte un village du Nil et l''Angleterre coloniale ; il est souvent cité parmi les romans arabes les plus importants du XXe siècle.',
       1929, 2009,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Tayeb_Salih', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SD' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SD' LIMIT 1) AND x.nom_complet = 'Tayeb Salih' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SD' LIMIT 1), 'Fatima Ahmed Ibrahim', 'politique', 'Militante des droits des femmes née à Omdourman, Fatima Ahmed Ibrahim a dirigé l''Union des femmes soudanaises et, en 1965, est devenue la première femme élue au Parlement du pays. Elle a obtenu en 1993 le prix des Nations unies pour les droits de l''homme et a passé de longues années en exil avant de rentrer au pays.',
       NULL, 2017,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Fatima_Ahmed_Ibrahim', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SD' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SD' LIMIT 1) AND x.nom_complet = 'Fatima Ahmed Ibrahim' AND x.deleted_at IS NULL);

-- ── TN ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TN' LIMIT 1), 'Amphithéâtre d''El Jem', 'Élevé au IIIe siècle dans l''antique Thysdrus, cité enrichie par le commerce de l''huile d''olive, cet amphithéâtre pouvait accueillir environ 35 000 spectateurs. Il compte parmi les plus grands du monde romain, et sa façade presque intacte domine encore la petite ville ; il est inscrit au patrimoine mondial depuis 1979.', 'El Jem',
       35.2964, 10.7069,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/c0c8439f-7ced-5d13-b7c1-abb0d322c7ab.jpg', 'Photo : Diego Delso · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Anfiteatro,_El_Jem,_T%C3%BAnez,_2016-09-04,_DD_38-40_HDR.jpg', 'https://fr.wikipedia.org/wiki/Amphithéâtre_d''El_Jem'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TN' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TN' LIMIT 1) AND x.nom = 'Amphithéâtre d''El Jem' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TN' LIMIT 1), 'Thermes d''Antonin', 'Construits au IIe siècle, sous le règne d''Antonin le Pieux, ces bains publics s''étendaient au bord de la mer et formaient le plus vaste ensemble thermal de l''Afrique romaine. Il en reste surtout les salles de service et quelques colonnes relevées, au cœur du site archéologique de Carthage inscrit à l''UNESCO en 1979.', 'Carthage',
       36.8558, 10.3353,
       'emblematique', 'monument', '/uploads/opportunite-afrique/photos/4c8831a6-3993-5d44-9ed4-cb7d5a26a126.jpg', 'Photo : Tunisia.with.my.eyes · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Thermes_d%27Antonin_carthage.jpg', 'https://fr.wikipedia.org/wiki/Thermes_d''Antonin'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TN' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TN' LIMIT 1) AND x.nom = 'Thermes d''Antonin' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TN' LIMIT 1), 'Brik à l''œuf', 'Toute la Tunisie, et les communautés tunisiennes à l''étranger', 'Le brik est un chausson croustillant fait d''une feuille de malsouka repliée sur une garniture, puis frit. La version à l''œuf entier, souvent avec du thon et des câpres, est incontournable pendant le ramadan, où elle ouvre volontiers le repas de rupture du jeûne.',
       ARRAY['4 feuilles de malsouka (feuilles de brick)', '4 œufs', '150 g de thon à l''huile égoutté', '1 pomme de terre cuite écrasée', '1 cuillère à soupe de câpres', '2 cuillères à soupe de persil haché', 'Sel et poivre', 'Huile pour la friture', '1 citron']::text[],
       ARRAY['Mélanger le thon, la pomme de terre, les câpres, le persil, le sel et le poivre.', 'Chauffer l''huile dans une grande poêle.', 'Déposer un quart de la farce au centre d''une feuille et creuser un petit puits.', 'Casser un œuf dans le puits, replier la feuille en demi-lune en chassant l''air.', 'Faire frire aussitôt une minute de chaque côté, jusqu''à ce que la feuille soit dorée et le jaune encore coulant.', 'Égoutter sur du papier absorbant et servir chaud avec un quartier de citron.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/03348bd9-5202-51ad-ae6a-49a4ff1d574e.jpg']::text[], 'Photo : Souad Anane Lesina · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Tunisian_Briks.JPG', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TN' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TN' LIMIT 1) AND x.titre = 'Brik à l''œuf' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TN' LIMIT 1), 'Ons Jabeur', 'sportif', 'Joueuse de tennis née à Ksar Hellal, Ons Jabeur est devenue la première femme arabe et africaine à atteindre la finale d''un tournoi du Grand Chelem, à Wimbledon en 2022, avant de disputer celle de l''US Open la même année. Elle s''est hissée au deuxième rang du classement mondial et y a gagné le surnom de « ministre du Bonheur ».',
       1994, NULL,
       '/uploads/opportunite-afrique/photos/c9ee89c0-e987-5196-9077-3226d36dcf1c.jpg', 'Photo : Peter Menzel · CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:Ons_Jabeur_(51314432345).jpg', 'https://fr.wikipedia.org/wiki/Ons_Jabeur', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TN' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TN' LIMIT 1) AND x.nom_complet = 'Ons Jabeur' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TN' LIMIT 1), 'Abou el Kacem Chebbi', 'artiste_autre', 'Poète né à Tozeur et mort à vingt-cinq ans, Abou el Kacem Chebbi a renouvelé la poésie arabe par un lyrisme romantique tourné vers la nature et la liberté. Des vers de son poème « La Volonté de vivre » ont été repris dans l''hymne national tunisien, et ses textes ont accompagné de nombreux mouvements de contestation.',
       1909, 1934,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Abou_el_Kacem_Chebbi', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TN' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'TN' LIMIT 1) AND x.nom_complet = 'Abou el Kacem Chebbi' AND x.deleted_at IS NULL);

-- ── BW ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BW' LIMIT 1), 'Delta de l''Okavango', 'Né des pluies tombées sur les hauts plateaux angolais, l''Okavango ne rejoint jamais la mer : il s''étale dans le Kalahari en un immense éventail de chenaux, de lagunes et d''îles. Cette crue annuelle attire éléphants, lions et des centaines d''espèces d''oiseaux ; le delta est devenu en 2014 le millième site inscrit au patrimoine mondial.', 'Maun',
       -19.3, 22.9,
       'emblematique', 'site_naturel', '/uploads/opportunite-afrique/photos/b31b8935-f37d-560c-90d5-abeb83545192.jpg', 'Photo : Diego Delso · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Delta_del_Okavango,_Botsuana,_2018-07-31,_DD_01.jpg', 'https://fr.wikipedia.org/wiki/Delta_de_l''Okavango'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BW' LIMIT 1) AND x.nom = 'Delta de l''Okavango' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BW' LIMIT 1), 'Collines de Tsodilo', 'Quatre collines rocheuses surgissent de la plaine du Kalahari et portent plus de 4 500 peintures rupestres, parfois surnommées le « Louvre du désert ». Les San y voient un lieu sacré, demeure des esprits ; occupé depuis des dizaines de milliers d''années, le site est inscrit au patrimoine mondial depuis 2001.', 'Shakawe (district du Nord-Ouest)',
       -18.75, 21.733,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/8cc2a61a-c934-5b90-8248-7181a4c7d939.jpg', 'Photo : Joachim Huber · CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:Tsodilo_Hills_rock_paintings2.jpg', 'https://fr.wikipedia.org/wiki/Tsodilo'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BW' LIMIT 1) AND x.nom = 'Collines de Tsodilo' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BW' LIMIT 1), 'Seswaa', 'Tout le Botswana, et les régions tswanas d''Afrique du Sud', 'Plat national du Botswana, le seswaa est une viande de bœuf ou de chèvre bouillie longuement puis pilée jusqu''à s''effilocher. Il est traditionnellement préparé par les hommes dans de grandes marmites en fonte lors des mariages, des funérailles et des fêtes nationales, et se sert avec une bouillie de maïs ou de sorgho.',
       ARRAY['1,5 kg de bœuf avec os (poitrine ou paleron)', '1 oignon', '2 feuilles de laurier', '2 cuillères à café de sel', '1 cuillère à café de poivre', 'Eau à hauteur']::text[],
       ARRAY['Placer la viande, l''oignon coupé et le laurier dans une grande marmite épaisse, couvrir d''eau et saler.', 'Porter à ébullition puis laisser cuire à petit feu 3 à 4 heures, jusqu''à ce que la viande se détache de l''os.', 'Retirer les os et laisser réduire le bouillon presque complètement.', 'Piler la viande avec une cuillère en bois ou un pilon jusqu''à ce qu''elle soit entièrement effilochée.', 'Poivrer, rectifier le sel et servir avec une bouillie de maïs ou de sorgho et des légumes verts.']::text[],
       '{}'::text[], NULL, NULL, auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BW' LIMIT 1) AND x.titre = 'Seswaa' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BW' LIMIT 1), 'Seretse Khama', 'politique', 'Héritier de la chefferie des Bamangwato, Seretse Khama fut exilé par les Britanniques après son mariage avec une Anglaise, Ruth Williams. Revenu au pays, il fonda le Parti démocratique et devint en 1966 le premier président du Botswana indépendant, qu''il dirigea jusqu''à sa mort en 1980 dans un climat de stabilité et de croissance.',
       1921, 1980,
       '/uploads/opportunite-afrique/photos/4ab23ff3-f869-575e-99a8-89440b05e81a.jpg', 'Photo : European Communities Director: Allan Watson Architect: Jean Polak,Jean Gilson,Lucien De Vestel,André Polak · CC BY 4.0', 'https://commons.wikimedia.org/wiki/File:Seretse_Khama_1977_(2).png', 'https://fr.wikipedia.org/wiki/Seretse_Khama', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BW' LIMIT 1) AND x.nom_complet = 'Seretse Khama' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BW' LIMIT 1), 'Amantle Montsho', 'sportif', 'Sprinteuse née à Maun, Amantle Montsho s''est spécialisée sur le 400 mètres. En devenant championne du monde de la distance à Daegu en 2011, elle a offert à son pays son premier titre mondial en athlétisme ; elle a aussi été sacrée aux Jeux du Commonwealth de 2010.',
       1983, NULL,
       '/uploads/opportunite-afrique/photos/4016a072-7d65-5085-a7f3-7b3dd1669c02.jpg', 'Photo : Chell Hill · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:2011-06-09_Amantle_Montsho.jpg', 'https://fr.wikipedia.org/wiki/Amantle_Montsho', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'BW' LIMIT 1) AND x.nom_complet = 'Amantle Montsho' AND x.deleted_at IS NULL);

-- ── LS ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LS' LIMIT 1), 'Chutes de Maletsunyane', 'Près du village de Semonkong, la rivière Maletsunyane plonge d''environ 190 mètres en une seule chute dans une gorge de basalte, l''une des plus hautes d''Afrique australe. Le nom de Semonkong, « le lieu de la fumée », évoque le nuage d''embruns qui s''en échappe ; en hiver, la cascade peut se couvrir de glace.', 'Semonkong',
       -29.868, 28.051,
       'emblematique', 'mer_riviere', '/uploads/opportunite-afrique/photos/32973331-e8da-5074-9de5-fb2c830af433.jpg', 'Photo : BagelBelt · Domaine public', 'https://commons.wikimedia.org/wiki/File:Maletsunyanefalls.JPG', 'https://fr.wikipedia.org/wiki/Chutes_de_Maletsunyane'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LS' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LS' LIMIT 1) AND x.nom = 'Chutes de Maletsunyane' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LS' LIMIT 1), 'Thaba Bosiu', 'Ce plateau de grès aux flancs abrupts, à une vingtaine de kilomètres de Maseru, servit de forteresse au roi Moshoeshoe Ier à partir de 1824 et ne fut jamais pris par ses assaillants. Berceau de la nation sotho, il abrite les tombes du fondateur et de plusieurs de ses successeurs, et un centre culturel s''est installé à son pied.', 'Thaba Bosiu (district de Maseru)',
       -29.3503, 27.6713,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/36cd0d3c-4b1d-5c61-905c-2820d86192a1.jpg', 'Photo : Marduk · CC0', 'https://commons.wikimedia.org/wiki/File:685_Thaba_Bosiu.jpg', 'https://fr.wikipedia.org/wiki/Thaba_Bosiu'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LS' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LS' LIMIT 1) AND x.nom = 'Thaba Bosiu' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LS' LIMIT 1), 'Papa et moroho', 'Lesotho et régions sothos d''Afrique du Sud', 'Base de presque tous les repas du pays, la papa est une bouillie ferme de farine de maïs que l''on façonne à la main. Elle s''accompagne de moroho, des légumes-feuilles sautés, et parfois d''une sauce à la viande ; cette association simple nourrit les familles des montagnes depuis l''arrivée du maïs au XIXe siècle.',
       ARRAY['500 g de farine de maïs blanc', '1,2 l d''eau', '1 cuillère à café de sel', '500 g de chou vert ou d''épinards', '1 oignon', '2 tomates', '2 cuillères à soupe d''huile']::text[],
       ARRAY['Porter l''eau salée à ébullition, y verser un tiers de la farine en pluie en remuant.', 'Laisser cuire 5 minutes, puis ajouter le reste de la farine en travaillant fermement avec une cuillère en bois.', 'Couvrir et cuire à feu doux 20 minutes, en remuant de temps à autre, jusqu''à obtenir une pâte ferme.', 'Faire revenir l''oignon dans l''huile, ajouter les tomates puis les feuilles émincées.', 'Cuire les légumes quelques minutes en gardant un peu de croquant et saler.', 'Servir la papa en boules à côté du moroho.']::text[],
       '{}'::text[], NULL, NULL, auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LS' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LS' LIMIT 1) AND x.titre = 'Papa et moroho' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LS' LIMIT 1), 'Moshoeshoe Ier', 'militaire_historique', 'Fondateur de la nation sotho, Moshoeshoe Ier rassembla au début du XIXe siècle des communautés dispersées par les guerres du Mfecane autour de sa forteresse de Thaba Bosiu. Fin diplomate, il résista aux Boers et obtint en 1868 la protection britannique, qui permit au futur Lesotho de garder son existence propre.',
       1786, 1870,
       '/uploads/opportunite-afrique/photos/962b14be-e212-523a-949e-829e809fcbf4.jpg', 'Photo : Natal Archives anon. · Domaine public', 'https://commons.wikimedia.org/wiki/File:King_Moshoeshoe_of_the_Sotho_-_Lesotho_-_from_the_Natal_Archives.jpg', 'https://fr.wikipedia.org/wiki/Moshoeshoe_Ier', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LS' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LS' LIMIT 1) AND x.nom_complet = 'Moshoeshoe Ier' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LS' LIMIT 1), 'Thomas Mofolo', 'artiste_autre', 'Écrivain formé à la mission de Morija, Thomas Mofolo est l''un des premiers grands romanciers d''Afrique australe à écrire dans sa langue, le sesotho. Son roman « Chaka », publié en 1925, retrace la vie du souverain zoulou ; traduit dans de nombreuses langues, il a inspiré poètes et dramaturges africains.',
       1876, 1948,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Thomas_Mofolo', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LS' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'LS' LIMIT 1) AND x.nom_complet = 'Thomas Mofolo' AND x.deleted_at IS NULL);

-- ── MW ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MW' LIMIT 1), 'Massif du Mulanje', 'Ce bloc de granite se dresse brusquement au-dessus des plantations de thé du sud du pays et culmine à 3 002 mètres au pic Sapitwa, le point le plus haut du Malawi. Ses plateaux abritent des espèces qu''on ne trouve nulle part ailleurs, comme le cèdre de Mulanje, et des refuges permettent d''y randonner plusieurs jours.', 'Mulanje',
       -15.9336, 35.6256,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/d2b3542d-bd29-5153-a306-3c4a0f1bfe61.jpg', 'Photo : David Davies from Birmingham, UK · CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:Mount_Mulanje_(15695182882).jpg', 'https://fr.wikipedia.org/wiki/Massif_Mulanje'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MW' LIMIT 1) AND x.nom = 'Massif du Mulanje' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MW' LIMIT 1), 'Parc national de Liwonde', 'Le long de la rivière Shire, qui sort du lac Malawi, ce parc mêle marais, forêts de mopane et palmiers. On l''explore souvent en bateau, au milieu des hippopotames, des crocodiles et des éléphants ; depuis 2015, sa gestion par l''organisation African Parks a permis le retour des guépards et des lions.', 'Liwonde',
       -14.8333, 35.3333,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/4fb43331-3f22-582a-93b6-8e333f6196af.jpg', 'Photo : Brian Dell · Domaine public', 'https://commons.wikimedia.org/wiki/File:Liwonde_Park_-_view_of_Shire_River.jpg', 'https://fr.wikipedia.org/wiki/Parc_national_de_Liwonde'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MW' LIMIT 1) AND x.nom = 'Parc national de Liwonde' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MW' LIMIT 1), 'Nsima et chambo', 'Tout le Malawi, surtout les rives du lac', 'La nsima, épaisse bouillie de maïs, est le cœur de l''alimentation du pays : un repas sans elle n''est pas considéré comme complet. Sur les rives du lac, on l''accompagne de chambo, un tilapia endémique très apprécié, grillé ou frit et servi avec une sauce tomate.',
       ARRAY['500 g de farine de maïs blanc', '1,2 l d''eau', '2 poissons chambo (ou tilapias) vidés', '1 citron', '2 tomates', '1 oignon', '2 cuillères à soupe d''huile', 'Sel']::text[],
       ARRAY['Chauffer l''eau, y délayer une partie de la farine et porter à ébullition en remuant.', 'Ajouter le reste de la farine petit à petit en travaillant avec une spatule jusqu''à obtenir une pâte ferme et lisse.', 'Laisser cuire quelques minutes à couvert, puis façonner des portions avec une cuillère mouillée.', 'Entailler les poissons, les saler et les arroser de citron.', 'Les griller ou les frire jusqu''à ce que la peau soit croustillante.', 'Faire fondre l''oignon dans l''huile avec les tomates pour obtenir une sauce, et servir avec la nsima.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/f0065ac3-5a87-5eec-9092-fbe742795f7c.jpg']::text[], 'Photo : Geoff Gallice from Gainesville, FL, USA · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:Flickr_-_ggallice_-_Nsima_%5E_chambo.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MW' LIMIT 1) AND x.titre = 'Nsima et chambo' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MW' LIMIT 1), 'John Chilembwe', 'militaire_historique', 'Pasteur baptiste formé aux États-Unis, John Chilembwe fonda une mission et des écoles dans le sud du Nyassaland. En janvier 1915, révolté par le travail forcé et l''enrôlement des Africains dans la guerre, il mena un soulèvement contre l''ordre colonial et fut tué peu après ; il est honoré chaque 15 janvier.',
       1871, 1915,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/John_Chilembwe', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MW' LIMIT 1) AND x.nom_complet = 'John Chilembwe' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MW' LIMIT 1), 'Vera Chirwa', 'politique', 'Première femme avocate du pays, Vera Chirwa a participé au mouvement pour l''indépendance. Enlevée en 1981 avec son mari, elle passa douze ans en prison sous le régime de parti unique, puis consacra sa liberté à la défense des droits humains et du multipartisme.',
       1932, NULL,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Vera_Chirwa', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MW' LIMIT 1) AND x.nom_complet = 'Vera Chirwa' AND x.deleted_at IS NULL);

-- ── MZ ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MZ' LIMIT 1), 'Archipel de Bazaruto', 'Au large de Vilankulo, six îles faites de dunes de sable, de lagunes et de plages bordent l''océan Indien. Protégé par un parc national créé en 1971, l''archipel abrite l''une des dernières populations de dugongs de la côte est-africaine, ainsi que des tortues marines et des récifs coralliens très fréquentés par les plongeurs.', 'Vilankulo',
       -21.65, 35.45,
       'emblematique', 'plage', '/uploads/opportunite-afrique/photos/50e88775-923e-5982-bcdd-be21387d345f.jpg', 'Photo : Bjørn Christian Tørrissen · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Bazaruto-Island-East-Coast-From-South.jpg', 'https://fr.wikipedia.org/wiki/Archipel_de_Bazaruto'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MZ' LIMIT 1) AND x.nom = 'Archipel de Bazaruto' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MZ' LIMIT 1), 'Parc national de Gorongosa', 'Au sud de la vallée du Rift, ce parc de plaines inondables, de savanes et de forêts entoure le mont Gorongosa. Sa faune fut presque anéantie pendant la guerre civile, puis un vaste programme de restauration lancé en 2004 a fait revenir éléphants, buffles et lions, faisant du parc un exemple suivi de reconstruction écologique.', 'Province de Sofala',
       -18.766, 34.5,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/e159f78a-1efc-57aa-90a9-5e6be1ad9f93.jpg', 'Photo : Judy Gallagher · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:African_Elephant_-_Loxodonta_africana,_Gorongosa_National_Park,_Mozambique_(45969912001).jpg', 'https://fr.wikipedia.org/wiki/Parc_national_de_Gorongosa'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MZ' LIMIT 1) AND x.nom = 'Parc national de Gorongosa' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MZ' LIMIT 1), 'Matapa', 'Sud et centre du Mozambique, notamment Maputo et Inhambane', 'La matapa est un ragoût de jeunes feuilles de manioc pilées, cuites lentement dans du lait de coco avec des cacahuètes moulues. Souvent enrichie de crevettes ou de crabe sur la côte, elle se sert avec du riz ou de la chima, la bouillie de maïs locale.',
       ARRAY['500 g de feuilles de manioc pilées (fraîches ou surgelées)', '200 g d''arachides grillées moulues', '40 cl de lait de coco', '1 oignon', '3 gousses d''ail', '300 g de crevettes décortiquées (facultatif)', 'Sel']::text[],
       ARRAY['Piler ou mixer finement les feuilles de manioc si elles sont entières.', 'Les cuire dans un peu d''eau salée avec l''oignon et l''ail hachés pendant 30 minutes.', 'Ajouter les arachides moulues et la moitié du lait de coco en remuant.', 'Laisser mijoter à feu doux encore 30 minutes, en ajoutant le reste du lait de coco au fur et à mesure.', 'Incorporer les crevettes en fin de cuisson et cuire 5 minutes.', 'Servir chaud avec du riz blanc ou de la chima.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/a2562388-7c6a-59f3-bdd0-1a43a4c614c0.jpg']::text[], 'Photo : PrestigiousSwazi · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Matapa.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MZ' LIMIT 1) AND x.titre = 'Matapa' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MZ' LIMIT 1), 'Mia Couto', 'artiste_autre', 'Né à Beira, António Emílio Leite Couto, dit Mia Couto, est biologiste de formation et l''écrivain lusophone le plus traduit de son pays. Ses romans, dont « Terre somnambule », mêlent la guerre, les mythes et une langue réinventée ; il a reçu le prix Camões en 2013 et le Neustadt en 2014.',
       1955, NULL,
       '/uploads/opportunite-afrique/photos/dd729660-6a26-58ee-8e9b-a0463a6f77e4.jpg', 'Photo : Ji-Elle · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Mia_Couto-FIG_2022.jpg', 'https://fr.wikipedia.org/wiki/Mia_Couto', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MZ' LIMIT 1) AND x.nom_complet = 'Mia Couto' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MZ' LIMIT 1), 'Maria Mutola', 'sportif', 'Née à Maputo et repérée d''abord comme footballeuse, Maria Mutola a dominé le 800 mètres pendant plus d''une décennie. Championne olympique à Sydney en 2000, trois fois championne du monde en plein air et sept fois en salle, elle a pris part à six Jeux olympiques de suite.',
       1972, NULL,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Maria_Mutola', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'MZ' LIMIT 1) AND x.nom_complet = 'Maria Mutola' AND x.deleted_at IS NULL);

-- ── NA ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NA' LIMIT 1), 'Sossusvlei', 'Au cœur du parc Namib-Naukluft, ce bassin d''argile blanche est cerné par certaines des plus hautes dunes du monde, d''un rouge orangé que le soleil rasant rend spectaculaire. La dune 45, au bord de la route d''accès, est l''une des plus gravies ; la mer de sable du Namib est inscrite au patrimoine mondial depuis 2013.', 'Sesriem',
       -24.733, 15.467,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/9ec97d16-45f9-5763-aebe-eb75cbf178e6.jpg', 'Photo : Giles Laurent · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:006_Dune_45_in_Sossusvlei_at_sunrise_Photo_by_Giles_Laurent.jpg', 'https://fr.wikipedia.org/wiki/Sossusvlei'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NA' LIMIT 1) AND x.nom = 'Sossusvlei' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NA' LIMIT 1), 'Canyon de la Fish River', 'Creusé par la rivière Fish dans un plateau aride du sud du pays, ce canyon s''étire sur environ 160 km et atteint par endroits 550 mètres de profondeur, ce qui en fait l''un des plus grands au monde. Un sentier de randonnée de plusieurs jours en suit le fond, praticable seulement pendant l''hiver austral.', 'Hobas (région de Karas)',
       -27.7187, 17.5786,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/8caf7cff-b11f-5f6a-b188-f9fea28a81cd.jpg', 'Photo : Thomas Schoch · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Fish_River_Canyon_Namibia.jpg', 'https://fr.wikipedia.org/wiki/Canyon_de_la_rivière_Fish'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NA' LIMIT 1) AND x.nom = 'Canyon de la Fish River' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NA' LIMIT 1), 'Kapana', 'Windhoek et les villes du centre et du nord de la Namibie', 'Né dans les marchés du quartier de Katutura, à Windhoek, le kapana désigne de petits morceaux de bœuf grillés sur place et vendus au détail. On les trempe dans un mélange d''épices au piment et on les mange debout, entre amis, avec une salsa de tomate et d''oignon.',
       ARRAY['1 kg de bœuf (rumsteck ou bavette)', '2 cuillères à soupe de sel grossier', '1 cuillère à soupe de piment en poudre', '1 cuillère à café de poivre', '2 tomates', '1 oignon', '1 piment frais', 'Le jus d''un citron']::text[],
       ARRAY['Couper la viande en petites lanières ou en cubes d''environ 3 cm.', 'Mélanger le sel, le piment en poudre et le poivre dans une coupelle.', 'Préparer la salsa en hachant tomates, oignon et piment frais, puis l''arroser de citron.', 'Allumer une braise vive et y griller la viande en la retournant souvent, sans la dessécher.', 'Servir la viande brûlante, à tremper dans le mélange d''épices et à accompagner de salsa.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/3f002316-df7e-5de8-9b88-7a41f3eefdf5.jpg']::text[], 'Photo : Fdimolloy · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Kapana_Braai.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NA' LIMIT 1) AND x.titre = 'Kapana' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NA' LIMIT 1), 'Hendrik Witbooi', 'militaire_historique', 'Chef des Nama et lettré, Hendrik Witbooi refusa longtemps la protection allemande, puis prit les armes en 1904 contre la domination coloniale. Il fut tué au combat en 1905 ; son journal et sa correspondance sont inscrits au registre Mémoire du monde de l''UNESCO, et son portrait figure sur les billets namibiens.',
       1830, 1905,
       '/uploads/opportunite-afrique/photos/f175aeb8-63c5-52dc-b426-5da0e628cc21.jpg', 'Photo : Unknown Unknown · CC BY-SA 3.0 de', 'https://commons.wikimedia.org/wiki/File:Bundesarchiv_Bild_146-1988-057-09,_Deutsch-S%C3%BCdwestafrika,_Hendrik_Witbooi.jpg', 'https://fr.wikipedia.org/wiki/Hendrik_Witbooi', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NA' LIMIT 1) AND x.nom_complet = 'Hendrik Witbooi' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NA' LIMIT 1), 'Christine Mboma', 'sportif', 'Sprinteuse originaire de la région du Kavango, Christine Mboma a remporté à 18 ans la médaille d''argent du 200 mètres aux Jeux olympiques de Tokyo, en battant le record du monde junior. La même année, elle a remporté la finale de la Ligue de diamant sur la distance.',
       2003, NULL,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Christine_Mboma', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'NA' LIMIT 1) AND x.nom_complet = 'Christine Mboma' AND x.deleted_at IS NULL);

-- ── SZ ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SZ' LIMIT 1), 'Réserve de Mlilwane', 'Créée en 1961 sur l''ancienne ferme familiale du défenseur de la nature Ted Reilly, Mlilwane est la plus ancienne aire protégée d''Eswatini. Entre collines granitiques et lacs, zèbres, impalas, nyalas et phacochères s''y laissent approcher à pied, à vélo ou à cheval, à quelques kilomètres seulement de la capitale Mbabane.', 'Vallée d''Ezulwini',
       -26.47, 31.2,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/5cd72df0-25cb-5371-ba9c-b8077f717f59.jpg', 'Photo : Bernard Gagnon · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Lake_in_Mlilwane_Wildlife_Sanctuary.jpg', 'https://en.wikipedia.org/wiki/Mlilwane_Wildlife_Sanctuary'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SZ' LIMIT 1) AND x.nom = 'Réserve de Mlilwane' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SZ' LIMIT 1), 'Parc national royal de Hlane', 'Ancien domaine de chasse royal, Hlane est la plus grande aire protégée d''Eswatini, dans les savanes basses de l''est. Placé sous la protection du roi, le parc abrite des lions, des éléphants et des rhinocéros blancs, que l''on observe souvent autour du point d''eau du camp principal.', 'Simunye (région de Lubombo)',
       -26.25, 31.88,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/b4e0200f-b7e1-5e84-99c7-8e2098095415.jpg', 'Photo : Bernard DUPONT from FRANCE · CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:White_Rhinos_(Ceratotherium_simum)_coming_to_drink_..._(32496541735).jpg', 'https://fr.wikipedia.org/wiki/Parc_national_royal_de_Hlane'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SZ' LIMIT 1) AND x.nom = 'Parc national royal de Hlane' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SZ' LIMIT 1), 'Sishwala', 'Eswatini', 'Le sishwala est une bouillie épaisse de farine de maïs, parfois cuite avec des haricots, que l''on mange à presque tous les repas. Il accompagne la viande, les légumes-feuilles ou le lait caillé, l''emasi, une association qui reste au cœur de la cuisine familiale swazie.',
       ARRAY['500 g de farine de maïs', '1,2 l d''eau', '1 cuillère à café de sel', '200 g de haricots rouges cuits (facultatif)', '50 cl d''emasi (lait caillé) pour servir', '1 cuillère à soupe de beurre (facultatif)']::text[],
       ARRAY['Porter l''eau salée à ébullition.', 'Verser la moitié de la farine en pluie en remuant pour éviter les grumeaux.', 'Laisser cuire 5 minutes, puis ajouter le reste de la farine en travaillant fermement.', 'Incorporer les haricots cuits si on le souhaite.', 'Couvrir et cuire à feu doux 20 minutes en remuant de temps en temps.', 'Servir chaud avec de la viande en sauce, ou froid avec de l''emasi.']::text[],
       '{}'::text[], NULL, NULL, auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SZ' LIMIT 1) AND x.titre = 'Sishwala' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SZ' LIMIT 1), 'Labotsibeni Mdluli', 'politique', 'Reine mère puis régente de 1899 à 1921 pendant la minorité de son petit-fils Sobhuza II, Labotsibeni Mdluli défendit les terres swazies face aux concessions accordées aux colons. Elle encouragea l''instruction des jeunes Swazis et apporta son soutien au Congrès national indigène sud-africain, l''ancêtre de l''ANC.',
       1859, 1925,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Labotsibeni_Mdluli', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SZ' LIMIT 1) AND x.nom_complet = 'Labotsibeni Mdluli' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SZ' LIMIT 1), 'Sobhuza II', 'politique', 'Proclamé roi alors qu''il n''avait que quelques mois, en 1899, Sobhuza II régna jusqu''à sa mort en 1982, l''un des plus longs règnes connus. Il mena le combat pour récupérer les terres concédées aux colons, conduisit le pays à l''indépendance en 1968 et s''attacha à préserver les institutions et les cérémonies swazies.',
       1899, 1982,
       '/uploads/opportunite-afrique/photos/61e36f26-1f64-5c2e-86c1-8ae61ae4791f.jpg', 'Photo : Alfred Neville Lewis · Domaine public', 'https://commons.wikimedia.org/wiki/File:Sobhuza_II.jpg', 'https://fr.wikipedia.org/wiki/Sobhuza_II', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SZ' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SZ' LIMIT 1) AND x.nom_complet = 'Sobhuza II' AND x.deleted_at IS NULL);

-- ── ZA ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZA' LIMIT 1), 'Canyon de la Blyde River', 'Long d''environ 26 km et profond de plusieurs centaines de mètres, ce canyon de grès rouge entaille l''escarpement du Drakensberg oriental. Ses falaises couvertes de végétation subtropicale, ses huttes de roche appelées Three Rondavels et le lac du barrage de la Blyde en font l''un des plus grands canyons verdoyants du monde.', 'Graskop (Mpumalanga)',
       -24.6661, 30.8147,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/dc3fb25f-761d-511a-8c82-6f5b96a40ed6.jpg', 'Photo : Claidheamhmor · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:The_Three_Rondavels,_Blyde_River_Canyon.jpg', 'https://fr.wikipedia.org/wiki/Blyde_River_Canyon'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZA' LIMIT 1) AND x.nom = 'Canyon de la Blyde River' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZA' LIMIT 1), 'Cap de Bonne-Espérance', 'Promontoire rocheux à l''extrémité de la péninsule du Cap, il fut doublé en 1488 par le navigateur portugais Bartolomeu Dias, ouvrant la route maritime vers l''Inde. Contrairement à une idée répandue, ce n''est pas le point le plus austral d''Afrique, qui est le cap des Aiguilles ; le site fait partie du parc national de la Montagne de la Table.', 'Péninsule du Cap',
       -34.3583, 18.4758,
       'emblematique', 'site_naturel', '/uploads/opportunite-afrique/photos/44cef77f-866c-56cf-b0c2-4850592ce062.jpg', 'Photo : Satdeep Gill · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:A_view_from_Cape_of_Good_Hope.jpg', 'https://fr.wikipedia.org/wiki/Cap_de_Bonne-Espérance'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZA' LIMIT 1) AND x.nom = 'Cap de Bonne-Espérance' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZA' LIMIT 1), 'Bobotie', 'Toute l''Afrique du Sud, en particulier la province du Cap-Occidental', 'Le bobotie est un gratin de viande hachée épicée au curry, adoucie de fruits secs et couverte d''une crème aux œufs. Il est associé à la cuisine des Malais du Cap, descendants de personnes amenées d''Asie du Sud-Est à l''époque de la colonie néerlandaise, et se sert avec un riz jaune.',
       ARRAY['1 kg de bœuf ou d''agneau haché', '2 oignons', '2 tranches de pain trempées dans 25 cl de lait', '2 cuillères à soupe de poudre de curry', '1 cuillère à café de curcuma', '3 cuillères à soupe de chutney de fruits', '50 g de raisins secs', '2 œufs', '4 feuilles de laurier', '2 cuillères à soupe d''huile']::text[],
       ARRAY['Faire revenir les oignons dans l''huile, ajouter le curry et le curcuma.', 'Ajouter la viande et la faire dorer en l''émiettant.', 'Essorer le pain en gardant le lait, puis l''incorporer à la viande avec le chutney et les raisins secs.', 'Verser le tout dans un plat à gratin et tasser légèrement.', 'Battre les œufs avec le lait réservé et verser sur la viande.', 'Planter les feuilles de laurier sur le dessus et cuire au four à 180 °C environ 35 minutes, jusqu''à ce que la crème soit prise et dorée.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/45b63463-8d4d-5100-8bbf-1c925365b3a2.jpg']::text[], 'Photo : Bli · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Bobootie_2.JPG', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZA' LIMIT 1) AND x.titre = 'Bobotie' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZA' LIMIT 1), 'Nelson Mandela', 'politique', 'Avocat et dirigeant du Congrès national africain, Nelson Mandela passa vingt-sept ans en prison pour son combat contre l''apartheid. Libéré en 1990, il négocia la fin du régime ségrégationniste, partagea le prix Nobel de la paix en 1993 et devint en 1994 le premier président élu au suffrage universel de son pays.',
       1918, 2013,
       '/uploads/opportunite-afrique/photos/279310d9-67c1-57c6-8774-49d5bf9a4af5.jpg', 'Photo : Kingkongphoto & www.celebrity-photos.com from Laurel · CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:Nelson_Mandela_1994.jpg', 'https://fr.wikipedia.org/wiki/Nelson_Mandela', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZA' LIMIT 1) AND x.nom_complet = 'Nelson Mandela' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZA' LIMIT 1), 'Miriam Makeba', 'artiste_musicien', 'Chanteuse née à Johannesburg, surnommée « Mama Africa », Miriam Makeba a fait connaître au monde entier les musiques d''Afrique australe, de « Pata Pata » au « Click Song ». Privée de son passeport pour son engagement contre l''apartheid, elle vécut trente ans en exil et reçut en 1966 un Grammy Award avec Harry Belafonte.',
       1932, 2008,
       '/uploads/opportunite-afrique/photos/70f97684-0456-5269-8e08-040aa7a83d72.jpg', 'Photo : Rob Mieremet · Domaine public', 'https://commons.wikimedia.org/wiki/File:Miriam_Makeba_(1969).jpg', 'https://fr.wikipedia.org/wiki/Miriam_Makeba', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZA' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZA' LIMIT 1) AND x.nom_complet = 'Miriam Makeba' AND x.deleted_at IS NULL);

-- ── ZM ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZM' LIMIT 1), 'Chutes Victoria', 'Sur le Zambèze, à la frontière avec le Zimbabwe, le fleuve s''engouffre sur près de 1,7 km de large dans une faille d''une centaine de mètres de profondeur. Les populations locales l''appellent Mosi-oa-Tunya, « la fumée qui gronde », à cause du nuage d''embruns visible de loin ; le site est inscrit au patrimoine mondial depuis 1989.', 'Livingstone',
       -17.9244, 25.8567,
       'emblematique', 'mer_riviere', '/uploads/opportunite-afrique/photos/6e4243da-2703-55a3-b3a2-bad3db375d56.jpg', 'Photo : Diego Delso · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Cataratas_Victoria,_Zambia-Zimbabue,_2018-07-27,_DD_05.jpg', 'https://fr.wikipedia.org/wiki/Chutes_Victoria'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZM' LIMIT 1) AND x.nom = 'Chutes Victoria' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZM' LIMIT 1), 'Parc national de South Luangwa', 'Dans la vallée de la rivière Luangwa, prolongement du grand rift africain, ce parc concentre une faune remarquable : éléphants, hippopotames, léopards, lions et girafes de Thornicroft, une sous-espèce propre à la vallée. C''est ici que le défenseur de la nature Norman Carr a popularisé, dans les années 1950, le safari à pied.', 'Mfuwe',
       -13.1, 31.6,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/db2d49ce-7063-5e07-8de6-0e319d9b51d6.jpg', 'Photo : Geoff Gallice · CC BY 2.0', 'https://commons.wikimedia.org/wiki/File:Loxodonta_africana_South_Luangwa_National_Park_(1).jpg', 'https://en.wikipedia.org/wiki/South_Luangwa_National_Park'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZM' LIMIT 1) AND x.nom = 'Parc national de South Luangwa' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZM' LIMIT 1), 'Nshima et ifisashi', 'Toute la Zambie', 'La nshima, bouillie très ferme de maïs blanc, est l''aliment de base de la Zambie : on la façonne en boulettes avec la main droite pour saisir les accompagnements. L''ifisashi, des légumes-feuilles cuits dans une sauce aux arachides, en est l''un des compagnons les plus courants.',
       ARRAY['500 g de farine de maïs blanc (mealie meal)', '1,2 l d''eau', '500 g d''épinards, de chou ou de feuilles de citrouille', '150 g d''arachides grillées moulues', '1 oignon', '2 tomates', 'Sel']::text[],
       ARRAY['Délayer un tiers de la farine dans l''eau froide puis porter à ébullition en remuant.', 'Laisser frémir quelques minutes, puis ajouter le reste de la farine en travaillant fermement avec une spatule en bois.', 'Couvrir et cuire encore quelques minutes jusqu''à obtenir une pâte épaisse et lisse.', 'Pour l''ifisashi, cuire l''oignon et les tomates dans un peu d''eau, ajouter les arachides moulues.', 'Incorporer les feuilles émincées et laisser mijoter 15 minutes en remuant.', 'Servir la nshima façonnée en portions avec l''ifisashi.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/f83e37a1-1d27-5d67-b093-6b2c2514c2a6.jpg']::text[], 'Photo : Vicmwafu · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Nsima.JPG', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZM' LIMIT 1) AND x.titre = 'Nshima et ifisashi' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZM' LIMIT 1), 'Kenneth Kaunda', 'politique', 'Instituteur devenu figure de la lutte pour l''indépendance, Kenneth Kaunda fut le premier président de la Zambie, de 1964 à 1991. Il soutint les mouvements de libération des pays voisins, puis accepta le retour au multipartisme et sa défaite électorale ; il s''engagea ensuite contre le sida.',
       1924, 2021,
       '/uploads/opportunite-afrique/photos/47e70f63-7fa1-5987-85bb-89c098c4c7d8.jpg', 'Photo : Unknown photographer · Domaine public', 'https://commons.wikimedia.org/wiki/File:Kenneth_David_Kaunda.jpg', 'https://fr.wikipedia.org/wiki/Kenneth_Kaunda', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZM' LIMIT 1) AND x.nom_complet = 'Kenneth Kaunda' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZM' LIMIT 1), 'Barbra Banda', 'sportif', 'Attaquante née à Lusaka, Barbra Banda a marqué deux triplés lors des Jeux olympiques de Tokyo, puis un troisième à Paris en 2024, un record dans le football féminin olympique. Capitaine de la sélection nationale, elle a remporté le championnat américain avec Orlando en 2024.',
       2000, NULL,
       '/uploads/opportunite-afrique/photos/4c22055d-0298-55e2-8057-d54629b7db33.jpg', 'Photo : Steffen Prößdorf · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:2023-07-07_Fussball,_Frauen,_L%C3%A4nderspiel,_Deutschland_-_Sambia_1DX_6960_by_Stepro.jpg', 'https://fr.wikipedia.org/wiki/Barbra_Banda', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZM' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZM' LIMIT 1) AND x.nom_complet = 'Barbra Banda' AND x.deleted_at IS NULL);

-- ── ZW ──
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZW' LIMIT 1), 'Parc national de Mana Pools', 'Sur la rive sud du Zambèze, d''anciens bras du fleuve forment des mares permanentes qui attirent, à la saison sèche, éléphants, hippopotames, buffles et lions. Le parc, que l''on peut découvrir en canoë ou à pied, est inscrit au patrimoine mondial depuis 1984 avec les zones de safari voisines de Sapi et Chewore.', 'Province du Mashonaland occidental',
       -15.8194, 29.4081,
       'emblematique', 'parc_naturel', '/uploads/opportunite-afrique/photos/c3b1e07f-17d5-58ca-8b2f-9ab85f185ecc.jpg', 'Photo : Babakathy · CC0', 'https://commons.wikimedia.org/wiki/File:Island_in_the_Zambezi_River_at_Mana_Pools_National_Park.jpg', 'https://fr.wikipedia.org/wiki/Parc_national_de_Mana_Pools'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZW' LIMIT 1) AND x.nom = 'Parc national de Mana Pools' AND x.deleted_at IS NULL);
INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,
       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZW' LIMIT 1), 'Collines de Matobo', 'Au sud de Bulawayo, l''érosion a sculpté le granite en dômes et en empilements de blocs en équilibre, les kopjes. Leurs abris rocheux conservent l''une des plus fortes concentrations de peintures rupestres d''Afrique australe, et le site, encore lieu de culte, est inscrit au patrimoine mondial depuis 2003 ; le parc protège aussi des rhinocéros.', 'Bulawayo',
       -20.55, 28.508,
       'emblematique', 'relief_naturel', '/uploads/opportunite-afrique/photos/b6b5d8d9-0170-591d-a84c-2d96be601b7a.jpg', 'Photo : Susan Adams · CC BY-SA 2.0', 'https://commons.wikimedia.org/wiki/File:Balancing_Rocks_in_Matopos_National_Park.jpg', 'https://fr.wikipedia.org/wiki/Parc_national_de_Matobo'
 WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZW' LIMIT 1) AND x.nom = 'Collines de Matobo' AND x.deleted_at IS NULL);
INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,
       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZW' LIMIT 1), 'Sadza', 'Tout le Zimbabwe', 'Le sadza est une bouillie ferme de farine de maïs blanc, aliment de base de la plupart des foyers. On le façonne avec les doigts pour saisir les accompagnements, haricots, légumes-feuilles ou nyama, un ragoût de bœuf à la tomate : sadza ne nyama est sans doute le repas le plus emblématique du pays.',
       ARRAY['500 g de farine de maïs blanc', '1,2 l d''eau', '800 g de bœuf en morceaux', '1 oignon', '2 tomates', '1 cube de bouillon', '2 cuillères à soupe d''huile', 'Sel']::text[],
       ARRAY['Faire dorer la viande dans l''huile, ajouter l''oignon puis les tomates concassées.', 'Ajouter le bouillon et un peu d''eau, puis laisser mijoter une heure et demie.', 'Pour le sadza, délayer un peu de farine dans l''eau froide et porter à ébullition en remuant.', 'Ajouter le reste de la farine progressivement en travaillant jusqu''à obtenir une pâte ferme.', 'Couvrir et laisser cuire 5 minutes à feu doux.', 'Servir le sadza en portions avec le ragoût de bœuf et des légumes-feuilles.']::text[],
       ARRAY['/uploads/opportunite-afrique/photos/a17fccb3-4eff-5714-9d5b-50c061cc6bee.jpg']::text[], 'Photo : Gody Mago · CC BY-SA 4.0', 'https://commons.wikimedia.org/wiki/File:Sadza_and_Beans.jpg', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZW' LIMIT 1) AND x.titre = 'Sadza' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZW' LIMIT 1), 'Tsitsi Dangarembga', 'artiste_autre', 'Romancière et cinéaste née à Mutoko, Tsitsi Dangarembga est la première Zimbabwéenne noire à avoir publié un roman en anglais, « À fleur de peau » (Nervous Conditions, 1988). Elle a poursuivi cette fresque dans une trilogie et reçu en 2021 le prix de la paix des libraires allemands.',
       1959, NULL,
       '/uploads/opportunite-afrique/photos/4045b8ea-beec-5bbc-9054-d05ae0ee7068.jpg', 'Photo : David Clarke, Ayebia Clarke Publishing Ltd · CC BY-SA 3.0', 'https://commons.wikimedia.org/wiki/File:Tsitsi_Dangarembga_2006-11.jpg', 'https://fr.wikipedia.org/wiki/Tsitsi_Dangarembga', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZW' LIMIT 1) AND x.nom_complet = 'Tsitsi Dangarembga' AND x.deleted_at IS NULL);
INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,
       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)
SELECT (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZW' LIMIT 1), 'Thomas Mapfumo', 'artiste_musicien', 'Surnommé « le Lion du Zimbabwe », Thomas Mapfumo a créé la musique chimurenga en transposant à la guitare électrique les motifs de la mbira. Ses chansons ont accompagné la lutte de libération dans les années 1970, et il a poursuivi une carrière internationale depuis les États-Unis.',
       1945, NULL,
       NULL, NULL, NULL, 'https://fr.wikipedia.org/wiki/Thomas_Mapfumo', auteur.id
  FROM auteur WHERE (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZW' LIMIT 1) IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x
   WHERE x.fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZW' LIMIT 1) AND x.nom_complet = 'Thomas Mapfumo' AND x.deleted_at IS NULL);

-- ── Vraies photos pour les objets déjà en base (absentes ou factices) ──
UPDATE country_profile.site_touristique SET image_url = '/uploads/opportunite-afrique/photos/6f13fe7a-636a-5e60-ace6-ed2679bd2640.jpg', credit_photo = 'Photo : Fawaz.tairou · CC BY-SA 4.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:%C3%8Ele_de_Gor%C3%A9e_vue_de_la_chaloupe_15.jpg'
 WHERE fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SN' LIMIT 1) AND nom = 'Île de Gorée' AND deleted_at IS NULL
   AND (image_url IS NULL OR image_url IN ('/uploads/opportunite-afrique/photos/test-jeu-site.jpg', '/uploads/opportunite-afrique/photos/test-jeu-plat.jpg', '/uploads/opportunite-afrique/photos/introuvable.jpg'));
UPDATE country_profile.site_touristique SET image_url = '/uploads/opportunite-afrique/photos/efad9f5f-17ad-5cb1-8199-c224b775eb45.jpg', credit_photo = 'Photo : Issiaga0 · CC BY-SA 4.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Lac_Retba_S%C3%A9n%C3%A9gal_01.jpg'
 WHERE fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SN' LIMIT 1) AND nom = 'Lac Rose (Retba)' AND deleted_at IS NULL
   AND (image_url IS NULL OR image_url IN ('/uploads/opportunite-afrique/photos/test-jeu-site.jpg', '/uploads/opportunite-afrique/photos/test-jeu-plat.jpg', '/uploads/opportunite-afrique/photos/introuvable.jpg'));
UPDATE country_profile.site_touristique SET image_url = '/uploads/opportunite-afrique/photos/e361471f-c61c-594f-9c2b-99eafe181fc9.jpg', credit_photo = 'Photo : BluesyPete · CC BY-SA 3.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:MaliDjenn%C3%A9Mosqu%C3%A9e.JPG'
 WHERE fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ML' LIMIT 1) AND nom = 'Grande mosquée de Djenné' AND deleted_at IS NULL
   AND (image_url IS NULL OR image_url IN ('/uploads/opportunite-afrique/photos/test-jeu-site.jpg', '/uploads/opportunite-afrique/photos/test-jeu-plat.jpg', '/uploads/opportunite-afrique/photos/introuvable.jpg'));
UPDATE country_profile.site_touristique SET image_url = '/uploads/opportunite-afrique/photos/96530f62-adb4-5f42-9635-fb5448d21f15.jpg', credit_photo = 'Photo : upyernoz · CC BY 2.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Djinguereber_Mosque,_Timbuktu.jpg'
 WHERE fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ML' LIMIT 1) AND nom = 'Tombouctou' AND deleted_at IS NULL
   AND (image_url IS NULL OR image_url IN ('/uploads/opportunite-afrique/photos/test-jeu-site.jpg', '/uploads/opportunite-afrique/photos/test-jeu-plat.jpg', '/uploads/opportunite-afrique/photos/introuvable.jpg'));
UPDATE country_profile.site_touristique SET image_url = '/uploads/opportunite-afrique/photos/1ed712db-23a6-5347-b63b-f1dfdcfab789.jpg', credit_photo = 'Photo : Janice Bell · CC BY-SA 4.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Great-zim-aerial-looking-West.JPG'
 WHERE fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZW' LIMIT 1) AND nom = 'Grand Zimbabwe' AND deleted_at IS NULL
   AND (image_url IS NULL OR image_url IN ('/uploads/opportunite-afrique/photos/test-jeu-site.jpg', '/uploads/opportunite-afrique/photos/test-jeu-plat.jpg', '/uploads/opportunite-afrique/photos/introuvable.jpg'));
UPDATE country_profile.site_touristique SET image_url = '/uploads/opportunite-afrique/photos/6e94b4f0-47f1-56f6-81d3-4eb2fddedbd6.jpg', credit_photo = 'Photo : Bernard Gagnon · CC BY-SA 3.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Bete_Giyorgis_01.jpg'
 WHERE fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ET' LIMIT 1) AND nom = 'Églises rupestres de Lalibela' AND deleted_at IS NULL
   AND (image_url IS NULL OR image_url IN ('/uploads/opportunite-afrique/photos/test-jeu-site.jpg', '/uploads/opportunite-afrique/photos/test-jeu-plat.jpg', '/uploads/opportunite-afrique/photos/introuvable.jpg'));
UPDATE country_profile.site_touristique SET image_url = '/uploads/opportunite-afrique/photos/f08387cd-d518-5441-826f-bc1a6a07820f.jpg', credit_photo = 'Photo : Blaizo 237 · CC BY-SA 4.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Mount_Cameroon_from_douala_Cameroon.jpg'
 WHERE fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CM' LIMIT 1) AND nom = 'Mont Cameroun' AND deleted_at IS NULL
   AND (image_url IS NULL OR image_url IN ('/uploads/opportunite-afrique/photos/test-jeu-site.jpg', '/uploads/opportunite-afrique/photos/test-jeu-plat.jpg', '/uploads/opportunite-afrique/photos/introuvable.jpg'));
UPDATE country_profile.site_touristique SET image_url = '/uploads/opportunite-afrique/photos/a9217d2c-d7e9-57a9-a09c-359cc87f98eb.jpg', credit_photo = 'Photo : Didierwiki · CC0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Basilique_notre_Dame_de_la_Paix_de_Yamoussoukro_9.jpg'
 WHERE fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CI' LIMIT 1) AND nom = 'Basilique Notre-Dame de la Paix' AND deleted_at IS NULL
   AND (image_url IS NULL OR image_url IN ('/uploads/opportunite-afrique/photos/test-jeu-site.jpg', '/uploads/opportunite-afrique/photos/test-jeu-plat.jpg', '/uploads/opportunite-afrique/photos/introuvable.jpg'));
UPDATE country_profile.site_touristique SET image_url = '/uploads/opportunite-afrique/photos/2d463f9e-71ae-5394-ba98-5b825303453e.jpg', credit_photo = 'Photo : Dietmar Rabich · CC BY-SA 4.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Cape_Town_(ZA),_Table_Mountain_--_2024_--_2762%2B64%2B66%2B68%2B70%2B72.jpg'
 WHERE fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'ZA' LIMIT 1) AND nom = 'Montagne de la Table' AND deleted_at IS NULL
   AND (image_url IS NULL OR image_url IN ('/uploads/opportunite-afrique/photos/test-jeu-site.jpg', '/uploads/opportunite-afrique/photos/test-jeu-plat.jpg', '/uploads/opportunite-afrique/photos/introuvable.jpg'));
UPDATE country_profile.recette_culinaire SET images = ARRAY['/uploads/opportunite-afrique/photos/34acc562-01ee-5f05-a245-e41b9de90892.jpg'], credit_photo = 'Photo : KVDP · Domaine public',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Thieboudienne.JPG'
 WHERE fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'SN' LIMIT 1) AND titre = 'Thiéboudienne' AND deleted_at IS NULL
   AND (cardinality(images) = 0 OR images[1] IN ('/uploads/opportunite-afrique/photos/test-jeu-site.jpg', '/uploads/opportunite-afrique/photos/test-jeu-plat.jpg', '/uploads/opportunite-afrique/photos/introuvable.jpg'));
UPDATE country_profile.recette_culinaire SET images = ARRAY['/uploads/opportunite-afrique/photos/fca22cc1-4fe9-5e9f-8601-ea0f574637ab.jpg'], credit_photo = 'Photo : Zak Le Messager · CC BY-SA 4.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Atti%C3%A9k%C3%A9-poissons.jpg'
 WHERE fiche_pays_id = (SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id WHERE UPPER(p.code_iso2) = 'CI' LIMIT 1) AND titre = 'Attiéké poisson braisé' AND deleted_at IS NULL
   AND (cardinality(images) = 0 OR images[1] IN ('/uploads/opportunite-afrique/photos/test-jeu-site.jpg', '/uploads/opportunite-afrique/photos/test-jeu-plat.jpg', '/uploads/opportunite-afrique/photos/introuvable.jpg'));

-- ── Épreuves photo déjà dérivées d'une photo factice ──
-- L'empreinte d'une source ne compte pas sa photo : l'épreuve dérivée de
-- `test-jeu-site.jpg` resterait servie avec l'image factice. Une épreuve photo
-- dérivée SANS crédit, dont la source porte désormais une photo créditée, prend
-- cette photo (nom opaque) et son crédit.
UPDATE jeu.epreuve e
   SET media_url = st.image_url, media_credit = st.credit_photo, media_source_url = st.source_photo_url
  FROM country_profile.site_touristique st
 WHERE e.type_source = 'site_touristique' AND e.source_id = st.id AND e.forme = 'photo_site'
   AND e.origine = 'derivee' AND e.media_credit IS NULL
   AND st.credit_photo IS NOT NULL AND st.image_url IS NOT NULL;
UPDATE jeu.epreuve e
   SET media_url = rc.images[1], media_credit = rc.credit_photo, media_source_url = rc.source_photo_url
  FROM country_profile.recette_culinaire rc
 WHERE e.type_source = 'recette_culinaire' AND e.source_id = rc.id AND e.forme = 'photo_recette'
   AND e.origine = 'derivee' AND e.media_credit IS NULL
   AND rc.credit_photo IS NOT NULL AND cardinality(rc.images) > 0;

COMMIT;
