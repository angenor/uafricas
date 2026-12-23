// Réglages d’Afrodiapertise : listes, liens et textes fixes.

const LIENS = {
  accueil: '/',
  opafrica: '/actions',
  afripulse: '/afripulse',
  rootstree: '/arbre-genealogique',
  africalive: '/evenements',
  africamood: '/medias',
};

// Des domaines de pointe. Les 14 premiers s’affichent d’abord.
// Les codes reprennent ceux de Diapertise et de Sabbafrica quand ils existent (infrastructure : immobilier ; technologie-innovation : informatique).
const DOMAINES = [
  { id: 'ia', nom: 'Intelligence artificielle' },
  { id: 'sante', nom: 'Médecine de pointe' },
  { id: 'pharmacie', nom: 'Vaccins et médicaments' },
  { id: 'recherche', nom: 'Biotech et génomique' },
  { id: 'energie', nom: 'Énergies nouvelles' },
  { id: 'espace', nom: 'Spatial et drones' },
  { id: 'informatique', nom: 'Logiciel et cybersécurité' },
  { id: 'electronique', nom: 'Semi-conducteurs' },
  { id: 'mines', nom: 'Minerais stratégiques' },
  { id: 'agriculture', nom: 'Agriculture de précision' },
  { id: 'industrie', nom: 'Robotique et industrie' },
  { id: 'finance', nom: 'Finance et investissement' },
  { id: 'droit', nom: 'Droit international' },
  { id: 'climat', nom: 'Climat et carbone' },
  { id: 'telecoms', nom: 'Télécoms et 5G' },
  { id: 'eau', nom: 'Eau et dessalement' },
  { id: 'immobilier', nom: 'Grands ouvrages' },
  { id: 'mecanique', nom: 'Aéronautique' },
  { id: 'transport', nom: 'Ports et trains' },
  { id: 'villes', nom: 'Villes intelligentes' },
  { id: 'education', nom: 'Universités' },
  { id: 'commerce', nom: 'Commerce mondial' },
  { id: 'agroalimentaire', nom: 'Agro-industrie' },
  { id: 'localites', nom: 'Gestion publique' },
  { id: 'dechets', nom: 'Économie circulaire' },
  { id: 'peche', nom: 'Économie bleue' },
  { id: 'elevage', nom: 'Santé animale' },
  { id: 'culture', nom: 'Industries créatives' },
  { id: 'formation', nom: 'Métiers techniques' },
  { id: 'entreprises', nom: 'Start-up et innovation' },
  { id: 'mobilite', nom: 'Mobilité électrique' },
  { id: 'habitat', nom: 'Matériaux durables' },
  { id: 'tourisme', nom: 'Tourisme et patrimoine' },
  { id: 'textile', nom: 'Textile et coton' },
  { id: 'secours', nom: 'Secours et risques' },
  { id: 'paix', nom: 'Diplomatie et paix' },
];

// Le point de départ d’Afrodiapertise : le temps que l'on peut donner.
const TEMPS = [
  { id: 'heure', nom: 'Une heure', texte: 'Conseiller en ligne' },
  { id: 'jours', nom: 'Quelques jours', texte: 'Former, relire, concevoir' },
  { id: 'mois', nom: 'Un congé', texte: 'De 2 semaines à 1 an' },
  { id: 'long', nom: 'Pour longtemps', texte: 'S’installer et construire' },
];

// Les deux fenêtres d’Afrodiapertise : des offres d’emploi, et des échanges pendant un congé.
const FORMULES = [
  { id: 'travail', nom: 'Travail', devise: 'Des offres d’emploi partout en Afrique', temps: ['jours', 'long'], image: 'nav-travail' },
  { id: 'conges', nom: 'Congés sabbatiques', devise: 'Partir de 2 semaines à 1 an', temps: ['mois'], image: 'temps-mois' },
];

const LIENS_AFRIQUE = [
  { id: 'diaspora', nom: 'Diaspora', profil: 'Membre de la diaspora', texte: 'Né en Afrique, je vis ailleurs', couleur: '#1C8C1C' },
  { id: 'afrodescendant', nom: 'Afrodescendant', profil: 'Afrodescendant', texte: 'Mes racines sont africaines', couleur: '#2B2D6E' },
  { id: 'continent', nom: 'Vit en Afrique', profil: 'Résident sur le continent', texte: 'Je vis en Afrique', couleur: '#A74916' },
  { id: 'ami', nom: 'Ami de l’Afrique', profil: 'Ami de l’Afrique', texte: 'L’Afrique me tient à cœur', couleur: '#8A6A3E' },
];

// « temps » : les besoins qui répondent à l'envie. « ailleurs » : un autre service d'AfricanS qui complète le chemin.
const TOUT_TEMPS = ['heure', 'jours', 'mois', 'long'];
const ENVIES = [
  { id: 'distance', nom: 'Travailler à distance', temps: ['jours', 'long'], lieux: ['distance', 'mixte'] },
  { id: 'sabbatique', nom: 'Partir pendant un congé', temps: ['mois'] },
  { id: 'retour', nom: 'Travailler sur place', temps: ['jours', 'long'], lieux: ['place', 'mixte'] },
  { id: 'investir', nom: 'Investir', temps: TOUT_TEMPS, ailleurs: { nom: 'Afripulse', texte: 'Les occasions d’investir, pays par pays', lien: LIENS.afripulse } },
  { id: 'racines', nom: 'Retrouver mes racines', temps: TOUT_TEMPS, ailleurs: { nom: 'Rootstree', texte: 'Votre arbre généalogique', lien: LIENS.rootstree } },
];

const CADRES = [
  { id: 'volontariat', nom: 'Volontariat' },
  { id: 'mission', nom: 'Mission de conseil' },
  { id: 'travail', nom: 'Travail' },
];
// Les contrats des offres d’emploi. « temps » et « cadre » rapprochent l’offre des fiches d’experts.
const CONTRATS = [
  { id: 'cdi', nom: 'CDI', temps: 'long', cadre: 'travail' },
  { id: 'cdd', nom: 'CDD', temps: 'long', cadre: 'travail' },
  { id: 'partiel', nom: 'Temps partiel', temps: 'jours', cadre: 'travail' },
  { id: 'consultance', nom: 'Consultance', temps: 'jours', cadre: 'mission' },
];
const NIVEAUX = [
  { id: 'debutant', nom: 'Débutant accepté' },
  { id: 'deux', nom: '2 ans et plus' },
  { id: 'cinq', nom: '5 ans et plus' },
  { id: 'dix', nom: '10 ans et plus' },
];
const LIEUX = [
  { id: 'distance', nom: 'À distance' },
  { id: 'place', nom: 'Sur place' },
  { id: 'mixte', nom: 'Hybride' },
];
// Codes de la plateforme actuelle.
const SITUATIONS = [
  { id: 'en_emploi', nom: 'En emploi' },
  { id: 'recherche_nouvelles_opportunites', nom: 'En emploi, ouvert à d’autres projets' },
  { id: 'recherche_emploi', nom: 'En recherche d’emploi' },
  { id: 'retraite', nom: 'À la retraite' },
  { id: 'consultance', nom: 'Consultant' },
  { id: 'volontariat_expertise', nom: 'Volontaire' },
];

// Sabbafrica : les échanges pendant un congé. Les codes sont ceux de la plateforme actuelle.
const DUREES = [
  { id: '2_semaines', nom: '2 semaines', jours: 14 },
  { id: '3_semaines', nom: '3 semaines', jours: 21 },
  { id: '1_mois', nom: '1 mois', jours: 30 },
  { id: '6_semaines', nom: '6 semaines', jours: 42 },
  { id: '2_mois', nom: '2 mois', jours: 61 },
  { id: '3_mois', nom: '3 mois', jours: 91 },
  { id: '6_mois', nom: '6 mois', jours: 182 },
  { id: '1_an', nom: '1 an', jours: 365 },
];
const OUVERTURES = [
  { id: 'tous', nom: 'Tout le monde' },
  { id: 'interafricain', nom: 'Ceux qui vivent en Afrique' },
  { id: 'hors_afrique', nom: 'Ceux qui vivent hors d’Afrique' },
];
const CHARGES = [
  { id: 'billet_avion', nom: 'Billet d’avion' },
  { id: 'hebergement', nom: 'Hébergement' },
  { id: 'frais_subsistance', nom: 'Frais de subsistance' },
];
const TYPES_STRUCTURE = [
  { id: 'association', nom: 'Association' },
  { id: 'entreprise', nom: 'Entreprise' },
  { id: 'service_public', nom: 'Service public' },
];

// Les étapes d'une contribution, de la proposition à l'attestation.
const ETAPES = ['Envoyée', 'Acceptée', 'En cours', 'Terminée'];

// « au Sénégal », « du Sénégal » : forme par défaut. Les autres pays sont ici.
const ARTICLES = [
  { au: 'en ', du: 'de l’', pays: ['Afrique du Sud', 'Algérie', 'Angola', 'Égypte', 'Érythrée', 'Eswatini', 'Éthiopie', 'Ouganda'] },
  { au: 'en ', du: 'de la ', pays: ['Centrafrique', 'Côte d’Ivoire', 'Gambie', 'Guinée', 'Guinée équatoriale', 'Guinée-Bissau', 'Libye', 'Mauritanie', 'Namibie', 'RD Congo', 'Sierra Leone', 'Somalie', 'Tanzanie', 'Tunisie', 'Zambie'] },
  { au: 'aux ', du: 'des ', pays: ['Comores', 'Seychelles'] },
  { au: 'à ', du: 'de ', pays: ['Djibouti', 'Madagascar', 'Maurice', 'Sao Tomé-et-Principe'] },
];
const article = (nom) => ARTICLES.find((a) => a.pays.includes(nom)) || { au: 'au ', du: 'du ' };
const auPays = (nom) => article(nom).au + nom;
const duPays = (nom) => article(nom).du + nom;

// « De Montréal », « D’Abidjan », « Du Caire ».
const deVille = (v) => v.startsWith('Le ') ? 'Du ' + v.slice(3) : (/^[AEIOUÉÎÔ]/.test(v) ? 'D’' : 'De ') + v;

const RAISONS_SIGNALEMENT = ['On me demande de l’argent', 'L’annonce semble fausse', 'Propos blessants', 'Autre raison'];

const LANGUES = ['Français', 'Anglais', 'Portugais', 'Arabe', 'Espagnol', 'Swahili', 'Wolof', 'Haoussa', 'Lingala', 'Créole', 'Dioula', 'Yoruba'];
const LANGUES_SITE = ['Français', 'English', 'Español', 'Português', 'العربية', 'Hausa', 'አማርኛ', 'isiZulu', 'Èdè Yorùbá', 'Malagasy', 'Asụsụ Igbo', 'Wolof', 'Lingála', 'Fulfulde'];

// Les objectifs, avec les codes de la page /devenir-expert. « cadre » rapproche la fiche des annonces.
const OBJECTIFS = [
  { id: 'volontariat', nom: 'Volontariat', cadre: 'volontariat' },
  { id: 'benevolat', nom: 'Bénévolat', cadre: 'volontariat' },
  { id: 'travail_vacances', nom: 'Congé sabbatique', cadre: 'volontariat' },
  { id: 'consultance', nom: 'Consultance', cadre: 'mission' },
  { id: 'offre_services_court_terme', nom: 'Missions courtes', cadre: 'mission' },
  { id: 'recherche_emploi', nom: 'Trouver un emploi', cadre: 'travail' },
  { id: 'reseautage', nom: 'Réseautage', cadre: '' },
];

// Les pays de résidence hors d’Afrique, avec quelques territoires où vivent de grandes communautés.
const PAYS_HORS_AFRIQUE = ['Afghanistan', 'Albanie', 'Allemagne', 'Andorre', 'Antigua-et-Barbuda', 'Arabie saoudite', 'Argentine', 'Arménie', 'Australie', 'Autriche', 'Azerbaïdjan', 'Bahamas', 'Bahreïn', 'Bangladesh', 'Barbade', 'Belgique', 'Belize', 'Bhoutan', 'Biélorussie', 'Birmanie', 'Bolivie', 'Bosnie-Herzégovine', 'Brésil', 'Brunei', 'Bulgarie', 'Cambodge', 'Canada', 'Chili', 'Chine', 'Chypre', 'Colombie', 'Corée du Nord', 'Corée du Sud', 'Costa Rica', 'Croatie', 'Cuba', 'Curaçao', 'Danemark', 'Dominique', 'Émirats arabes unis', 'Équateur', 'Espagne', 'Estonie', 'États-Unis', 'Fidji', 'Finlande', 'France', 'Géorgie', 'Grèce', 'Grenade', 'Guadeloupe', 'Guatemala', 'Guyana', 'Guyane', 'Haïti', 'Honduras', 'Hongrie', 'Îles Marshall', 'Îles Salomon', 'Inde', 'Indonésie', 'Irak', 'Iran', 'Irlande', 'Islande', 'Israël', 'Italie', 'Jamaïque', 'Japon', 'Jordanie', 'Kazakhstan', 'Kirghizistan', 'Kiribati', 'Kosovo', 'Koweït', 'La Réunion', 'Laos', 'Lettonie', 'Liban', 'Liechtenstein', 'Lituanie', 'Luxembourg', 'Macédoine du Nord', 'Malaisie', 'Maldives', 'Malte', 'Martinique', 'Mexique', 'Micronésie', 'Moldavie', 'Monaco', 'Mongolie', 'Monténégro', 'Nauru', 'Népal', 'Nicaragua', 'Norvège', 'Nouvelle-Zélande', 'Oman', 'Ouzbékistan', 'Pakistan', 'Palaos', 'Palestine', 'Panama', 'Papouasie-Nouvelle-Guinée', 'Paraguay', 'Pays-Bas', 'Pérou', 'Philippines', 'Pologne', 'Porto Rico', 'Portugal', 'Qatar', 'République dominicaine', 'Roumanie', 'Royaume-Uni', 'Russie', 'Saint-Christophe-et-Niévès', 'Saint-Marin', 'Saint-Vincent-et-les-Grenadines', 'Sainte-Lucie', 'Salvador', 'Samoa', 'Serbie', 'Singapour', 'Slovaquie', 'Slovénie', 'Sri Lanka', 'Suède', 'Suisse', 'Suriname', 'Syrie', 'Tadjikistan', 'Taïwan', 'Tchéquie', 'Thaïlande', 'Timor oriental', 'Tonga', 'Trinité-et-Tobago', 'Turkménistan', 'Turquie', 'Tuvalu', 'Ukraine', 'Uruguay', 'Vanuatu', 'Vatican', 'Venezuela', 'Viêt Nam', 'Yémen'];

export { LIENS, DOMAINES, TEMPS, FORMULES, LIENS_AFRIQUE, TOUT_TEMPS, ENVIES, CADRES, CONTRATS, NIVEAUX, LIEUX, SITUATIONS, DUREES, OUVERTURES, CHARGES, TYPES_STRUCTURE, ETAPES, ARTICLES, article, auPays, duPays, deVille, RAISONS_SIGNALEMENT, LANGUES, LANGUES_SITE, OBJECTIFS, PAYS_HORS_AFRIQUE };
