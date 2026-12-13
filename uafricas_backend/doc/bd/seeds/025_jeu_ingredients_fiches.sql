-- ============================================================================
--  CONTENU — En cuisine : fiches des 23 ingrédients
-- ============================================================================
--
--  GÉNÉRÉ par seeds/outils/generer_025_ingredients_fiches.py depuis
--  seeds/outils/ingredients_fiches.json et
--  uafricas_frontend/public/medias-cuisine/catalogue.json : ne pas éditer à
--  la main.
--
--  Textes rédigés pour UAfricas (producteurs d'après FAOSTAT) ; photos libres
--  de Wikimedia Commons (domaine public, CC0, CC BY, CC BY-SA), créditées une
--  à une et servies par le frontend sous /medias-cuisine/ : aucun script de
--  copie, mais le frontend doit être redéployé.
--
--  Suppose la migration 65 et le seed 021. Rejouable : chaque fiche est
--  réécrite depuis le JSON (le back-office ne les modifie pas).
-- ============================================================================

BEGIN;

DO $$ BEGIN
  IF (SELECT count(*) FROM jeu.ingredient) = 0 THEN
    RAISE EXCEPTION 'Aucun ingrédient : appliquer d''abord le seed 021';
  END IF;
END $$;

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/viande.jpg', credit_photo = 'ChisomAchukwu · CC BY-SA 4.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Beef_for_sell_1.jpg', nom_scientifique = 'Bos taurus, Ovis aries, Capra hircus',
       noms_locaux = ARRAY['Swahili : nyama', 'Haoussa : nama', 'Wolof : yàpp']::text[], climat = 'L''élevage se pratique sous tous les climats du continent. Dans le Sahel et la Corne de l''Afrique, il est souvent pastoral : les troupeaux se déplacent avec les saisons, à la recherche de pâturages et d''eau.',
       producteurs = ARRAY['ET', 'SD', 'TZ', 'TD', 'NG']::text[], proprietes = 'Riche en protéines complètes, en fer facilement assimilé, en zinc et en vitamine B12.',
       usages = 'Ragoûts à l''arachide, brochettes (suya, dibi), plats en sauce et grillades de fête.', sources = ARRAY['https://www.fao.org/faostat/fr/#data/QCL', 'https://fr.wikipedia.org/wiki/Viande']::text[], updated_at = NOW()
 WHERE slug = 'viande';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/arachide.jpg', credit_photo = 'Dorcas Atule · CC BY-SA 4.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Groundnut_at_monday_market_01.jpg', nom_scientifique = 'Arachis hypogaea',
       noms_locaux = ARRAY['Bambara : tiga', 'Wolof : gerte', 'Haoussa : gyaɗa', 'Swahili : karanga']::text[], climat = 'Plante des climats chauds, de 25 à 30 °C, qui demande 500 à 1 000 mm de pluie et des sols sableux et légers : ses gousses mûrissent sous terre. Elle s''est parfaitement adaptée aux savanes d''Afrique de l''Ouest.',
       producteurs = ARRAY['NG', 'SD', 'SN', 'TD', 'GN']::text[], proprietes = 'Riche en huile, en protéines végétales, en vitamine E et en niacine. C''est aussi une légumineuse : elle enrichit le sol en azote.',
       usages = 'Pâte d''arachide du mafé (tigadèguèna en bambara) et de la matapa, huile, arachides grillées, kuli-kuli.', sources = ARRAY['https://www.fao.org/faostat/fr/#data/QCL', 'https://fr.wikipedia.org/wiki/Arachide']::text[], updated_at = NOW()
 WHERE slug = 'arachide';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/tomate.jpg', credit_photo = 'Wilfredo Rodríguez (Wilfredor) · CC0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Tomatoes_at_a_market_in_Maracaibo.jpg', nom_scientifique = 'Solanum lycopersicum',
       noms_locaux = ARRAY['Swahili : nyanya', 'Haoussa : tumatur', 'Yoruba : tòmátì']::text[], climat = 'Demande de la chaleur (20 à 30 °C), beaucoup de soleil et un arrosage régulier ; elle craint le gel et les pluies trop fortes. En Afrique, elle se cultive surtout en saison sèche, irriguée.',
       producteurs = ARRAY['EG', 'NG', 'MA', 'TN', 'DZ']::text[], proprietes = 'Riche en eau, en vitamine C et en lycopène, le pigment rouge qui est un antioxydant ; pauvre en calories.',
       usages = 'Base de presque toutes les sauces d''Afrique de l''Ouest, du riz jollof, des salades d''Afrique du Nord.', sources = ARRAY['https://www.fao.org/faostat/fr/#data/QCL', 'https://fr.wikipedia.org/wiki/Tomate']::text[], updated_at = NOW()
 WHERE slug = 'tomate';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/patate-douce.jpg', credit_photo = 'Samsule2 · CC BY-SA 4.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Pile_of_Sweet_Potatoes_at_Barkin_Dogo_Market,_Kaduna_North_01.jpg', nom_scientifique = 'Ipomoea batatas',
       noms_locaux = ARRAY['Swahili : kiazi kitamu', 'Haoussa : dankali']::text[], climat = 'Plante tropicale qui aime la chaleur (plus de 20 °C) et pousse sur des sols pauvres, avec peu d''eau. Elle se bouture facilement, d''où sa place dans les jardins familiaux d''Afrique de l''Est.',
       producteurs = ARRAY['MW', 'TZ', 'NG', 'AO', 'UG']::text[], proprietes = 'Riche en amidon, en fibres et, pour les variétés à chair orange, en bêta-carotène (provitamine A), utilisé contre les carences en vitamine A.',
       usages = 'Cuite à l''eau, frite ou grillée, ajoutée aux ragoûts ; ses feuilles se mangent aussi.', sources = ARRAY['https://www.fao.org/faostat/fr/#data/QCL', 'https://fr.wikipedia.org/wiki/Patate_douce']::text[], updated_at = NOW()
 WHERE slug = 'patate-douce';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/oignon.jpg', credit_photo = 'Weyham · CC BY-SA 4.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Onions_at_Bakin_Dogo_market_Kaduna_01.jpg', nom_scientifique = 'Allium cepa',
       noms_locaux = ARRAY['Wolof : soble', 'Haoussa : albasa', 'Swahili : kitunguu']::text[], climat = 'Préfère un climat frais pendant sa croissance puis sec et chaud pour former son bulbe. Au Sahel, on le cultive en saison sèche et fraîche, en maraîchage irrigué : l''oignon violet de Galmi, au Niger, est réputé dans toute la région.',
       producteurs = ARRAY['EG', 'DZ', 'NG', 'NE', 'SD']::text[], proprietes = 'Apporte des fibres, de la vitamine C et des composés soufrés qui lui donnent son goût piquant.',
       usages = 'Base aromatique de très nombreux plats : yassa, mafé, sauces et ragoûts.', sources = ARRAY['https://www.fao.org/faostat/fr/#data/QCL', 'https://fr.wikipedia.org/wiki/Oignon']::text[], updated_at = NOW()
 WHERE slug = 'oignon';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/piment.jpg', credit_photo = 'Blossom Ozurumba · CC BY-SA 4.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Nigerian_Scotch_Bonnet_Pepper.jpg', nom_scientifique = 'Capsicum annuum, Capsicum chinense',
       noms_locaux = ARRAY['Wolof : kaani', 'Haoussa : barkono', 'Yoruba : ata', 'Swahili : pilipili']::text[], climat = 'Plante des pays chauds (20 à 30 °C), qui demande du soleil et des sols bien drainés. Il sèche facilement au soleil, ce qui permet de le conserver toute l''année.',
       producteurs = ARRAY['NG', 'EG', 'ET', 'GH', 'DZ']::text[], proprietes = 'Très riche en vitamine C ; sa saveur brûlante vient de la capsaïcine.',
       usages = 'Sauces pimentées, berbéré éthiopien, harissa tunisienne, piri-piri du Mozambique, condiments de table.', sources = ARRAY['https://www.fao.org/faostat/fr/#data/QCL', 'https://fr.wikipedia.org/wiki/Piment']::text[], updated_at = NOW()
 WHERE slug = 'piment';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/teff.jpg', credit_photo = 'Ji-Elle · CC BY-SA 3.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Lalibela-Teff.jpg', nom_scientifique = 'Eragrostis tef',
       noms_locaux = ARRAY['Amharique : ጤፍ (ṭef)', 'Tigrigna : ጣፍ (ṭaf)']::text[], climat = 'Céréale des hauts plateaux d''Éthiopie et d''Érythrée, de 1 800 à 2 100 m d''altitude. Elle supporte aussi bien les sols gorgés d''eau que les sécheresses, ce qui en fait une culture sûre.',
       producteurs = ARRAY['ET', 'ER']::text[], proprietes = 'Petit grain complet riche en fibres, en fer, en calcium et en protéines ; il ne contient pas de gluten.',
       usages = 'Farine de l''injera, la grande galette fermentée d''Éthiopie et d''Érythrée ; aussi en bouillie.', sources = ARRAY['https://fr.wikipedia.org/wiki/Teff', 'https://www.fao.org/faostat/fr/#data/QCL']::text[], updated_at = NOW()
 WHERE slug = 'teff';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/lentilles.jpg', credit_photo = 'Sanjay Acharya · CC BY-SA 4.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Split_Red_Lentil.jpg', nom_scientifique = 'Lens culinaris',
       noms_locaux = ARRAY['Amharique : ምስር (misir)', 'Arabe : ʿads']::text[], climat = 'Légumineuse des climats tempérés ou des hautes terres fraîches ; elle supporte la sécheresse mais pas la grande chaleur. En Afrique, elle se cultive sur les plateaux d''Éthiopie et au Maghreb.',
       producteurs = ARRAY['ET', 'MA']::text[], proprietes = 'Riche en protéines végétales, en fibres, en fer et en folates (vitamine B9).',
       usages = 'Misir wat éthiopien, koshari égyptien, soupes et harira.', sources = ARRAY['https://www.fao.org/faostat/fr/#data/QCL', 'https://fr.wikipedia.org/wiki/Lentille_cultivée']::text[], updated_at = NOW()
 WHERE slug = 'lentilles';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/raisins-secs.jpg', credit_photo = 'Paweł Kuźniar (Jojo_1, Jojo) · CC BY-SA 3.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Raisins_01.jpg', nom_scientifique = 'Vitis vinifera (fruit séché)',
       noms_locaux = ARRAY['Arabe : zabīb', 'Afrikaans : rosyne']::text[], climat = 'La vigne veut des étés chauds et secs et des hivers frais : un climat méditerranéen. En Afrique du Sud, les raisins sèchent au soleil le long du fleuve Orange.',
       producteurs = ARRAY['ZA', 'EG']::text[], proprietes = 'Concentré de sucres naturels, de fibres et de potassium ; se conserve longtemps.',
       usages = 'Bobotie sud-africain, couscous sucrés, tajines, pâtisseries.', sources = ARRAY['https://fr.wikipedia.org/wiki/Raisin_sec', 'https://www.fao.org/faostat/fr/#data/QCL']::text[], updated_at = NOW()
 WHERE slug = 'raisins-secs';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/curcuma.jpg', credit_photo = 'formulatehealth · CC BY 2.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Turmeric_Root_and_Turmeric_Powder.jpg', nom_scientifique = 'Curcuma longa',
       noms_locaux = ARRAY['Swahili : manjano', 'Arabe : kurkum']::text[], climat = 'Plante des tropiques humides, qui veut de la chaleur, des pluies abondantes et des sols riches. On récolte sa racine (le rhizome), séchée puis broyée. L''Afrique en produit peu : l''Inde assure l''essentiel de la production mondiale.',
       producteurs = ARRAY[]::text[], proprietes = 'Son pigment jaune, la curcumine, colore les plats ; il apporte aussi du fer et du manganèse.',
       usages = 'Riz jaune du bobotie, mélanges d''épices comme le curry et le ras el-hanout.', sources = ARRAY['https://fr.wikipedia.org/wiki/Curcuma_longa']::text[], updated_at = NOW()
 WHERE slug = 'curcuma';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/riz.jpg', credit_photo = 'JoabJacob · CC BY-SA 4.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Rice_Grains_at_Bakin_Dogo_Market_Kaduna_North.jpg', nom_scientifique = 'Oryza sativa, Oryza glaberrima',
       noms_locaux = ARRAY['Wolof : ceeb', 'Haoussa : shinkafa', 'Swahili : mchele']::text[], climat = 'Céréale des climats chauds et humides, cultivée inondée ou en pluvial. Le riz africain (Oryza glaberrima), domestiqué il y a plus de 2 000 ans dans le delta intérieur du Niger, coexiste avec le riz asiatique.',
       producteurs = ARRAY['NG', 'EG', 'MG', 'TZ', 'ML']::text[], proprietes = 'Très riche en amidon : une source d''énergie ; il ne contient pas de gluten.',
       usages = 'Thiéboudienne, riz jollof, koshari, riz au gras, riz jaune du bobotie.', sources = ARRAY['https://www.fao.org/faostat/fr/#data/QCL', 'https://fr.wikipedia.org/wiki/Oryza_glaberrima']::text[], updated_at = NOW()
 WHERE slug = 'riz';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/laurier.jpg', credit_photo = 'Fumikas Sagisavas · CC0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Dried_bay_leaves_(20240502).jpg', nom_scientifique = 'Laurus nobilis',
       noms_locaux = ARRAY[]::text[], climat = 'Arbuste du pourtour méditerranéen, qui aime les étés secs et les hivers doux ; il pousse aussi au Maghreb. On cueille et sèche ses feuilles.',
       producteurs = ARRAY[]::text[], proprietes = 'Ses feuilles parfument les plats grâce à leurs huiles essentielles ; on les retire avant de servir.',
       usages = 'Bobotie, ragoûts, bouillons, marinades.', sources = ARRAY['https://fr.wikipedia.org/wiki/Laurier-sauce']::text[], updated_at = NOW()
 WHERE slug = 'laurier';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/curry.jpg', credit_photo = 'Thomas Steiner · CC BY-SA 3.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Curry_powder_in_the_spice-bazaar_in_Istanbul.jpg', nom_scientifique = 'Mélange d''épices (curcuma, coriandre, cumin, fenugrec, piment…)',
       noms_locaux = ARRAY['Swahili : bizari']::text[], climat = 'Ce n''est pas une plante mais un mélange, venu d''Inde. Il s''est installé en Afrique de l''Est et australe avec les communautés indiennes et les marchands de l''océan Indien.',
       producteurs = ARRAY[]::text[], proprietes = 'Ses épices apportent couleur et parfum ; le curcuma lui donne sa teinte jaune.',
       usages = 'Bobotie et curries de Durban (bunny chow), plats swahilis de la côte.', sources = ARRAY['https://fr.wikipedia.org/wiki/Curry_(épices)']::text[], updated_at = NOW()
 WHERE slug = 'curry';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/pois-chiches.jpg', credit_photo = 'Danielrosehill · CC BY 4.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Dried_chickpeas_for_sale_-_market_in_Israel.jpg', nom_scientifique = 'Cicer arietinum',
       noms_locaux = ARRAY['Arabe : ḥummuṣ', 'Amharique : ሽምብራ (shimbra)']::text[], climat = 'Légumineuse des climats secs et doux, semée en fin de saison des pluies pour mûrir sur l''humidité restante du sol. Elle supporte bien la sécheresse.',
       producteurs = ARRAY['ET', 'TZ', 'MA', 'SD']::text[], proprietes = 'Riche en protéines végétales, en fibres, en fer et en folates.',
       usages = 'Koshari, couscous, harira, shiro éthiopien (en farine).', sources = ARRAY['https://www.fao.org/faostat/fr/#data/QCL', 'https://fr.wikipedia.org/wiki/Pois_chiche']::text[], updated_at = NOW()
 WHERE slug = 'pois-chiches';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/mais.jpg', credit_photo = 'Nutrition, Food Safety & Health · CC0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Corn_on_the_cob_(sweet_corn).jpg', nom_scientifique = 'Zea mays',
       noms_locaux = ARRAY['Swahili : mahindi', 'Haoussa : masara', 'Wolof : mbóq']::text[], climat = 'Céréale des climats chauds, qui demande des pluies régulières pendant sa croissance. Arrivé des Amériques au XVIᵉ siècle, il est devenu l''aliment de base d''une grande partie de l''Afrique de l''Est et australe.',
       producteurs = ARRAY['ZA', 'NG', 'ET', 'EG', 'TZ']::text[], proprietes = 'Riche en amidon et en fibres ; les variétés jaunes apportent un peu de provitamine A.',
       usages = 'Ugali, nshima, pap, sadza (pâtes de farine), épis grillés, couscous de maïs.', sources = ARRAY['https://www.fao.org/faostat/fr/#data/QCL', 'https://fr.wikipedia.org/wiki/Maïs']::text[], updated_at = NOW()
 WHERE slug = 'mais';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/manioc.jpg', credit_photo = 'Kahoutoure · CC BY-SA 4.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Des_tubercules_de_manioc_dans_une_cuvette.jpg', nom_scientifique = 'Manihot esculenta',
       noms_locaux = ARRAY['Haoussa : rogo', 'Yoruba : ẹ̀gẹ́', 'Swahili : muhogo']::text[], climat = 'Arbuste tropical qui pousse là où d''autres cultures échouent : sols pauvres, pluies irrégulières. Ses racines peuvent rester en terre des mois, une réserve contre la disette. Le Nigeria en est le premier producteur mondial.',
       producteurs = ARRAY['NG', 'CD', 'GH', 'AO', 'CI']::text[], proprietes = 'Racine très riche en amidon ; elle doit être épluchée, rouie ou cuite pour éliminer ses composés toxiques. Ses feuilles sont riches en protéines.',
       usages = 'Attiéké, gari, foufou, chikwangue, matapa (feuilles pilées), tapioca.', sources = ARRAY['https://www.fao.org/faostat/fr/#data/QCL', 'https://fr.wikipedia.org/wiki/Manioc']::text[], updated_at = NOW()
 WHERE slug = 'manioc';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/pates.jpg', credit_photo = 'Popo le Chien · CC BY-SA 3.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Macaronis.jpeg', nom_scientifique = 'Triticum durum (blé dur)',
       noms_locaux = ARRAY['Arabe d''Égypte : makarōna']::text[], climat = 'Les pâtes sont faites de blé dur, une céréale des climats méditerranéens, semée en automne et récoltée au début de l''été. Le Maghreb en est un grand producteur et un grand consommateur.',
       producteurs = ARRAY['DZ', 'MA', 'TN']::text[], proprietes = 'Riches en amidon, avec un peu de protéines ; une source d''énergie qui se conserve bien.',
       usages = 'Koshari égyptien, macaronis du Maghreb, pâtes au poisson tunisiennes.', sources = ARRAY['https://fr.wikipedia.org/wiki/Blé_dur']::text[], updated_at = NOW()
 WHERE slug = 'pates';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/coco.jpg', credit_photo = 'Clockery · CC BY 3.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Coconut_halves.JPG', nom_scientifique = 'Cocos nucifera',
       noms_locaux = ARRAY['Swahili : nazi']::text[], climat = 'Palmier des côtes tropicales, chaudes et humides, qui supporte l''air salé. On le trouve tout le long de l''océan Indien et du golfe de Guinée.',
       producteurs = ARRAY['TZ', 'GH', 'CI', 'MZ', 'KE']::text[], proprietes = 'Le lait de coco, tiré de la chair râpée, est riche en matières grasses et donne de l''onctuosité.',
       usages = 'Matapa du Mozambique, plats swahilis, riz au coco, sauces de poisson.', sources = ARRAY['https://www.fao.org/faostat/fr/#data/QCL', 'https://fr.wikipedia.org/wiki/Cocotier']::text[], updated_at = NOW()
 WHERE slug = 'coco';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/ail.jpg', credit_photo = 'Matthew Pilachowski matthewpilachowski · CC0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Garlic_Bulbs_(Unsplash).jpg', nom_scientifique = 'Allium sativum',
       noms_locaux = ARRAY['Swahili : kitunguu saumu', 'Arabe : thūm']::text[], climat = 'Se plante en saison fraîche et se récolte quand il fait sec ; il aime le soleil et les sols drainés. L''Égypte en est un grand producteur.',
       producteurs = ARRAY['EG', 'ET', 'DZ']::text[], proprietes = 'Riche en composés soufrés au goût puissant, utilisé depuis l''Antiquité pour la santé.',
       usages = 'Matapa, sauces, marinades, toum et plats d''Afrique du Nord.', sources = ARRAY['https://www.fao.org/faostat/fr/#data/QCL', 'https://fr.wikipedia.org/wiki/Ail_cultivé']::text[], updated_at = NOW()
 WHERE slug = 'ail';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/crevettes.jpg', credit_photo = 'Fumikas Sagisavas · CC0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Raw_shrimp.jpg', nom_scientifique = 'Penaeus, Farfantepenaeus',
       noms_locaux = ARRAY['Swahili : kamba']::text[], climat = 'Pêchées dans les eaux chaudes et les estuaires de l''océan Indien et de l''Atlantique : le banc de Sofala, au Mozambique, est l''une des grandes zones de pêche du continent.',
       producteurs = ARRAY['MZ', 'MG', 'NG']::text[], proprietes = 'Riches en protéines, en iode, en sélénium et en vitamine B12 ; pauvres en graisses.',
       usages = 'Matapa aux crevettes, caril de camarão, riz aux fruits de mer.', sources = ARRAY['https://fr.wikipedia.org/wiki/Crevette']::text[], updated_at = NOW()
 WHERE slug = 'crevettes';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/oeufs.jpg', credit_photo = 'George Chernilevsky · CC BY-SA 4.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Eggs_in_basket_2020_G1.jpg', nom_scientifique = 'Gallus gallus domesticus (poule)',
       noms_locaux = ARRAY['Swahili : mayai', 'Haoussa : ƙwai']::text[], climat = 'La poule s''élève sous tous les climats, en basse-cour ou en élevage ; c''est l''une des sources de protéines les plus répandues du continent.',
       producteurs = ARRAY['NG', 'ZA', 'EG', 'MA']::text[], proprietes = 'Protéines complètes, vitamines B12 et D, choline.',
       usages = 'Le nappage doré du bobotie, les œufs durs du doro wat, les omelettes de rue.', sources = ARRAY['https://www.fao.org/faostat/fr/#data/QCL', 'https://fr.wikipedia.org/wiki/Œuf_de_poule']::text[], updated_at = NOW()
 WHERE slug = 'oeufs';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/chutney.jpg', credit_photo = 'Biswarup Ganguly · CC BY 3.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Mixed_Fruit_Chutney_-_Kolkata_2014-01-27_7539.JPG', nom_scientifique = 'Préparation de fruits cuits au vinaigre et au sucre',
       noms_locaux = ARRAY['Afrikaans : blatjang']::text[], climat = 'Une préparation, pas une plante : les fruits (abricots, pêches, mangues) viennent des vergers du Cap. Le chutney est arrivé avec les communautés d''Asie du Sud et du Sud-Est installées au Cap.',
       producteurs = ARRAY['ZA']::text[], proprietes = 'Sucré et acide, il relève les plats épicés ; riche en sucres.',
       usages = 'Dans et à côté du bobotie, avec les curries du Cap.', sources = ARRAY['https://fr.wikipedia.org/wiki/Chutney']::text[], updated_at = NOW()
 WHERE slug = 'chutney';

UPDATE jeu.ingredient SET
       photo_url = '/medias-cuisine/gombo.jpg', credit_photo = 'JoabJacob · CC BY-SA 4.0',
       source_photo_url = 'https://commons.wikimedia.org/wiki/File:Okra_at_Bakin_Dogo_Market_Kaduna_North_01.jpg', nom_scientifique = 'Abelmoschus esculentus',
       noms_locaux = ARRAY['Wolof : kànja', 'Haoussa : kuɓewa', 'Yoruba : ilá', 'Swahili : bamia']::text[], climat = 'Plante des pays chauds (plus de 20 °C), qui supporte la sécheresse. Probablement domestiqué en Afrique (Éthiopie ou Afrique de l''Ouest) ; le Nigeria est l''un des premiers producteurs mondiaux.',
       producteurs = ARRAY['NG', 'CI', 'ML', 'SD', 'CM']::text[], proprietes = 'Riche en fibres et en mucilage, qui épaissit les sauces ; apporte de la vitamine C et du calcium.',
       usages = 'Soupe kandia, sauce gombo, soupe ilá, bamia d''Égypte et du Soudan.', sources = ARRAY['https://www.fao.org/faostat/fr/#data/QCL', 'https://fr.wikipedia.org/wiki/Gombo']::text[], updated_at = NOW()
 WHERE slug = 'gombo';

DO $$
DECLARE n INT;
BEGIN
  SELECT count(*) INTO n FROM jeu.ingredient WHERE photo_url IS NOT NULL;
  RAISE NOTICE '% ingrédient(s) avec fiche et photo', n;
END $$;

COMMIT;
