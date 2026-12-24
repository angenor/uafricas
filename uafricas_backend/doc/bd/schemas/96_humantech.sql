-- ============================================================================
-- 96 : Humantech, les bibliothèques vivantes (maquette de l'équipe design,
--      `Bouillons/humantech-a-envoyer.zip`, LISEZMOI « Côté serveur »)
-- ============================================================================
--
-- Une seule page, /bibliotheque/humaine, sur les routes existantes
-- `/api/bibliotheques-humaines` et les nouvelles `/api/humantech`
-- (`handlers/humantech.rs`, `handlers/admin/humantech.rs`).
--
--   iam.demande_biblio_humaine  la fiche : gagne les champs de la page (profil,
--                               situation, pays libre, sujets, langues, durées,
--                               formats, inscription d'un proche, photo,
--                               consentement) et la VÉRIFICATION d'identité
--   iam.specialite_bibliotheque reçoit les 252 sujets de la page
--   iam.humantech_demande       les questions des abonnés (« Demandes »)
--   iam.humantech_reponse       la réponse d'une bibliothèque vivante validée
--   iam.humantech_signalement   signalement d'une demande vers la modération
--   iam.humantech_rencontre     une demande de rencontre (gratuite)
--   iam.humantech_recit         un récit enregistré, publié dans Librafrica
--                               après validation
--
-- « Validée » (statut 'valide') : la fiche est publiée. « Vérifiée »
-- (verifiee_le) : l'identité a été contrôlée en appel vidéo. La pièce
-- d'identité n'est JAMAIS enregistrée : on garde qui a vérifié, quand, et si
-- l'accord de l'aîné a été entendu (fiche inscrite par un proche).
--
-- Additive et rejouable. À appliquer AVANT le déploiement.
-- ============================================================================

BEGIN;

-- ── 1. La fiche ────────────────────────────────────────────────────────────
ALTER TABLE iam.demande_biblio_humaine
    ADD COLUMN IF NOT EXISTS profil              VARCHAR(120),
    ADD COLUMN IF NOT EXISTS situation           VARCHAR(20),
    -- Le pays tel que la page le nomme : hors d'Afrique et « Mayotte (Comores) »
    -- compris. `pays_origine_id` reste posé quand le nom est connu de shared.pays.
    ADD COLUMN IF NOT EXISTS pays_nom            VARCHAR(120),
    -- Les sujets tels que choisis, dans l'ordre (le premier donne la couleur de
    -- la fiche). Un sujet inconnu des 252 est créé dans specialite_bibliotheque
    -- à la validation de la fiche : jusque-là, il attend.
    ADD COLUMN IF NOT EXISTS sujets              TEXT[] NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS langues             TEXT[] NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS durees              TEXT[] NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS formats             TEXT[] NOT NULL DEFAULT '{}',
    ADD COLUMN IF NOT EXISTS inscrit_pour        VARCHAR(10) NOT NULL DEFAULT 'moi',
    ADD COLUMN IF NOT EXISTS nom_personne        VARCHAR(120),
    ADD COLUMN IF NOT EXISTS photo_url           TEXT,
    ADD COLUMN IF NOT EXISTS photo_du_compte     BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN IF NOT EXISTS consentement_at     TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS verifiee_par        UUID REFERENCES iam.utilisateur(id),
    ADD COLUMN IF NOT EXISTS verifiee_le         TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS accord_aine_entendu BOOLEAN;

ALTER TABLE iam.demande_biblio_humaine
    DROP CONSTRAINT IF EXISTS ck_demande_biblio_situation,
    DROP CONSTRAINT IF EXISTS ck_demande_biblio_pour,
    DROP CONSTRAINT IF EXISTS ck_demande_biblio_proche,
    DROP CONSTRAINT IF EXISTS ck_demande_biblio_durees,
    DROP CONSTRAINT IF EXISTS ck_demande_biblio_formats,
    DROP CONSTRAINT IF EXISTS ck_demande_biblio_verification;
ALTER TABLE iam.demande_biblio_humaine
    ADD CONSTRAINT ck_demande_biblio_situation
        CHECK (situation IS NULL OR situation IN ('afrique', 'diaspora', 'afrodescendant')),
    ADD CONSTRAINT ck_demande_biblio_pour CHECK (inscrit_pour IN ('moi', 'proche')),
    -- Un proche inscrit un aîné : le nom de l'aîné est exigé, la photo du
    -- compte (celle du proche) n'est jamais la sienne.
    ADD CONSTRAINT ck_demande_biblio_proche CHECK (
        inscrit_pour = 'moi'
        OR (btrim(COALESCE(nom_personne, '')) <> '' AND NOT photo_du_compte)),
    ADD CONSTRAINT ck_demande_biblio_durees
        CHECK (durees <@ ARRAY['30 min', '1 h', '1 h 30', '2 h']::TEXT[]),
    ADD CONSTRAINT ck_demande_biblio_formats
        CHECK (formats <@ ARRAY['En personne', 'En visio', 'Récit enregistré', 'Veillée en direct']::TEXT[]),
    -- Qui a vérifié et quand vont ensemble ; on ne vérifie qu'une fiche validée.
    ADD CONSTRAINT ck_demande_biblio_verification CHECK (
        (verifiee_le IS NULL AND verifiee_par IS NULL AND accord_aine_entendu IS NULL)
        OR (verifiee_le IS NOT NULL AND verifiee_par IS NOT NULL AND accord_aine_entendu IS NOT NULL
            AND statut = 'valide'));

-- ── 2. Les 252 sujets de la page (`donnees/sujets.js`, maquette du 15/12/2026) ──
-- Slugs préfixés : aucun ne heurte une spécialité déjà semée.
INSERT INTO iam.specialite_bibliotheque (nom, slug) VALUES
    ('Histoire générale de l’Afrique', 'humantech-histoire-generale-de-l-afrique'),
    ('Les royaumes et empires africains (Ghana, Mali, Songhaï, Kongo, Monomotapa…)', 'humantech-les-royaumes-et-empires-africains-ghana-mali-songhai-kongo-monomotapa'),
    ('L’Égypte ancienne et la Nubie', 'humantech-l-egypte-ancienne-et-la-nubie'),
    ('Le royaume d’Aksoum et l’Éthiopie ancienne', 'humantech-le-royaume-d-aksoum-et-l-ethiopie-ancienne'),
    ('Les cités-États swahilies', 'humantech-les-cites-etats-swahilies'),
    ('Les royaumes du Dahomey, ashanti et yoruba', 'humantech-les-royaumes-du-dahomey-ashanti-et-yoruba'),
    ('L’histoire de mon village et de ses fondateurs', 'humantech-l-histoire-de-mon-village-et-de-ses-fondateurs'),
    ('L’histoire d’un clan ou d’une lignée', 'humantech-l-histoire-d-un-clan-ou-d-une-lignee'),
    ('La colonisation', 'humantech-la-colonisation'),
    ('La conférence de Berlin et le partage de l’Afrique', 'humantech-la-conference-de-berlin-et-le-partage-de-l-afrique'),
    ('Le travail forcé et l’indigénat', 'humantech-le-travail-force-et-l-indigenat'),
    ('Les résistances à la colonisation', 'humantech-les-resistances-a-la-colonisation'),
    ('Les indépendances africaines', 'humantech-les-independances-africaines'),
    ('Les luttes de libération (Algérie, Kenya, Angola, Mozambique, Guinée-Bissau…)', 'humantech-les-luttes-de-liberation-algerie-kenya-angola-mozambique-guinee-bissau'),
    ('L’apartheid et sa fin', 'humantech-l-apartheid-et-sa-fin'),
    ('Les guerres et conflits vécus', 'humantech-les-guerres-et-conflits-vecus'),
    ('Les grandes famines et sécheresses', 'humantech-les-grandes-famines-et-secheresses'),
    ('Les épidémies vécues et leur gestion', 'humantech-les-epidemies-vecues-et-leur-gestion'),
    ('Les tirailleurs et anciens combattants', 'humantech-les-tirailleurs-et-anciens-combattants'),
    ('Les grands événements politiques depuis les indépendances', 'humantech-les-grands-evenements-politiques-depuis-les-independances'),
    ('Les lieux de mémoire (Gorée, Ouidah, Robben Island…)', 'humantech-les-lieux-de-memoire-goree-ouidah-robben-island'),
    ('Les archives familiales et photos anciennes', 'humantech-les-archives-familiales-et-photos-anciennes'),
    ('Hommes historiques populaires', 'humantech-hommes-historiques-populaires'),
    ('Femmes qui ont marqué l’histoire', 'humantech-femmes-qui-ont-marque-l-histoire'),
    ('Soundjata Keïta et la Charte du Manden', 'humantech-soundjata-keita-et-la-charte-du-manden'),
    ('Kankou Moussa et l’empire du Mali', 'humantech-kankou-moussa-et-l-empire-du-mali'),
    ('La reine Nzinga', 'humantech-la-reine-nzinga'),
    ('Chaka Zoulou', 'humantech-chaka-zoulou'),
    ('Samory Touré', 'humantech-samory-toure'),
    ('El Hadj Omar Tall', 'humantech-el-hadj-omar-tall'),
    ('Lat Dior', 'humantech-lat-dior'),
    ('Béhanzin', 'humantech-behanzin'),
    ('Yaa Asantewaa', 'humantech-yaa-asantewaa'),
    ('Kimpa Vita', 'humantech-kimpa-vita'),
    ('Aline Sitoé Diatta', 'humantech-aline-sitoe-diatta'),
    ('La reine Pokou', 'humantech-la-reine-pokou'),
    ('Kwame Nkrumah', 'humantech-kwame-nkrumah'),
    ('Patrice Lumumba', 'humantech-patrice-lumumba'),
    ('Thomas Sankara', 'humantech-thomas-sankara'),
    ('Nelson Mandela', 'humantech-nelson-mandela'),
    ('Cheikh Anta Diop', 'humantech-cheikh-anta-diop'),
    ('Wangari Maathai', 'humantech-wangari-maathai'),
    ('Les héros locaux de ma région', 'humantech-les-heros-locaux-de-ma-region'),
    ('Les grands sportifs africains', 'humantech-les-grands-sportifs-africains'),
    ('Rites et initiations de peuples', 'humantech-rites-et-initiations-de-peuples'),
    ('Totems et interdits', 'humantech-totems-et-interdits'),
    ('Les rites de passage à l’âge adulte', 'humantech-les-rites-de-passage-a-l-age-adulte'),
    ('La circoncision et la retraite initiatique', 'humantech-la-circoncision-et-la-retraite-initiatique'),
    ('Les bois sacrés et lieux sacrés', 'humantech-les-bois-sacres-et-lieux-sacres'),
    ('Les masques et sociétés de masques', 'humantech-les-masques-et-societes-de-masques'),
    ('Le Kankourang et les masques mandingues', 'humantech-le-kankourang-et-les-masques-mandingues'),
    ('Le Gerewol des Peuls Wodaabe', 'humantech-le-gerewol-des-peuls-wodaabe'),
    ('Les fêtes des récoltes et de l’igname', 'humantech-les-fetes-des-recoltes-et-de-l-igname'),
    ('Les rites agraires et les rites de pluie', 'humantech-les-rites-agraires-et-les-rites-de-pluie'),
    ('L’intronisation des rois et des chefs', 'humantech-l-intronisation-des-rois-et-des-chefs'),
    ('La naissance, le baptême et le choix du nom', 'humantech-la-naissance-le-bapteme-et-le-choix-du-nom'),
    ('Les funérailles et le deuil', 'humantech-les-funerailles-et-le-deuil'),
    ('Le veuvage et ses rites', 'humantech-le-veuvage-et-ses-rites'),
    ('Les tabous alimentaires', 'humantech-les-tabous-alimentaires'),
    ('Les fêtes de village et les fêtes de génération', 'humantech-les-fetes-de-village-et-les-fetes-de-generation'),
    ('Les tenues et objets de cérémonie', 'humantech-les-tenues-et-objets-de-ceremonie'),
    ('Spirituel et religions', 'humantech-spirituel-et-religions'),
    ('Les religions traditionnelles africaines', 'humantech-les-religions-traditionnelles-africaines'),
    ('Le culte des ancêtres', 'humantech-le-culte-des-ancetres'),
    ('Les esprits de la nature et les génies', 'humantech-les-esprits-de-la-nature-et-les-genies'),
    ('Le vaudou au Bénin et au Togo', 'humantech-le-vaudou-au-benin-et-au-togo'),
    ('L’Ifa et le Fa : la divination yoruba et fon', 'humantech-l-ifa-et-le-fa-la-divination-yoruba-et-fon'),
    ('Les orishas', 'humantech-les-orishas'),
    ('Le Bwiti au Gabon', 'humantech-le-bwiti-au-gabon'),
    ('Les cultes de possession (ndöp, zar, bori, holey…)', 'humantech-les-cultes-de-possession-ndop-zar-bori-holey'),
    ('La spiritualité de l’Égypte ancienne et la Maât', 'humantech-la-spiritualite-de-l-egypte-ancienne-et-la-maat'),
    ('L’islam en Afrique', 'humantech-l-islam-en-afrique'),
    ('Les confréries soufies (mouride, tidjane, qadiriyya…)', 'humantech-les-confreries-soufies-mouride-tidjane-qadiriyya'),
    ('Le christianisme éthiopien et copte', 'humantech-le-christianisme-ethiopien-et-copte'),
    ('Les Églises africaines (kimbanguisme, harrisme…)', 'humantech-les-eglises-africaines-kimbanguisme-harrisme'),
    ('Les Beta Israël et le judaïsme en Afrique', 'humantech-les-beta-israel-et-le-judaisme-en-afrique'),
    ('Candomblé, santería et vaudou haïtien', 'humantech-candomble-santeria-et-vaudou-haitien'),
    ('Le rastafarisme', 'humantech-le-rastafarisme'),
    ('Les lieux saints et pèlerinages (Touba, Lalibela, Osun-Osogbo…)', 'humantech-les-lieux-saints-et-pelerinages-touba-lalibela-osun-osogbo'),
    ('Les prières, chants et invocations', 'humantech-les-prieres-chants-et-invocations'),
    ('La divination et les devins', 'humantech-la-divination-et-les-devins'),
    ('Les rêves et leur interprétation', 'humantech-les-reves-et-leur-interpretation'),
    ('La sorcellerie : croyances et réalités sociales', 'humantech-la-sorcellerie-croyances-et-realites-sociales'),
    ('Les syncrétismes religieux', 'humantech-les-syncretismes-religieux'),
    ('Le dialogue entre religions', 'humantech-le-dialogue-entre-religions'),
    ('Contes et proverbes', 'humantech-contes-et-proverbes'),
    ('Les devinettes', 'humantech-les-devinettes'),
    ('Les épopées (Soundjata, Chaka, Mwindo…)', 'humantech-les-epopees-soundjata-chaka-mwindo'),
    ('Les récits de griots et la généalogie chantée', 'humantech-les-recits-de-griots-et-la-genealogie-chantee'),
    ('Les mythes de création', 'humantech-les-mythes-de-creation'),
    ('Les fables animalières (Leuk le lièvre, Anansi…)', 'humantech-les-fables-animalieres-leuk-le-lievre-anansi'),
    ('Les chants de berceuse', 'humantech-les-chants-de-berceuse'),
    ('Les chants de travail', 'humantech-les-chants-de-travail'),
    ('Les louanges et devises claniques', 'humantech-les-louanges-et-devises-claniques'),
    ('Les langues africaines', 'humantech-les-langues-africaines'),
    ('Apprendre une langue africaine (wolof, swahili, lingala, bambara, yoruba…)', 'humantech-apprendre-une-langue-africaine-wolof-swahili-lingala-bambara-yoruba'),
    ('Les noms et leur signification', 'humantech-les-noms-et-leur-signification'),
    ('Les écritures africaines (n’ko, ajami, tifinagh, vaï, guèze, nsibidi…)', 'humantech-les-ecritures-africaines-n-ko-ajami-tifinagh-vai-gueze-nsibidi'),
    ('Les symboles adinkra', 'humantech-les-symboles-adinkra'),
    ('Le tambour parlant', 'humantech-le-tambour-parlant'),
    ('L’art de prendre la parole', 'humantech-l-art-de-prendre-la-parole'),
    ('Culture générale', 'humantech-culture-generale'),
    ('La kora', 'humantech-la-kora'),
    ('Le balafon', 'humantech-le-balafon'),
    ('Le djembé et les percussions', 'humantech-le-djembe-et-les-percussions'),
    ('Le ngoni', 'humantech-le-ngoni'),
    ('La mbira', 'humantech-la-mbira'),
    ('L’imzad et la musique touarègue', 'humantech-l-imzad-et-la-musique-touaregue'),
    ('Les chants polyphoniques', 'humantech-les-chants-polyphoniques'),
    ('Les danses traditionnelles', 'humantech-les-danses-traditionnelles'),
    ('La rumba congolaise', 'humantech-la-rumba-congolaise'),
    ('Le highlife, l’afrobeat et le mbalax', 'humantech-le-highlife-l-afrobeat-et-le-mbalax'),
    ('La musique gnaoua', 'humantech-la-musique-gnaoua'),
    ('Les griots musiciens', 'humantech-les-griots-musiciens'),
    ('L’art des masques', 'humantech-l-art-des-masques'),
    ('La peinture sous verre', 'humantech-la-peinture-sous-verre'),
    ('Les peintures murales (ndébélé, kassena…)', 'humantech-les-peintures-murales-ndebele-kassena'),
    ('Les scarifications : histoire et sens', 'humantech-les-scarifications-histoire-et-sens'),
    ('Mariage en Afrique', 'humantech-mariage-en-afrique'),
    ('La dot et les fiançailles', 'humantech-la-dot-et-les-fiancailles'),
    ('Le mariage coutumier, religieux et civil', 'humantech-le-mariage-coutumier-religieux-et-civil'),
    ('La polygamie : histoire et débats', 'humantech-la-polygamie-histoire-et-debats'),
    ('La place de la belle-famille', 'humantech-la-place-de-la-belle-famille'),
    ('L’éducation des enfants', 'humantech-l-education-des-enfants'),
    ('Éducation et conseils à l’africaine', 'humantech-education-et-conseils-a-l-africaine'),
    ('Le respect des aînés', 'humantech-le-respect-des-aines'),
    ('Les classes d’âge', 'humantech-les-classes-d-age'),
    ('La parenté à plaisanterie et le cousinage', 'humantech-la-parente-a-plaisanterie-et-le-cousinage'),
    ('Alliances entre peuples', 'humantech-alliances-entre-peuples'),
    ('Le rôle de l’oncle maternel et les sociétés matrilinéaires', 'humantech-le-role-de-l-oncle-maternel-et-les-societes-matrilineaires'),
    ('L’organisation sociale traditionnelle', 'humantech-l-organisation-sociale-traditionnelle'),
    ('La solidarité et l’entraide (travail collectif, tontines…)', 'humantech-la-solidarite-et-l-entraide-travail-collectif-tontines'),
    ('L’hospitalité (téranga, akwaaba…)', 'humantech-l-hospitalite-teranga-akwaaba'),
    ('La palabre et le règlement des conflits', 'humantech-la-palabre-et-le-reglement-des-conflits'),
    ('La justice coutumière', 'humantech-la-justice-coutumiere'),
    ('La place des femmes dans la société', 'humantech-la-place-des-femmes-dans-la-societe'),
    ('La place des jeunes', 'humantech-la-place-des-jeunes'),
    ('Le dialogue entre générations', 'humantech-le-dialogue-entre-generations'),
    ('Société africaine', 'humantech-societe-africaine'),
    ('La vie au village d’hier à aujourd’hui', 'humantech-la-vie-au-village-d-hier-a-aujourd-hui'),
    ('L’exode rural et la vie en ville', 'humantech-l-exode-rural-et-la-vie-en-ville'),
    ('La cuisine de ma région', 'humantech-la-cuisine-de-ma-region'),
    ('Le couscous', 'humantech-le-couscous'),
    ('Le ceebu jën', 'humantech-le-ceebu-jen'),
    ('Le fonio, le mil et le sorgho', 'humantech-le-fonio-le-mil-et-le-sorgho'),
    ('La conservation des aliments', 'humantech-la-conservation-des-aliments'),
    ('Les boissons traditionnelles', 'humantech-les-boissons-traditionnelles'),
    ('Les épices et condiments', 'humantech-les-epices-et-condiments'),
    ('Les plantes médicinales', 'humantech-les-plantes-medicinales'),
    ('La pharmacopée traditionnelle', 'humantech-la-pharmacopee-traditionnelle'),
    ('Les soins de la mère et du bébé', 'humantech-les-soins-de-la-mere-et-du-bebe'),
    ('Le massage traditionnel', 'humantech-le-massage-traditionnel'),
    ('Médecine traditionnelle et médecine moderne', 'humantech-medecine-traditionnelle-et-medecine-moderne'),
    ('L’alimentation et la santé', 'humantech-l-alimentation-et-la-sante'),
    ('Bonnes pratiques africaines', 'humantech-bonnes-pratiques-africaines'),
    ('Les tontines et la finance solidaire', 'humantech-les-tontines-et-la-finance-solidaire'),
    ('Le commerce transsaharien', 'humantech-le-commerce-transsaharien'),
    ('Les marchés et le commerce de détail', 'humantech-les-marches-et-le-commerce-de-detail'),
    ('Les anciennes monnaies (cauris, barres de fer…)', 'humantech-les-anciennes-monnaies-cauris-barres-de-fer'),
    ('Le foncier coutumier et la terre', 'humantech-le-foncier-coutumier-et-la-terre'),
    ('La chefferie traditionnelle', 'humantech-la-chefferie-traditionnelle'),
    ('La Charte du Manden (Kouroukan Fouga)', 'humantech-la-charte-du-manden-kouroukan-fouga'),
    ('L’ubuntu et la philosophie africaine', 'humantech-l-ubuntu-et-la-philosophie-africaine'),
    ('Les valeurs : honneur, parole donnée, jom, pulaaku', 'humantech-les-valeurs-honneur-parole-donnee-jom-pulaaku'),
    ('La gestion des biens communs', 'humantech-la-gestion-des-biens-communs'),
    ('Entreprendre en Afrique', 'humantech-entreprendre-en-afrique'),
    ('Réussir avec peu de moyens', 'humantech-reussir-avec-peu-de-moyens'),
    ('Le panafricanisme', 'humantech-le-panafricanisme'),
    ('Les mathématiques africaines (os d’Ishango, numération, fractales)', 'humantech-les-mathematiques-africaines-os-d-ishango-numeration-fractales'),
    ('Les dessins sur le sable (sona) et la géométrie', 'humantech-les-dessins-sur-le-sable-sona-et-la-geometrie'),
    ('L’awalé et les jeux de stratégie', 'humantech-l-awale-et-les-jeux-de-strategie'),
    ('Les systèmes de mesure, de poids et de calcul', 'humantech-les-systemes-de-mesure-de-poids-et-de-calcul'),
    ('L’astronomie africaine (Nabta Playa, étoiles et saisons)', 'humantech-l-astronomie-africaine-nabta-playa-etoiles-et-saisons'),
    ('Astronomie et calendriers africains', 'humantech-astronomie-et-calendriers-africains'),
    ('Lire le ciel et prévoir la pluie', 'humantech-lire-le-ciel-et-prevoir-la-pluie'),
    ('La médecine de l’Égypte ancienne', 'humantech-la-medecine-de-l-egypte-ancienne'),
    ('La variolisation et la médecine préventive traditionnelle', 'humantech-la-variolisation-et-la-medecine-preventive-traditionnelle'),
    ('La chirurgie et les soins traditionnels', 'humantech-la-chirurgie-et-les-soins-traditionnels'),
    ('La métallurgie ancienne du fer (Nok, Méroé…)', 'humantech-la-metallurgie-ancienne-du-fer-nok-meroe'),
    ('La chimie des teintures et des pigments', 'humantech-la-chimie-des-teintures-et-des-pigments'),
    ('L’architecture et l’ingénierie (pyramides, Grand Zimbabwe, Djenné…)', 'humantech-l-architecture-et-l-ingenierie-pyramides-grand-zimbabwe-djenne'),
    ('L’hydraulique et les foggaras', 'humantech-l-hydraulique-et-les-foggaras'),
    ('L’agronomie africaine (mil, sorgho, igname, riz africain)', 'humantech-l-agronomie-africaine-mil-sorgho-igname-riz-africain'),
    ('La navigation et les routes commerciales', 'humantech-la-navigation-et-les-routes-commerciales'),
    ('Les manuscrits scientifiques de Tombouctou', 'humantech-les-manuscrits-scientifiques-de-tombouctou'),
    ('Les inventions et innovations africaines', 'humantech-les-inventions-et-innovations-africaines'),
    ('Les scientifiques africains d’aujourd’hui', 'humantech-les-scientifiques-africains-d-aujourd-hui'),
    ('Savoirs endogènes et sciences modernes : le dialogue', 'humantech-savoirs-endogenes-et-sciences-modernes-le-dialogue'),
    ('Les saisons et les travaux agricoles', 'humantech-les-saisons-et-les-travaux-agricoles'),
    ('La gestion de l’eau et des puits', 'humantech-la-gestion-de-l-eau-et-des-puits'),
    ('La protection des forêts et des bois sacrés', 'humantech-la-protection-des-forets-et-des-bois-sacres'),
    ('Les plantes et leurs usages', 'humantech-les-plantes-et-leurs-usages'),
    ('Les animaux et leurs symboles', 'humantech-les-animaux-et-leurs-symboles'),
    ('La chasse traditionnelle et ses règles', 'humantech-la-chasse-traditionnelle-et-ses-regles'),
    ('Les noms des lieux et leur histoire', 'humantech-les-noms-des-lieux-et-leur-histoire'),
    ('Le fleuve, la mer et les gens de l’eau', 'humantech-le-fleuve-la-mer-et-les-gens-de-l-eau'),
    ('Le désert et la vie nomade', 'humantech-le-desert-et-la-vie-nomade'),
    ('Les changements du climat vus par les anciens', 'humantech-les-changements-du-climat-vus-par-les-anciens'),
    ('Artisanat et métiers d’art', 'humantech-artisanat-et-metiers-d-art'),
    ('Forge et métallurgie', 'humantech-forge-et-metallurgie'),
    ('La fonte du bronze et du laiton (Bénin, Ashanti…)', 'humantech-la-fonte-du-bronze-et-du-laiton-benin-ashanti'),
    ('La bijouterie et l’orfèvrerie (or, argent touareg…)', 'humantech-la-bijouterie-et-l-orfevrerie-or-argent-touareg'),
    ('Le tissage (kente, faso dan fani, pagne tissé…)', 'humantech-le-tissage-kente-faso-dan-fani-pagne-tisse'),
    ('Le filage du coton', 'humantech-le-filage-du-coton'),
    ('La teinture à l’indigo et les tissus teints', 'humantech-la-teinture-a-l-indigo-et-les-tissus-teints'),
    ('Le bogolan', 'humantech-le-bogolan'),
    ('La broderie', 'humantech-la-broderie'),
    ('La couture et la mode africaine', 'humantech-la-couture-et-la-mode-africaine'),
    ('La poterie et la céramique', 'humantech-la-poterie-et-la-ceramique'),
    ('La vannerie et le tressage', 'humantech-la-vannerie-et-le-tressage'),
    ('La sculpture sur bois', 'humantech-la-sculpture-sur-bois'),
    ('La fabrication des masques', 'humantech-la-fabrication-des-masques'),
    ('La tannerie et la maroquinerie', 'humantech-la-tannerie-et-la-maroquinerie'),
    ('La cordonnerie', 'humantech-la-cordonnerie'),
    ('La fabrication d’instruments de musique (kora, djembé, balafon…)', 'humantech-la-fabrication-d-instruments-de-musique-kora-djembe-balafon'),
    ('La menuiserie et l’ébénisterie', 'humantech-la-menuiserie-et-l-ebenisterie'),
    ('La construction en terre et en banco', 'humantech-la-construction-en-terre-et-en-banco'),
    ('La toiture en paille et le chaume', 'humantech-la-toiture-en-paille-et-le-chaume'),
    ('La maçonnerie traditionnelle', 'humantech-la-maconnerie-traditionnelle'),
    ('La fabrication des pirogues', 'humantech-la-fabrication-des-pirogues'),
    ('La fabrication du savon traditionnel', 'humantech-la-fabrication-du-savon-traditionnel'),
    ('Le beurre de karité', 'humantech-le-beurre-de-karite'),
    ('L’extraction de l’huile de palme', 'humantech-l-extraction-de-l-huile-de-palme'),
    ('La fabrication du sel', 'humantech-la-fabrication-du-sel'),
    ('La perle et les parures', 'humantech-la-perle-et-les-parures'),
    ('La calebasse gravée', 'humantech-la-calebasse-gravee'),
    ('La coiffure et les tresses', 'humantech-la-coiffure-et-les-tresses'),
    ('La boulangerie, la boucherie et les métiers de bouche', 'humantech-la-boulangerie-la-boucherie-et-les-metiers-de-bouche'),
    ('La pêche et le fumage du poisson', 'humantech-la-peche-et-le-fumage-du-poisson'),
    ('L’agriculture et les semences locales', 'humantech-l-agriculture-et-les-semences-locales'),
    ('L’élevage et la transhumance', 'humantech-l-elevage-et-la-transhumance'),
    ('L’apiculture', 'humantech-l-apiculture'),
    ('Le recyclage et la récupération créative', 'humantech-le-recyclage-et-la-recuperation-creative'),
    ('Transmettre un métier à un apprenti', 'humantech-transmettre-un-metier-a-un-apprenti'),
    ('Créer son atelier', 'humantech-creer-son-atelier'),
    ('Vendre son artisanat', 'humantech-vendre-son-artisanat'),
    ('Migrations', 'humantech-migrations'),
    ('Immigration africaine', 'humantech-immigration-africaine'),
    ('La traite transatlantique et l’esclavage', 'humantech-la-traite-transatlantique-et-l-esclavage'),
    ('La traite transsaharienne et orientale', 'humantech-la-traite-transsaharienne-et-orientale'),
    ('Le marronnage et les communautés marronnes', 'humantech-le-marronnage-et-les-communautes-marronnes'),
    ('Les cultures afro-brésiliennes (candomblé, capoeira…)', 'humantech-les-cultures-afro-bresiliennes-candomble-capoeira'),
    ('Haïti et la révolution haïtienne', 'humantech-haiti-et-la-revolution-haitienne'),
    ('Les cultures afro-caribéennes', 'humantech-les-cultures-afro-caribeennes'),
    ('Les Afro-Américains et le mouvement des droits civiques', 'humantech-les-afro-americains-et-le-mouvement-des-droits-civiques'),
    ('Mémoire des diasporas et des afrodescendants', 'humantech-memoire-des-diasporas-et-des-afrodescendants'),
    ('Retrouver ses origines africaines', 'humantech-retrouver-ses-origines-africaines'),
    ('Les étudiants africains à l’étranger', 'humantech-les-etudiants-africains-a-l-etranger'),
    ('La vie d’immigré en Europe ou en Amérique', 'humantech-la-vie-d-immigre-en-europe-ou-en-amerique'),
    ('Revenir et s’installer au pays', 'humantech-revenir-et-s-installer-au-pays'),
    ('Vivre entre deux cultures', 'humantech-vivre-entre-deux-cultures'),
    ('Le rôle des diasporas dans le développement', 'humantech-le-role-des-diasporas-dans-le-developpement')
ON CONFLICT DO NOTHING;

-- ── 3. Les demandes des abonnés ────────────────────────────────────────────
CREATE TABLE IF NOT EXISTS iam.humantech_demande (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    auteur_id   UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    categorie   VARCHAR(20) NOT NULL CHECK (categorie IN
                ('histoire', 'traditions', 'religions', 'sagesse', 'societe', 'sciences', 'metiers', 'diasporas', 'autre')),
    sujet       VARCHAR(200) NOT NULL CHECK (btrim(sujet) <> ''),
    question    TEXT NOT NULL CHECK (char_length(btrim(question)) BETWEEN 5 AND 500),
    duree       VARCHAR(10) NOT NULL CHECK (duree IN ('30 min', '1 h', '1 h 30', '2 h')),
    format      VARCHAR(20) NOT NULL CHECK (format IN ('En visio', 'En personne', 'Les deux')),
    langues     TEXT[] NOT NULL DEFAULT '{}',
    pays        VARCHAR(120),
    -- publiee → suspendue (plus de 10 signalements) → publiee ou retiree (modération)
    etat        VARCHAR(12) NOT NULL DEFAULT 'publiee' CHECK (etat IN ('publiee', 'suspendue', 'retiree')),
    decide_par  UUID REFERENCES iam.utilisateur(id),
    decide_le   TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at  TIMESTAMPTZ
);
CREATE INDEX IF NOT EXISTS idx_humantech_demande_publiee
    ON iam.humantech_demande (created_at DESC) WHERE etat = 'publiee' AND deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_humantech_demande_auteur ON iam.humantech_demande (auteur_id);

-- Une réponse par bibliothèque vivante et par demande. Elle part aussi dans la
-- messagerie (`conversation_id`) : on peut se répondre.
CREATE TABLE IF NOT EXISTS iam.humantech_reponse (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    demande_id      UUID NOT NULL REFERENCES iam.humantech_demande(id) ON DELETE CASCADE,
    auteur_id       UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    message         TEXT NOT NULL CHECK (char_length(btrim(message)) BETWEEN 2 AND 1000),
    conversation_id UUID REFERENCES social.conversation(id) ON DELETE SET NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (demande_id, auteur_id)
);
CREATE INDEX IF NOT EXISTS idx_humantech_reponse_auteur ON iam.humantech_reponse (auteur_id, created_at);

CREATE TABLE IF NOT EXISTS iam.humantech_signalement (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    demande_id  UUID NOT NULL REFERENCES iam.humantech_demande(id) ON DELETE CASCADE,
    auteur_id   UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    motif       VARCHAR(40) NOT NULL CHECK (motif IN
                ('Propos blessants ou haineux', 'Publicité ou arnaque', 'Données personnelles', 'Hors sujet', 'Autre')),
    -- Posé quand la modération tranche (garder ou retirer la demande).
    traite_le   TIMESTAMPTZ,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (demande_id, auteur_id)
);
CREATE INDEX IF NOT EXISTS idx_humantech_signalement_ouvert
    ON iam.humantech_signalement (demande_id) WHERE traite_le IS NULL;

-- ── 4. Les rencontres ──────────────────────────────────────────────────────
-- Toujours gratuites : aucun paiement. Jour et heure sont ceux du demandeur,
-- dans son fuseau ; `debut_at` est l'instant calculé par le serveur.
CREATE TABLE IF NOT EXISTS iam.humantech_rencontre (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    bibliotheque_id UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    demandeur_id    UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    sujet           VARCHAR(200) NOT NULL,
    duree           VARCHAR(10) NOT NULL CHECK (duree IN ('30 min', '1 h', '1 h 30', '2 h')),
    format          VARCHAR(20) NOT NULL CHECK (format IN ('En personne', 'En visio', 'Récit enregistré', 'Veillée en direct')),
    jour            DATE NOT NULL,
    heure           TIME NOT NULL,
    fuseau          VARCHAR(64) NOT NULL,
    debut_at        TIMESTAMPTZ NOT NULL,
    mot             TEXT CHECK (mot IS NULL OR char_length(mot) <= 500),
    accord          BOOLEAN NOT NULL DEFAULT FALSE,
    statut          VARCHAR(12) NOT NULL DEFAULT 'demandee' CHECK (statut IN ('demandee', 'acceptee', 'refusee', 'annulee')),
    conversation_id UUID REFERENCES social.conversation(id) ON DELETE SET NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT ck_humantech_rencontre_pas_soi CHECK (bibliotheque_id <> demandeur_id),
    -- En personne : lieu public ou accompagnant accepté. Récit : rien dans
    -- Librafrica sans l'accord écrit de la bibliothèque vivante.
    CONSTRAINT ck_humantech_rencontre_accord CHECK (format NOT IN ('En personne', 'Récit enregistré') OR accord)
);
-- La réponse de la bibliothèque vivante (ou l'annulation du demandeur), posée
-- depuis « Mon espace Humantech » : un mot facultatif et sa date.
ALTER TABLE iam.humantech_rencontre ADD COLUMN IF NOT EXISTS reponse TEXT;
ALTER TABLE iam.humantech_rencontre ADD COLUMN IF NOT EXISTS repondue_le TIMESTAMPTZ;
ALTER TABLE iam.humantech_rencontre DROP CONSTRAINT IF EXISTS ck_humantech_rencontre_reponse;
ALTER TABLE iam.humantech_rencontre ADD CONSTRAINT ck_humantech_rencontre_reponse
    CHECK (reponse IS NULL OR char_length(reponse) <= 500);

CREATE INDEX IF NOT EXISTS idx_humantech_rencontre_demandeur ON iam.humantech_rencontre (demandeur_id, created_at);
CREATE INDEX IF NOT EXISTS idx_humantech_rencontre_bibliotheque ON iam.humantech_rencontre (bibliotheque_id);

-- ── 5. Les récits enregistrés ──────────────────────────────────────────────
-- Fichier rangé sous COFFRE_DIR/humantech/ (que Nginx ne sert pas), sous un
-- nom opaque ; servi par l'API, à la modération avant la décision, à tous
-- une fois validé. Refusé : le fichier est effacé, la ligne reste avec son motif.
CREATE TABLE IF NOT EXISTS iam.humantech_recit (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    auteur_id     UUID NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    titre         VARCHAR(150) NOT NULL CHECK (btrim(titre) <> ''),
    sujet         VARCHAR(200),
    langue        VARCHAR(60),
    type          VARCHAR(5) NOT NULL CHECK (type IN ('audio', 'video')),
    duree_s       INTEGER NOT NULL CHECK (duree_s > 0),
    fichier       VARCHAR(60),
    mime          VARCHAR(40) NOT NULL,
    poids_octets  BIGINT NOT NULL,
    accord_at     TIMESTAMPTZ NOT NULL,
    statut        VARCHAR(12) NOT NULL DEFAULT 'en_attente' CHECK (statut IN ('en_attente', 'valide', 'refuse')),
    motif_refus   TEXT,
    decide_par    UUID REFERENCES iam.utilisateur(id),
    decide_le     TIMESTAMPTZ,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    deleted_at    TIMESTAMPTZ,
    CONSTRAINT ck_humantech_recit_refus CHECK (statut <> 'refuse' OR btrim(COALESCE(motif_refus, '')) <> ''),
    -- Refusé ou retiré par son auteur : le fichier est effacé.
    CONSTRAINT ck_humantech_recit_fichier CHECK (statut = 'refuse' OR deleted_at IS NOT NULL OR fichier IS NOT NULL)
);
-- Rejouable sur une base où la table existait sans le retrait par l'auteur.
ALTER TABLE iam.humantech_recit DROP CONSTRAINT IF EXISTS ck_humantech_recit_fichier;
ALTER TABLE iam.humantech_recit ADD CONSTRAINT ck_humantech_recit_fichier
    CHECK (statut = 'refuse' OR deleted_at IS NOT NULL OR fichier IS NOT NULL);
CREATE INDEX IF NOT EXISTS idx_humantech_recit_auteur ON iam.humantech_recit (auteur_id, created_at);
CREATE INDEX IF NOT EXISTS idx_humantech_recit_attente
    ON iam.humantech_recit (created_at) WHERE statut = 'en_attente' AND deleted_at IS NULL;

-- ── 6. Le rôle de modérateur Humantech ─────────────────────────────────────
-- Valide ou refuse les fiches, les vérifie, tranche les récits et les
-- signalements : les permissions `bibliotheque_humaine.*` de 04h. Seul un
-- administrateur attribue un rôle (`exiger_role_delegable`) ; un modérateur
-- n'a pas `utilisateur.modifier`, il ne nomme personne ni ne change le sien.
INSERT INTO iam.role (nom, slug, description, est_systeme) VALUES
    ('Modérateur Humantech', 'moderateur_humantech',
     'Valide et vérifie les fiches des bibliothèques vivantes, tranche les récits enregistrés et les signalements des demandes', FALSE)
ON CONFLICT DO NOTHING;

INSERT INTO iam.role_permission (role_id, permission_id)
SELECT r.id, p.id
  FROM iam.role r, iam.permission p
 WHERE r.slug = 'moderateur_humantech'
   AND p.slug IN ('bibliotheque_humaine.voir', 'bibliotheque_humaine.modifier')
ON CONFLICT DO NOTHING;

COMMIT;
