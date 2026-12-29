-- ============================================================================
-- 035 : Librafrica, les 30 titres relevés (GÉNÉRÉ, ne pas modifier)
-- ============================================================================
-- Source : seeds/outils/librafrica_travaux.json
-- Outil  : node seeds/outils/generer_035_librafrica.mjs
--
-- Tous en BROUILLON : seul l'auteur met son travail en ligne. Rejouable : un
-- titre déjà présent, même corrigé, n'est ni réécrit ni doublé.
-- Exige un compte administrateur. Suppose la migration 105.
-- ============================================================================

DO $librafrica$
DECLARE
    v_admin UUID;
    v_id    UUID;
    v_cote  TEXT;
BEGIN
    SELECT u.id INTO v_admin
      FROM iam.utilisateur u
      JOIN iam.utilisateur_role ur ON ur.utilisateur_id = u.id
      JOIN iam.role r ON r.id = ur.role_id
     WHERE r.slug IN ('super_admin', 'admin') AND u.deleted_at IS NULL
     ORDER BY u.created_at LIMIT 1;
    IF v_admin IS NULL THEN
        RAISE EXCEPTION 'Aucun compte administrateur pour tenir les fiches';
    END IF;

    -- CD 711 MAK 2013
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'ravins-kinshasa') THEN
        SELECT media_content.librafrica_cote('cd', 'communication', 'ville', 'Fils Makanzu et cinq co-auteurs', 2013) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'ravins-kinshasa', 'releve', 'brouillon', v_admin, 'librafrica-ravins-kinshasa', NULL, 'Fils Makanzu et cinq co-auteurs', '', ty.nom, 'lecture_seule',
             'Les villes d’Afrique centrale balafrées par l’érosion ravinante : inventaire cartographique et impact socio-économique à Kinshasa (RDC)', 'Les ravins de Kinshasa', 'Fils Makanzu et cinq co-auteurs', 2013, ty.cle, 'ville', v_cote, 'html', 'ville', 'Kinshasa', 517.8, 475.1,
             'Liège', 'ORBi, Université de Liège', 'https://orbi.uliege.be/handle/2268/156890', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             'La ville haute de Kinshasa se creuse. Les ravins menacent les maisons et les rues.', '308 ravins comptés sur des images de 2006 et 2007, soit 95 km au total. 95 % sont liés aux aménagements : routes, caniveaux, bassins qui débordent.', 'Avant de tracer une rue ou un caniveau sur une pente de sable, demander où ira l’eau.', 'Images de 2006 et 2007. Le nombre a changé depuis.', '{"q":"Combien de ravins dans la ville haute de Kinshasa, sur les images de 2006 et 2007 ?","min":0,"max":600,"pas":1,"r":308,"tol":60,"u":"ravins"}'::JSONB
          FROM media_content.librafrica_type ty WHERE ty.cle = 'communication'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'CD', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'mairie', 'Avant de tracer une rue en pente, exiger le trajet de l’eau.'),
            (v_id, 'admin', 'Croiser la carte des ravins avec les permis de construire.'),
            (v_id, 'dev', 'Commencer par l’eau des rues, pas par le trou.'),
            (v_id, 'asso', 'Repérer où l’eau se rassemble dans le quartier quand il pleut.');
    END IF;

    -- CD 711 COU 2023
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'ravins-satellite') THEN
        SELECT media_content.librafrica_cote('cd', 'master', 'ville', 'Louise Courbe', 2023) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'ravins-satellite', 'releve', 'brouillon', v_admin, 'librafrica-ravins-satellite', NULL, 'Louise Courbe', '', ty.nom, 'lecture_seule',
             'Étude du développement des ravins urbains à Kinshasa à l’aide d’images satellites', 'Prévoir un ravin', 'Louise Courbe', 2023, ty.cle, 'ville', v_cote, 'pdf', 'ville', 'Kinshasa', 517.8, 475.1,
             'Liège', 'MatheO, Université de Liège', 'https://matheo.uliege.be/bitstream/2268.2/18671/15/Memoire_Louise_Courbe.pdf', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             'Chaque année, de nouveaux ravins s’ouvrent à Kinshasa, et les anciens grandissent.', 'L’eau de pluie se concentre le long des rues et des chemins. La taille d’un ravin se prévoit avec son âge et la pluie tombée au-delà de 13 mm.', 'Noter les grosses pluies et l’âge du ravin de son quartier, pour alerter plus tôt.', '30 ravins suivis, sur plusieurs centaines.', NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'master'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'CD', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'mairie', 'Suivre la pluie et l’âge des ravins pour alerter plus tôt.'),
            (v_id, 'asso', 'Noter la date d’ouverture du ravin et les grosses pluies.');
    END IF;

    -- SN 304 BRU 2022
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'gandiol') THEN
        SELECT media_content.librafrica_cote('sn', 'doctorat', 'migr', 'Loïc Brüning', 2022) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'gandiol', 'releve', 'brouillon', v_admin, 'librafrica-gandiol', NULL, 'Loïc Brüning', '', ty.nom, 'lecture_seule',
             'Érosion côtière au nord du Sénégal : migrations et stratégies d’adaptation. Étude de cas dans la commune rurale de Gandiol', 'Partir de Gandiol, pour y rester', 'Loïc Brüning', 2022, ty.cle, 'migr', v_cote, 'pdf', 'ville', 'Gandiol', 428.7, 417.7,
             'Neuchâtel', 'Libra, Université de Neuchâtel', 'https://libra.unine.ch/bitstreams/2b5f4410-e178-4021-9d1b-dcb030948b25/download', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             'Depuis l’ouverture de la brèche, la mer avance et le sel monte. Pêche, champs et élevage reculent.', 'Beaucoup d’hommes partent. L’argent qu’ils envoient aide la famille à s’adapter, mais le travail des femmes augmente.', 'Dans un projet pour Gandiol, compter aussi le travail de celles qui restent.', 'Enquête par entretiens. Elle ne donne pas de pourcentage.', NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'doctorat'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'SN', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'mairie', 'Prévoir une place pour les femmes qui portent seules la maison.'),
            (v_id, 'dev', 'Compter le travail des femmes avant d’ajouter une activité.'),
            (v_id, 'asso', 'Parler de l’argent envoyé : à quoi sert-il, et qui décide ?');
    END IF;

    -- SN 363 NDA 2017
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'nappe-saloum') THEN
        SELECT media_content.librafrica_cote('sn', 'doctorat', 'eau', 'Ndeye Maguette Dieng Ndao', 2017) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'nappe-saloum', 'releve', 'brouillon', v_admin, 'librafrica-nappe-saloum', NULL, 'Ndeye Maguette Dieng Ndao', '', ty.nom, 'lecture_seule',
             'Étude de la relation eaux de surface-eaux souterraines dans un contexte de changements climatiques dans la zone sud du bassin du Saloum (Sénégal)', 'Le sel sous le Saloum', 'Ndeye Maguette Dieng Ndao', 2017, ty.cle, 'eau', v_cote, 'pdf', 'region', 'Sud du Saloum', 429.4, 423.5,
             'Liège', 'ORBi, Université de Liège', 'https://orbi.uliege.be/bitstream/2268/215408/1/Manuscript_Th%C3%A8ss_Maguette%20Dieng%20Ndao.pdf', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             'Dans le sud du Saloum, une partie de l’eau sous la terre est salée.', 'Le sel vient de la mer et du fleuve Saloum. L’eau pompée est passée de 370 m³ par jour en 1974 à plus de 8 500 en 2012. Le retour des pluies a aidé la nappe à remonter.', 'Avant de creuser un forage près de la côte ou du fleuve, mesurer le sel.', 'Un modèle de la région, pas une mesure puits par puits.', '{"q":"Au sud du Saloum, on pompait 370 m³ d’eau par jour en 1974. Et en 2012 ?","min":0,"max":12000,"pas":100,"r":8500,"tol":1500,"u":"m³ par jour"}'::JSONB
          FROM media_content.librafrica_type ty WHERE ty.cle = 'doctorat'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'SN', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'mairie', 'Exiger une mesure du sel avant chaque forage.'),
            (v_id, 'admin', 'Suivre ensemble la pluie, le pompage et le sel.'),
            (v_id, 'asso', 'Demander une analyse du puits : le goût ne suffit pas.');
    END IF;

    -- NE 630 BAG 2013
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'arbres-maradi') THEN
        SELECT media_content.librafrica_cote('ne', 'article', 'champs', 'Issoufou Baggnian et co-auteurs', 2013) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'arbres-maradi', 'releve', 'brouillon', v_admin, 'librafrica-arbres-maradi', NULL, 'Issoufou Baggnian et co-auteurs', '', ty.nom, 'lecture_seule',
             'Impact des modes de gestion de la régénération naturelle assistée des ligneux sur la résilience des écosystèmes au centre-sud du Niger', 'Qui veille sur les arbres ?', 'Issoufou Baggnian et co-auteurs', 2013, ty.cle, 'champs', v_cote, 'html', 'region', 'Maradi et Zinder', 494.8, 424.6,
             'Niamey', 'African Journals Online', 'https://ajol.info/index.php/jab/article/view/98819/88078', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             'Au Niger, des paysans laissent repousser les arbres dans leurs champs. Vont-ils durer ?', 'À El Guiéza, avec un comité de village, on passe de 60 à 109 arbres par hectare. Dans un site de Zinder sans comité ni chef engagé, on tombe de 360 à 65.', 'Avant de compter les arbres, décider qui veille sur eux.', 'Quelques sites, suivis de 2005 à 2012.', '{"q":"Un site près de Zinder comptait 360 arbres par hectare en 2005. Personne n’était chargé d’y veiller. Combien en 2012 ?","min":0,"max":600,"pas":5,"r":65,"tol":35,"u":"arbres par hectare"}'::JSONB
          FROM media_content.librafrica_type ty WHERE ty.cle = 'article'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'NE', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'mairie', 'Reconnaître par écrit ceux qui surveillent les arbres.'),
            (v_id, 'dev', 'Financer le comité de village, pas seulement les arbres.'),
            (v_id, 'asso', 'Choisir ensemble qui veille, et le dire à tous.');
    END IF;

    -- BF 630 ZOU 2004
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'cordons-pierreux') THEN
        SELECT media_content.librafrica_cote('bf', 'article', 'champs', 'Robert Zougmoré et co-auteurs', 2004) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'cordons-pierreux', 'releve', 'brouillon', v_admin, 'librafrica-cordons-pierreux', NULL, 'Robert Zougmoré et co-auteurs', '', ty.nom, 'lecture_seule',
             'Rôle des nutriments dans le succès des techniques de conservation des eaux et des sols (cordons pierreux, bandes enherbées, zaï et demi-lunes) au Burkina Faso', 'Les pierres et le compost', 'Robert Zougmoré et co-auteurs', 2004, ty.cle, 'champs', v_cote, 'pdf', 'pays', 'Burkina Faso', 468.8, 428.2,
             'Marseille', 'Horizon, IRD', 'https://horizon.documentation.ird.fr/exl-doc/pleins_textes/divers09-00/010033564.pdf', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             'La pluie emporte la terre des champs. Des lignes de pierres la retiennent. Est-ce assez ?', 'Les cordons de pierres freinent l’eau de 53 %. Avec du compost, le sorgho donne 106 % de grain en plus. Il faut retenir l’eau et nourrir le sol.', 'Poser les pierres et préparer le compost la même saison.', 'Des essais agricoles. Chaque sol répond à sa façon.', '{"q":"Des cordons de pierres, avec du compost. Combien de grain de sorgho en plus ?","min":0,"max":200,"pas":1,"r":106,"tol":20,"u":"% de plus"}'::JSONB
          FROM media_content.librafrica_type ty WHERE ty.cle = 'article'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'BF', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'dev', 'Proposer les pierres et le compost ensemble.'),
            (v_id, 'asso', 'Préparer le compost avant la saison des travaux.'),
            (v_id, 'entre', 'Préparer du compost là où l’on pose des cordons de pierres.');
    END IF;

    -- BF 630 GNO 2016
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'zai-bam') THEN
        SELECT media_content.librafrica_cote('bf', 'fin', 'champs', 'Nidjaro Xavier Gnoumou', 2016) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'zai-bam', 'releve', 'brouillon', v_admin, 'librafrica-zai-bam', NULL, 'Nidjaro Xavier Gnoumou', '', ty.nom, 'lecture_seule',
             'Adaptation aux changements climatiques : l’impact du zaï et des semences améliorées sur le rendement du sorgho dans les villages de Loaga et Sika (province du Bam)', 'Le zaï à Loaga et Sika', 'Nidjaro Xavier Gnoumou', 2016, ty.cle, 'champs', v_cote, 'pdf', 'region', 'Province du Bam', 470.6, 425.1,
             'Bobo-Dioulasso', 'BEEP, Université polytechnique de Bobo-Dioulasso', 'https://beep.ird.fr/collect/upb/index/assoc/IDR-2016-GNO-ADA/IDR-2016-GNO-ADA.pdf', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             NULL, NULL, NULL, NULL, NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'fin'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'BF', 0);
    END IF;

    -- CM 711 NGA 2015
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'dechets-yaounde') THEN
        SELECT media_content.librafrica_cote('cm', 'doctorat', 'ville', 'Jules Raymond Ngambi', 2015) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'dechets-yaounde', 'releve', 'brouillon', v_admin, 'librafrica-dechets-yaounde', NULL, 'Jules Raymond Ngambi', '', ty.nom, 'lecture_seule',
             'Déchets solides ménagers de la ville de Yaoundé (Cameroun) : de la gestion linéaire vers une économie circulaire', 'La seconde vie des déchets', 'Jules Raymond Ngambi', 2015, ty.cle, 'ville', v_cote, 'html', 'ville', 'Yaoundé', 507.2, 452,
             'Le Mans', 'theses.fr', 'https://www.theses.fr/2015LEMA3001', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             'À Yaoundé, on ramasse, on transporte et on enterre les déchets. Peut-on faire mieux ?', 'Un autre circuit existe déjà : des gens récupèrent, réparent, compostent et recyclent, avec ou sans statut.', 'Inviter les récupérateurs quand la ville décide du ramassage.', 'La situation d’avant 2015.', NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'doctorat'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'CM', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'mairie', 'Inviter les récupérateurs quand on écrit le contrat de ramassage.'),
            (v_id, 'entre', 'Regarder ce qui se récupère déjà : c’est là que naît un métier.');
    END IF;

    -- CM 711 TAM 2013
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'precollecte-yaounde') THEN
        SELECT media_content.librafrica_cote('cm', 'master', 'ville', 'Marie Thérèse Simo Tamo', 2013) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'precollecte-yaounde', 'releve', 'brouillon', v_admin, 'librafrica-precollecte-yaounde', NULL, 'Marie Thérèse Simo Tamo', '', ty.nom, 'lecture_seule',
             'Gestion durable des déchets solides ménagers dans la ville de Yaoundé : cas de la pré-collecte', 'De la maison au bac', 'Marie Thérèse Simo Tamo', 2013, ty.cle, 'ville', v_cote, 'html', 'ville', 'Yaoundé', 507.2, 452,
             'Alexandrie', 'DICAMES, Université Senghor', 'https://dicames.online/jspui/handle/20.500.12177/4029', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             'Dans les quartiers enclavés, le camion ne passe pas. Qui porte les déchets jusqu’au bac ?', 'Les règles n’ont pas prévu ce premier trajet. Le mémoire propose de le reconnaître, et d’adopter des tricycles à moteur.', 'Dans une ruelle étroite, essayer un tricycle avant de réclamer un camion.', 'Une seule ville, en 2013.', NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'master'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'CM', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'mairie', 'Écrire qui fait le trajet de la maison au bac.'),
            (v_id, 'entre', 'Essayer un tricycle à moteur dans une ruelle étroite.'),
            (v_id, 'asso', 'Compter les maisons que le camion n’atteint pas.');
    END IF;

    -- KE 711 MAC 2014
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'kibera-habitants') THEN
        SELECT media_content.librafrica_cote('ke', 'maitrise', 'ville', 'Melanie MacDonald', 2014) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'kibera-habitants', 'releve', 'brouillon', v_admin, 'librafrica-kibera-habitants', NULL, 'Melanie MacDonald', '', ty.nom, 'lecture_seule',
             'Community perception of slum upgrading initiatives in Soweto East, Kibera (Nairobi, Kenya)', 'Ce que Kibera demande', 'Melanie MacDonald', 2014, ty.cle, 'ville', v_cote, 'pdf', 'ville', 'Kibera, Nairobi', 578.1, 466.6,
             'Montréal', 'eScholarship, Université McGill', 'https://escholarship.mcgill.ca/downloads/zp38wg781', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             'Des projets améliorent Kibera. Qu’en pensent ceux qui y vivent ?', 'Les habitants citent trois urgences : l’insécurité, l’assainissement et le logement.', 'Demander les priorités aux habitants avant de dessiner le projet.', 'Un seul secteur de Kibera.', NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'maitrise'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'KE', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'mairie', 'Demander les priorités avant de dessiner le projet.'),
            (v_id, 'dev', 'Commencer par la sécurité, les toilettes et le logement : le quartier l’a dit.');
    END IF;

    -- KE 610 MAT 2009
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'kibera-toilettes') THEN
        SELECT media_content.librafrica_cote('ke', 'master', 'sante', 'Rose Wambui Mathenge', 2009) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'kibera-toilettes', 'releve', 'brouillon', v_admin, 'librafrica-kibera-toilettes', NULL, 'Rose Wambui Mathenge', '', ty.nom, 'lecture_seule',
             'Diverging perceptions on communal sanitation facilities: a case study of Kibera slum', 'Deux avis sur les toilettes', 'Rose Wambui Mathenge', 2009, ty.cle, 'sante', v_cote, 'pdf', 'ville', 'Kibera, Nairobi', 578.1, 466.6,
             'Delft', 'SuSanA, UNESCO-IHE', 'https://susana.org/_resources/documents/default/2-740-mathengemscthesis2009.pdf', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             'À Kibera, beaucoup de familles partagent les mêmes toilettes. Conviennent-elles ?', 'Quatre modèles ont été étudiés. Ceux qui les fournissent et ceux qui les utilisent ne les voient pas de la même façon.', 'Faire juger les toilettes par les usagers avant d’en construire d’autres.', 'Un seul quartier, en 2009.', NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'master'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'KE', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'mairie', 'Prévoir l’entretien avec ceux qui utiliseront les toilettes.'),
            (v_id, 'dev', 'Faire juger le modèle par les usagers avant de construire.');
    END IF;

    -- HT 370 LOU 2015
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'lecture-haiti') THEN
        SELECT media_content.librafrica_cote('ht', 'maitrise', 'ecole', 'Antony Louis', 2015) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'lecture-haiti', 'releve', 'brouillon', v_admin, 'librafrica-lecture-haiti', NULL, 'Antony Louis', '', ty.nom, 'lecture_seule',
             'Analyse des manuels scolaires homologués pour l’enseignement de la compréhension en lecture en français langue seconde au niveau de la 3e année de l’enseignement fondamental haïtien', 'Lire sans comprendre', 'Antony Louis', 2015, ty.cle, 'ecole', v_cote, 'html', 'pays', 'Haïti', 370.4, 426.4,
             'Montréal', 'Archipel, UQAM', 'https://archipel.uqam.ca/8048', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             'En Haïti, des enfants apprennent à lire en français, leur seconde langue. Comprennent-ils ?', 'Les manuels de 3ᵉ année ne travaillent pas assez la compréhension. Un élève peut lire les mots sans saisir le sens.', 'Après chaque lecture, faire raconter l’histoire en créole.', 'L’étude porte sur les manuels, pas sur les élèves.', NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'maitrise'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'HT', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'admin', 'Revoir ce que les manuels demandent aux élèves de comprendre.'),
            (v_id, 'prof', 'Après chaque lecture, faire raconter l’histoire en créole.'),
            (v_id, 'asso', 'À la maison, demander à l’enfant ce que l’histoire raconte.');
    END IF;

    -- MG 630 ADU 2008
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'champs-antananarivo') THEN
        SELECT media_content.librafrica_cote('mg', 'article', 'champs', 'Équipe du programme ADURAA', 2008) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'champs-antananarivo', 'releve', 'brouillon', v_admin, 'librafrica-champs-antananarivo', NULL, 'Équipe du programme ADURAA', '', ty.nom, 'lecture_seule',
             'L’agriculture à Antananarivo (Madagascar) : une approche interdisciplinaire', 'Des champs dans la capitale', 'Équipe du programme ADURAA', 2008, ty.cle, 'champs', v_cote, 'html', 'ville', 'Antananarivo', 608.3, 517,
             'Paris', 'Natures Sciences Sociétés', 'https://hal.archives-ouvertes.fr/hal-01198128', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             'Antananarivo grandit sur ses rizières. À quoi servent les champs dans une capitale ?', 'Ils donnent beaucoup de légumes et une part de riz. Ils retiennent aussi l’eau dans la plaine et la terre sur les collines.', 'Avant de remblayer une rizière, compter ce qu’elle évite.', 'La qualité sanitaire de certains produits reste à vérifier.', NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'article'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'MG', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'mairie', 'Avant de remblayer une rizière, compter ce qu’elle évite.'),
            (v_id, 'entre', 'Nourrir au plus près : la ville mange ce qu’elle cultive.');
    END IF;

    -- SN 352 TOU 2009
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'decentralisation-toure') THEN
        SELECT media_content.librafrica_cote('sn', 'doctorat', 'vie', 'El Hadj Touré', 2009) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'decentralisation-toure', 'releve', 'brouillon', v_admin, 'librafrica-decentralisation-toure', NULL, 'El Hadj Touré', '', ty.nom, 'lecture_seule',
             'La gouvernance locale à l’épreuve de la décentralisation : étude des effets sociopolitiques de la gestion foncière décentralisée au Sénégal', 'Qui décide de la terre ?', 'El Hadj Touré', 2009, ty.cle, 'vie', v_cote, 'html', 'pays', 'Sénégal rural', 434.2, 422.2,
             'Montréal', 'ResearchGate, Université de Montréal', 'https://doi.org/10.13140/RG.2.2.28655.87203', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             'L’État a confié la gestion des terres aux élus ruraux. Qu’est-ce que cela change dans les villages ?', 'Chacun adapte les règles à sa façon, souvent hors des textes. Autour de la terre, les pouvoirs jouent d’influence, de conflits et d’alliances.', 'Dire en public qui attribue la terre, et comment.', 'Une étude de terrain en milieu rural. Elle ne décrit pas les villes.', NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'doctorat'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'SN', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'mairie', 'Dire en public qui attribue la terre, et comment.'),
            (v_id, 'admin', 'Regarder ce qui se fait, pas seulement ce que dit la loi.'),
            (v_id, 'dev', 'Repérer les alliances locales avant d’appuyer un projet foncier.'),
            (v_id, 'asso', 'Demander le registre des terres attribuées.');
    END IF;

    -- SN 333 FAL 2017
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'ngnith') THEN
        SELECT media_content.librafrica_cote('sn', 'doctorat', 'terre', 'Moustapha Cissé Fall', 2017) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'ngnith', 'releve', 'brouillon', v_admin, 'librafrica-ngnith', NULL, 'Moustapha Cissé Fall', '', ty.nom, 'lecture_seule',
             'Gestion foncière et décentralisation au Sénégal dans le contexte des acquisitions foncières à grande échelle : le cas de la commune de Ngnith dans le département de Dagana', 'Ngnith et les grandes entreprises', 'Moustapha Cissé Fall', 2017, ty.cle, 'terre', v_cote, 'html', 'ville', 'Ngnith, Dagana', 430.8, 417.5,
             'Bordeaux', 'theses.fr', 'https://www.theses.fr/2017BOR30001', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             NULL, NULL, NULL, NULL, NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'doctorat'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'SN', 0);
    END IF;

    -- SN 352 SAM 2014
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'participation-senegal') THEN
        SELECT media_content.librafrica_cote('sn', 'doctorat', 'vie', 'Ndeye Samb', 2014) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'participation-senegal', 'releve', 'brouillon', v_admin, 'librafrica-participation-senegal', NULL, 'Ndeye Samb', '', ty.nom, 'lecture_seule',
             'Gouvernance territoriale et participation citoyenne au Sénégal', 'La voix des citoyens', 'Ndeye Samb', 2014, ty.cle, 'vie', v_cote, 'html', 'pays', 'Sénégal', 434.2, 422.2,
             'Montpellier', 'HAL, theses.hal.science', 'https://theses.hal.science/tel-01134413', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             NULL, NULL, NULL, NULL, NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'doctorat'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'SN', 0);
    END IF;

    -- SN 352 SAV 2010
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'agendas-senegal') THEN
        SELECT media_content.librafrica_cote('sn', 'maitrise', 'vie', 'Catherine Savard', 2010) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'agendas-senegal', 'releve', 'brouillon', v_admin, 'librafrica-agendas-senegal', NULL, 'Catherine Savard', '', ty.nom, 'lecture_seule',
             'La mobilisation des acteurs dans les initiatives locales de mise en œuvre du développement durable : le cas des Agendas 21 locaux du Sénégal', 'Agir ensemble dans quatre villes', 'Catherine Savard', 2010, ty.cle, 'vie', v_cote, 'html', 'ville', 'Quatre villes du Sénégal', 429.4, 419.1,
             'Montréal', 'Archipel, UQAM', 'https://archipel.uqam.ca/4444/', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             'Des villes sénégalaises ont voulu agir ensemble pour un développement durable. Qu’est-ce qui rassemble les gens ?', 'L’enquête compare Guédiawaye, Tivaouane, Louga et Saint-Louis. Elle décrit les freins, les méthodes et ce qui mobilise.', 'Rassembler les acteurs avant d’écrire le plan.', 'Une étude exploratoire, menée en 2007.', NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'maitrise'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'SN', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'mairie', 'Rassembler les acteurs avant d’écrire le plan.'),
            (v_id, 'dev', 'Regarder qui était là au début, et qui est resté.');
    END IF;

    -- BF 610 ZOM 2018
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'gratuite-sahel') THEN
        SELECT media_content.librafrica_cote('bf', 'doctorat', 'sante', 'Y. S. David Zombré', 2018) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'gratuite-sahel', 'releve', 'brouillon', v_admin, 'librafrica-gratuite-sahel', NULL, 'Y. S. David Zombré', '', ty.nom, 'lecture_seule',
             'La gratuité des soins associée à l’amélioration de la qualité des soins est-elle efficace pour maintenir l’utilisation des services à long terme et améliorer la santé infantile au Burkina Faso ?', 'Soigner gratuitement, et après ?', 'Y. S. David Zombré', 2018, ty.cle, 'sante', v_cote, 'pdf', 'region', 'Sahel burkinabè', 474.8, 423.6,
             'Montréal', 'CORE, Université de Montréal', 'https://core.ac.uk/download/269027821.pdf', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             'Soigner les enfants gratuitement, est-ce encore utile des années après ?', 'L’usage des centres de santé a plus que doublé, et cela dure plus de quatre ans. Mais la santé des enfants ne s’est pas nettement améliorée.', 'Garder la gratuité, et agir aussi sur la nourriture et l’eau.', 'Des districts comparés dans une seule région.', '{"q":"Sahel burkinabè : des soins gratuits et de meilleure qualité pour les enfants. L’usage des centres de santé a été multiplié par combien ?","min":1,"max":6,"pas":0.1,"r":2.3,"tol":0.4,"u":"fois"}'::JSONB
          FROM media_content.librafrica_type ty WHERE ty.cle = 'doctorat'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'BF', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'admin', 'Garder la gratuité, et agir aussi sur la nourriture et l’eau.'),
            (v_id, 'dev', 'Mesurer la santé des enfants, pas seulement les visites.'),
            (v_id, 'mairie', 'Suivre les villages les plus éloignés du centre de santé.');
    END IF;

    -- TG 330 YAR 2025
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'credit-togo') THEN
        SELECT media_content.librafrica_cote('tg', 'doctorat', 'eco', 'Dabekoa Yarbonme', 2025) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'credit-togo', 'releve', 'brouillon', v_admin, 'librafrica-credit-togo', NULL, 'Dabekoa Yarbonme', '', ty.nom, 'lecture_seule',
             'Financement de l’entrepreneuriat féminin en Afrique subsaharienne : cas des femmes entrepreneures du Togo', 'Pourquoi la banque dit non', 'Dabekoa Yarbonme', 2025, ty.cle, 'eco', v_cote, 'html', 'ville', 'Lomé et Kara', 478.2, 445.8,
             'Lille', 'theses.fr', 'https://theses.fr/2025ULILD024', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             'Au Togo, des femmes entreprennent et la banque leur refuse souvent un crédit. Pourquoi ?', 'Garanties manquantes, démarches compliquées, taux élevés, préjugés : tout s’ajoute. Les programmes publics aident peu.', 'Créer des crédits adaptés, et former à la gestion.', 'Deux villes, Lomé et Kara.', NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'doctorat'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'TG', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'entre', 'Arriver avec des comptes simples et une garantie de groupe.'),
            (v_id, 'admin', 'Raccourcir le dossier de crédit public.'),
            (v_id, 'dev', 'Former à la gestion avant de prêter.');
    END IF;

    -- ML 390 CIS 2018
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'tombouctou') THEN
        SELECT media_content.librafrica_cote('ml', 'fin', 'patri', 'Abdoulaye Cissé', 2018) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'tombouctou', 'releve', 'brouillon', v_admin, 'librafrica-tombouctou', NULL, 'Abdoulaye Cissé', '', ty.nom, 'lecture_seule',
             'Ville ancienne de Tombouctou : quelle évolution et mode d’adaptation aux besoins contemporains de l’architecture de terre ?', 'Habiter la terre à Tombouctou', 'Abdoulaye Cissé', 2018, ty.cle, 'patri', v_cote, 'html', 'ville', 'Tombouctou', 466.4, 415.8,
             'Grenoble', 'DUMAS', 'https://dumas.ccsd.cnrs.fr/dumas-02077058v1', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             NULL, NULL, NULL, NULL, NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'fin'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'ML', 0);
    END IF;

    -- TG 330 COR 1982
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'revendeuses-lome') THEN
        SELECT media_content.librafrica_cote('tg', 'ouvrage', 'eco', 'Rita Cordonnier', 1982) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'revendeuses-lome', 'releve', 'brouillon', v_admin, 'librafrica-revendeuses-lome', NULL, 'Rita Cordonnier', '', ty.nom, 'lecture_seule',
             'Femmes africaines et commerce : les revendeuses de tissu de la ville de Lomé (Togo)', 'Les revendeuses de tissu de Lomé', 'Rita Cordonnier', 1982, ty.cle, 'eco', v_cote, 'pdf', 'ville', 'Lomé', 478.2, 445.8,
             'Paris', 'Horizon, IRD', 'https://horizon.documentation.ird.fr/exl-doc/pleins_textes/divers11-03/02920.pdf', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             NULL, NULL, NULL, NULL, NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'ouvrage'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'TG', 0);
    END IF;

    -- ML 960 DAG 2005
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'decolonisation-mali') THEN
        SELECT media_content.librafrica_cote('ml', 'maitrise', 'hist', 'Dominic Dagenais', 2005) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'decolonisation-mali', 'releve', 'brouillon', v_admin, 'librafrica-decolonisation-mali', NULL, 'Dominic Dagenais', '', ty.nom, 'lecture_seule',
             'La décolonisation au Mali et au Sénégal, 1958-1962 : essai d’explication d’une évolution politique contrastée', 'Deux indépendances', 'Dominic Dagenais', 2005, ty.cle, 'hist', v_cote, 'html', 'plusieurs', 'Mali et Sénégal', 452.4, 427.6,
             'Montréal', 'Papyrus, Université de Montréal', 'https://umontreal.scholaris.ca/items/ee691835-7434-41e9-8919-81c37634e295', NULL, NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             NULL, NULL, NULL, NULL, NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'maitrise'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'ML', 0), (v_id, 'SN', 1);
    END IF;

    -- SN 711 SCE 2017
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'bus-dakar') THEN
        SELECT media_content.librafrica_cote('sn', 'impact', 'ville', 'SCE-Safege', 2017) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'bus-dakar', 'releve', 'brouillon', v_admin, 'librafrica-bus-dakar', NULL, 'SCE-Safege', '', ty.nom, 'lecture_seule',
             'Expérience pilote d’un système de bus rapide sur voie réservée à Dakar (BRT) : étude d’impact environnemental et social', 'Un bus rapide à Dakar', 'SCE-Safege', 2017, ty.cle, 'ville', v_cote, 'pdf', 'ville', 'Dakar', 425.8, 421.5,
             'Luxembourg', 'la Banque européenne d’investissement', 'https://eib.org/attachments/registers/73521076.pdf', NULL, 'CETUD, l’autorité des transports de Dakar', 'bus', ARRAY['La comparaison de trois tracés', 'La façon d’indemniser les ménages et les commerces', 'La liste des effets à surveiller'], ARRAY['Le compte des ménages touchés', 'Les mesures de l’air et du bruit', 'Le nombre de voyageurs'],
             'Dakar veut une ligne de bus sur voie réservée. Que va-t-elle changer pour les quartiers traversés ?', 'Le trajet passerait de 95 à 47 minutes, avec 23 arrêts. Mais 1 138 ménages sont touchés et doivent être indemnisés.', 'La comparaison des tracés et la façon d’indemniser.', 'Une étude faite avant les travaux : ce sont des prévisions.', NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'impact'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'SN', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'mairie', 'Regarder comment Dakar a comparé trois tracés avant d’en choisir un.'),
            (v_id, 'admin', 'Reprendre sa façon d’indemniser les ménages et les commerces.'),
            (v_id, 'dev', 'Partir de sa liste d’effets à surveiller.');
    END IF;

    -- CI 711 ABI 2023
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'bus-abidjan') THEN
        SELECT media_content.librafrica_cote('ci', 'impact', 'ville', 'Projet de mobilité urbaine d’Abidjan', 2023) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'bus-abidjan', 'releve', 'brouillon', v_admin, 'librafrica-bus-abidjan', NULL, 'Projet de mobilité urbaine d’Abidjan', '', ty.nom, 'lecture_seule',
             'Projet de mobilité urbaine d’Abidjan : étude d’impact du bus rapide Yopougon-Bingerville, résumé', 'Un bus rapide à Abidjan', 'Projet de mobilité urbaine d’Abidjan', 2023, ty.cle, 'ville', v_cote, 'pdf', 'ville', 'Abidjan', 463.7, 447.9,
             'Abidjan', 'le ministère des Transports de Côte d’Ivoire', 'https://transports.gouv.ci/sites/default/files/pmua-resume_executif_eies_brt_yopougon_bingerville_2023_2.pdf', NULL, 'Ministère des Transports de Côte d’Ivoire', 'bus', ARRAY['Les mesures de protection, une par une', 'La liste des risques du chantier', 'Le plan de suivi'], ARRAY['L’étude des sols et des pentes', 'Les rencontres avec les habitants', 'Le relevé des réseaux à déplacer'],
             'Abidjan prépare 20 km de voie réservée au bus, de Yopougon à Bingerville.', 'La ligne compte 21 stations. Le terrain en pente peut glisser, surtout à Bingerville.', 'Les mesures de protection, une par une.', 'Seul le résumé est en ligne ici.', NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'impact'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'CI', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'mairie', 'Prévoir tôt le déplacement des réseaux d’eau et d’électricité.'),
            (v_id, 'admin', 'Regarder ses mesures de protection, une par une.');
    END IF;

    -- BJ 363 BEN 2019
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'pluie-cotonou') THEN
        SELECT media_content.librafrica_cote('bj', 'impact', 'eau', 'Ministère du Cadre de vie du Bénin', 2019) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'pluie-cotonou', 'releve', 'brouillon', v_admin, 'librafrica-pluie-cotonou', NULL, 'Ministère du Cadre de vie du Bénin', '', ty.nom, 'lecture_seule',
             'Projet d’appui au programme d’assainissement pluvial de la ville de Cotonou : résumé de l’étude d’impact environnemental et social', 'Où va la pluie à Cotonou', 'Ministère du Cadre de vie du Bénin', 2019, ty.cle, 'eau', v_cote, 'pdf', 'ville', 'Cotonou', 481.8, 445,
             'Abidjan', 'Early Warning System, copie du document de la Banque africaine de développement', 'https://ewsdata.rightsindevelopment.org/files/documents/02/AFDB-P-BJ-EBC-002_1yJqBmY.pdf', NULL, 'Ministère du Cadre de vie du Bénin', 'pluie', ARRAY['La comparaison des solutions pour les berges', 'Une étude générale, puis un plan par bassin', 'La liste des analyses de boue'], ARRAY['Les relevés de pluie et d’altitude', 'Les analyses d’eau et de boue', 'Le compte des familles touchées'],
             'Cotonou est basse et plate. L’eau de pluie n’y trouve pas la sortie.', 'L’inondation de 2010 a couvert environ 54 % de la ville. L’étude retient des canaux, des bassins et des rues pavées. La boue des bassins contient des métaux lourds.', 'La comparaison des solutions pour les berges, les canaux et les rues.', 'Le résumé porte sur deux bassins. Le programme en compte 36.', NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'impact'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'BJ', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'mairie', 'Analyser la boue des bassins avant de la déplacer.'),
            (v_id, 'admin', 'Faire une étude générale, puis un plan court pour chaque quartier.'),
            (v_id, 'dev', 'Comparer plusieurs façons de tenir les berges.');
    END IF;

    -- BJ 363 ING 2021
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'pluie-natitingou') THEN
        SELECT media_content.librafrica_cote('bj', 'impact', 'eau', 'CECO-BTP Ingénieurs-Conseils', 2021) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'pluie-natitingou', 'releve', 'brouillon', v_admin, 'librafrica-pluie-natitingou', NULL, 'CECO-BTP Ingénieurs-Conseils', '', ty.nom, 'lecture_seule',
             'Assainissement pluvial des villes secondaires, ville de Natitingou : étude d’impact environnemental et social approfondie', 'Où va la pluie à Natitingou', 'CECO-BTP Ingénieurs-Conseils', 2021, ty.cle, 'eau', v_cote, 'pdf', 'ville', 'Natitingou', 478.9, 433.9,
             'Luxembourg', 'la Banque européenne d’investissement', 'https://eib.org/attachments/registers/174616757.pdf', NULL, 'Ministère du Cadre de vie du Bénin', 'pluie', ARRAY['Le modèle d’étude pour une ville moyenne', 'La façon de traiter les tombes et les lieux sacrés', 'La liste des mesures'], ARRAY['Le tracé des canaux', 'L’étude des sols', 'Le compte des personnes touchées'],
             'Natitingou, ville moyenne du Bénin, veut des rues et des canaux qui évacuent la pluie.', '34 km de rues et de canaux sont prévus. Ils gênent l’activité de 394 personnes et touchent des tombes et des arbres sacrés.', 'Le modèle d’étude pour une ville moyenne.', 'Une étude faite avant les travaux : ce sont des prévisions.', NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'impact'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'BJ', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'mairie', 'S’en servir de modèle pour une ville moyenne.'),
            (v_id, 'admin', 'Prévoir le déplacement des tombes et des lieux sacrés dès le tracé.'),
            (v_id, 'asso', 'Signaler les tombes et les arbres sacrés avant le chantier.');
    END IF;

    -- SN 711 INT 2016
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'plan-dakar') THEN
        SELECT media_content.librafrica_cote('sn', 'directeur', 'ville', 'RECS International et quatre cabinets', 2016) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'plan-dakar', 'releve', 'brouillon', v_admin, 'librafrica-plan-dakar', NULL, 'RECS International et quatre cabinets', '', ty.nom, 'lecture_seule',
             'Plan directeur d’urbanisme de Dakar et ses environs, horizon 2035 : rapport final, résumé', 'Dakar en 2035', 'RECS International et quatre cabinets', 2016, ty.cle, 'ville', v_cote, 'pdf', 'ville', 'Dakar', 425.8, 421.5,
             'Tokyo', 'la bibliothèque de la JICA', 'https://openjicareport.jica.go.jp/pdf/12250023.pdf', NULL, 'Gouvernement du Sénégal et coopération japonaise (JICA)', 'plan', ARRAY['La comparaison de plusieurs avenirs', 'L’atelier avec les services de la ville', 'Le plan détaillé d’un nouveau quartier'], ARRAY['Les chiffres de population', 'Les zones inondables', 'La carte de l’occupation du sol'],
             'Tout se concentre au Plateau, le centre de Dakar. Les quartiers s’étendent sur des terres inondables ou agricoles.', 'Le plan prévoit 6 millions d’habitants en 2035, contre 3,2 millions en 2013. Il propose deux nouveaux centres : Diamniadio et Daga Kholpa.', 'La comparaison de plusieurs avenirs possibles.', 'Beaucoup de chiffres pour 2035 sont des prévisions.', NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'directeur'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'SN', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'mairie', 'Comparer plusieurs avenirs possibles avant de dessiner un plan.'),
            (v_id, 'admin', 'Protéger les terres agricoles dans le plan, dès le début.'),
            (v_id, 'etu', 'Vérifier ce qui a été fait depuis 2016.');
    END IF;

    -- HT 843 ROU 1944
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'gouverneurs-rosee') THEN
        SELECT media_content.librafrica_cote('ht', 'roman', 'patri', 'Jacques Roumain', 1944) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'gouverneurs-rosee', 'releve', 'brouillon', v_admin, 'librafrica-gouverneurs-rosee', NULL, 'Jacques Roumain', '', ty.nom, 'lecture_seule',
             'Gouverneurs de la rosée', 'Gouverneurs de la rosée', 'Jacques Roumain', 1944, ty.cle, 'patri', v_cote, 'pdf', 'pays', 'Haïti', 370.4, 426.4,
             'Montréal', 'Mémoire d’encrier', 'https://memoiredencrier.com/wp-content/uploads/2024/09/9e3f215542846801a7f939f7f7319dece072e9.pdf', 'Mémoire d’encrier, 2007', NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             'Manuel revient de Cuba dans son village d’Haïti. Il y retrouve la misère et la résignation.', 'Grâce à lui, les habitants reprennent leur destin en main.', 'Le lire à voix haute, puis parler de l’eau au village.', 'Première édition : Port-au-Prince, 1944.', NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'roman'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'HT', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'prof', 'Le faire lire à côté d’une étude sur l’eau.'),
            (v_id, 'asso', 'Le lire à voix haute, puis parler de l’eau au village.');
    END IF;

    -- HT 390 PRI 1928
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'ainsi-parla-oncle') THEN
        SELECT media_content.librafrica_cote('ht', 'essai', 'patri', 'Jean Price-Mars', 1928) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'ainsi-parla-oncle', 'releve', 'brouillon', v_admin, 'librafrica-ainsi-parla-oncle', NULL, 'Jean Price-Mars', '', ty.nom, 'lecture_seule',
             'Ainsi parla l’Oncle', 'Ainsi parla l’Oncle', 'Jean Price-Mars', 1928, ty.cle, 'patri', v_cote, 'pdf', 'pays', 'Haïti', 370.4, 426.4,
             'Montréal', 'Mémoire d’encrier', 'https://memoiredencrier.com/wp-content/uploads/2023/09/f7c35cd52153b3fa171b4b7b6718974d8574a7.pdf', 'Mémoire d’encrier', NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             'Que doit Haïti à l’Afrique ? Jean Price-Mars écoute les contes, les légendes et le vaudou.', 'Il y montre un héritage africain vivant, et invite les Haïtiens à en être fiers.', 'Recueillir un conte de famille, et le comparer.', 'Un livre de son époque. À lire avec cela en tête.', NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'essai'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'HT', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'prof', 'Demander à chaque élève un conte de sa famille.'),
            (v_id, 'asso', 'Recueillir les contes des anciens.');
    END IF;

    -- CF 843 MAR 1921
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = 'batouala') THEN
        SELECT media_content.librafrica_cote('cf', 'roman', 'hist', 'René Maran', 1921) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT 'batouala', 'releve', 'brouillon', v_admin, 'librafrica-batouala', NULL, 'René Maran', '', ty.nom, 'lecture_seule',
             'Batouala, véritable roman nègre', 'Batouala', 'René Maran', 1921, ty.cle, 'hist', v_cote, 'papier', 'pays', 'Centrafrique', NULL, NULL,
             'Paris', 'Bibliothèque nationale de France', NULL, 'Albin Michel', NULL, NULL, '{}'::TEXT[], '{}'::TEXT[],
             'Un chef de village de l’Oubangui-Chari, la Centrafrique d’aujourd’hui, vit sous la colonisation. Le roman se place de son côté.', 'Écrit par un auteur né en Martinique de parents guyanais. Il a reçu le prix Goncourt en 1921.', 'Comparer ce regard avec les récits des anciens.', 'Le titre garde un mot de son époque.', NULL
          FROM media_content.librafrica_type ty WHERE ty.cle = 'roman'
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            (v_id, 'CF', 0);
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            (v_id, 'prof', 'Comparer son regard avec les récits des anciens.');
    END IF;

END $librafrica$;
