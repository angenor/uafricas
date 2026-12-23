// Réglages de la page : liens, catégories, durées, formats, pays.

const SITE = '';

// Adresses du menu de la plateforme, confirmées par le porteur du projet.
const LIENS = {
  africalive: SITE + '/evenements',
  codimoi: SITE + '/codi-moi',
  africaCulture: SITE + '/centres',
  librafrica: SITE + '/bibliotheque/numerique',
  africamood: SITE + '/medias',
  mindshiftlab: SITE + '/mindshiftlab',
  connexion: SITE + '/login',
};

const CATEGORIES = [
  { id: 'histoire', court: 'Histoire', nom: 'Histoire et mémoire', couleur: '#A74916', exemples: 'Empires, colonisation, indépendances, grandes figures', presentation: 'Des empires aux indépendances, la mémoire des peuples, des villages et des grandes figures, racontée par ceux qui la portent.', icone: 'M4 19V5a2 2 0 0 1 2-2h12v16H6a2 2 0 0 0-2 2zM8 7h6M8 11h6' },
  { id: 'traditions', court: 'Traditions', nom: 'Traditions et rites', couleur: '#7A3E5C', exemples: 'Initiations, totems, masques, mariage, funérailles', presentation: 'Initiations, masques, naissances, funérailles : le sens des gestes qui accompagnent une vie.', icone: 'M12 3c3 4 3 7 0 10-3-3-3-6 0-10zM5 21h14M8 21v-4a4 4 0 0 1 8 0v4' },
  { id: 'religions', court: 'Religions', nom: 'Religions et spiritualités', couleur: '#5B4A8A', exemples: 'Ancêtres, vaudou, Ifa, confréries, Églises africaines', presentation: 'Ancêtres, vaudou, Ifa, confréries, Églises africaines : comprendre les croyances avec ceux qui les vivent.', icone: 'M12 3v4M12 17v4M3 12h4M17 12h4M6 6l2.5 2.5M15.5 15.5L18 18M6 18l2.5-2.5M15.5 8.5L18 6M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z' },
  { id: 'sagesse', court: 'Sagesse', nom: 'Sagesse et transmission', couleur: '#9A6208', exemples: 'Contes, proverbes, épopées, langues', presentation: 'Contes, proverbes, épopées, langues et musiques : tout ce qui passe de bouche à oreille.', icone: 'M4 5h16v11H9l-5 4V5zM8 9h8M8 12h5' },
  { id: 'societe', court: 'Société', nom: 'Société et vie quotidienne', couleur: '#2F4A7A', exemples: 'Famille, palabre, cuisine, valeurs', presentation: 'Famille, palabre, cuisine, soins, échanges : les façons de vivre ensemble, d’hier à aujourd’hui.', icone: 'M3 21h18M5 21V10l7-5 7 5v11M10 21v-6h4v6' },
  { id: 'sciences', court: 'Sciences', nom: 'Sciences africaines', couleur: '#3D6B35', exemples: 'Mathématiques, astronomie, médecine, architecture', presentation: 'Mathématiques, astronomie, médecine, architecture : les savoirs savants du continent et leur dialogue avec aujourd’hui.', icone: 'M9 3h6M10 3v6L5 19a1 1 0 0 0 .9 1.5h12.2A1 1 0 0 0 19 19l-5-10V3M7.5 14h9' },
  { id: 'metiers', court: 'Métiers', nom: 'Métiers et artisanat', couleur: '#6B4A33', exemples: 'Forge, tissage, poterie, indigo, pirogues', presentation: 'Forge, tissage, poterie, indigo, pirogues : les gestes des maîtres artisans et leurs secrets de métier.', icone: 'M14 4l6 6-3 3-6-6zM11 7L4 14l6 6 7-7M7 17l-3 3' },
  { id: 'diasporas', court: 'Diasporas', nom: 'Diasporas et migrations', couleur: '#2A6B6B', exemples: 'Traite, afrodescendants, retour au pays', presentation: 'Traite, résistances, cultures afrodescendantes, départs et retours : les liens qui traversent les océans.', icone: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18' },
  // Reçoit tout sujet absent de la liste des 252 : propositions des membres et demandes hors catégorie.
  { id: 'autre', court: 'Autre', nom: 'Autre', couleur: '#8C3348', exemples: 'Le vôtre a sa place ici', presentation: 'Les savoirs que vous proposez.', icone: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 8v8M8 12h8' },
];

const OUTILS = [
  { nom: 'Africalive', texte: 'Débats et veillées en direct', lien: LIENS.africalive, icone: 'M3 7h13v10H3zM16 10l5-3v10l-5-3' },
  { nom: 'Codimoi', texte: 'Partager une bonne pratique', lien: LIENS.codimoi, icone: 'M4 5h16v11H9l-5 4V5z' },
  { nom: 'Africa-Culture', texte: 'Arts et cultures africaines', lien: LIENS.africaCulture, icone: 'M12 3l2.6 5.3 5.9.9-4.3 4.1 1 5.8L12 16.4 6.8 19.1l1-5.8L3.5 9.2l5.9-.9z' },
  { nom: 'Librafrica', texte: 'Bibliothèque numérique', lien: LIENS.librafrica, icone: 'M4 19V5a2 2 0 0 1 2-2h12v16H6a2 2 0 0 0-2 2zM8 7h6' },
  { nom: 'Africamood', texte: 'Radios et télés africaines', lien: LIENS.africamood, icone: 'M3 9h18v11H3zM8 4l4 5 4-5M7 14h6' },
];

// Les quatre façons de rencontrer. « format » sert de filtre quand on clique.
const RENCONTRES = [
  { id: 'recit', format: 'Récit enregistré', titre: 'Récit enregistré', texte: 'Une voix gardée pour toujours dans Librafrica.', icone: 'M12 3a3 3 0 0 0-3 3v5a3 3 0 0 0 6 0V6a3 3 0 0 0-3-3zM5 11a7 7 0 0 0 14 0M12 18v3M8 21h8' },
  { id: 'visio', format: 'En visio', titre: 'En visio', texte: 'Où que vous soyez.', icone: 'M3 7h13v10H3zM16 10l5-3v10l-5-3' },
  { id: 'veillee', format: 'Veillée en direct', titre: 'Veillée en direct', texte: 'Ouverte à tous, sur Africalive.', icone: 'M12 3c4 4 5 6 5 9a5 5 0 0 1-10 0c0-2 1-3 2-4 0 2 1 3 2 3 1-2 1-5 1-8zM5 21h14' },
  { id: 'personne', format: 'En personne', titre: 'En personne', texte: 'Compte vérifié, lieu public.', icone: 'M8 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM16 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM2 20a6 6 0 0 1 12 0M14 15a6 6 0 0 1 8 5' },
];

// Durée la plus longue d'un enregistrement fait sur la page, en secondes, et taille la plus grande d'un fichier choisi.
const DUREE_MAX = { audio: 2 * 3600, video: 30 * 60 };
const TAILLE_MAX_MO = 500;

// Langues de la plateforme, pour l'en-tête de la démonstration.
const LANGUES_SITE = ['Français', 'English', 'Español', 'Português', 'العربية', 'Hausa', 'አማርኛ', 'isiZulu', 'Èdè Yorùbá', 'Malagasy', 'Asụsụ Igbo', 'Wolof', 'Lingála', 'Fulfulde'];

const DUREES = ['30 min', '1 h', '1 h 30', '2 h'];
const FORMATS = ['En personne', 'En visio', 'Récit enregistré', 'Veillée en direct'];

// Petits États insulaires, dessinés en grand sur la carte. cx, cy : vrai centre de l'île ; x, y : centre sur le dessin ;
// echelle : agrandissement ; rayon : zone où l'on peut cliquer ; tx, ty, ancre : place du nom.
const ILES = {
  cv: { cx: 407.5, cy: 417.7, x: 401, y: 420, echelle: 4.6, rayon: 22, tx: 401, ty: 449, ancre: 'middle' },
  st: { cx: 494.4, cy: 460.5, x: 485, y: 471, echelle: 5, rayon: 14, tx: 468, ty: 473, ancre: 'end' },
  sc: { cx: 630.55, cy: 475.95, x: 640, y: 458, echelle: 28, rayon: 13, tx: 640, ty: 478, ancre: 'middle' },
  km: { cx: 598, cy: 496.3, x: 605, y: 485, echelle: 6, rayon: 14, tx: 621, ty: 491, ancre: 'start' },
  mu: { cx: 636.4, cy: 520.6, x: 638, y: 523, echelle: 13, rayon: 14, tx: 638, ty: 544, ancre: 'middle' },
};

// Pays hors Afrique mis en avant à côté de la carte. Les autres s'ajoutent seuls dès qu'une fiche en vient.
const PAYS_DIASPORA = ['Brésil', 'États-Unis', 'Haïti', 'France', 'Cuba', 'Colombie', 'Jamaïque', 'Canada'];

// Pays et territoires hors d'Afrique, pour la carte, les filtres et la fiche d'inscription.
// « Mayotte (France) » se range sous France et compte avec la France. Mayotte figure aussi sous les Comores :
// chaque personne choisit.
const TERRITOIRES_AFRIQUE = ['Mayotte (Comores)'];
const ZONES_HORS_AFRIQUE = [
  { nom: 'Caraïbes', pays: 'Anguilla|Antigua-et-Barbuda|Aruba|Bahamas|Barbade|Bermudes|Bonaire|Cuba|Curaçao|Dominique|Grenade|Guadeloupe|Haïti|Îles Caïmans|Îles Turques-et-Caïques|Îles Vierges américaines|Îles Vierges britanniques|Jamaïque|Martinique|Montserrat|Porto Rico|République dominicaine|Saint-Barthélemy|Saint-Christophe-et-Niévès|Saint-Martin|Saint-Vincent-et-les-Grenadines|Sainte-Lucie|Sint Maarten|Trinité-et-Tobago'.split('|') },
  { nom: 'Amérique du Nord', pays: 'Canada|États-Unis|Groenland|Mexique|Saint-Pierre-et-Miquelon'.split('|') },
  { nom: 'Amérique centrale et du Sud', pays: 'Argentine|Belize|Bolivie|Brésil|Chili|Colombie|Costa Rica|Équateur|Guatemala|Guyana|Guyane française|Honduras|Nicaragua|Panama|Paraguay|Pérou|Salvador|Suriname|Uruguay|Venezuela'.split('|') },
  { nom: 'Europe', pays: 'Albanie|Allemagne|Andorre|Autriche|Belgique|Biélorussie|Bosnie-Herzégovine|Bulgarie|Chypre|Croatie|Danemark|Espagne|Estonie|Finlande|France|La Réunion (France)|Mayotte (France)|Grèce|Hongrie|Irlande|Islande|Italie|Kosovo|Lettonie|Liechtenstein|Lituanie|Luxembourg|Macédoine du Nord|Malte|Moldavie|Monaco|Monténégro|Norvège|Pays-Bas|Pologne|Portugal|Roumanie|Royaume-Uni|Russie|Saint-Marin|Serbie|Slovaquie|Slovénie|Suède|Suisse|Tchéquie|Ukraine|Vatican'.split('|') },
  { nom: 'Asie et Moyen-Orient', pays: 'Afghanistan|Arabie saoudite|Arménie|Azerbaïdjan|Bahreïn|Bangladesh|Bhoutan|Birmanie|Brunei|Cambodge|Chine|Corée du Nord|Corée du Sud|Émirats arabes unis|Géorgie|Inde|Indonésie|Irak|Iran|Israël|Japon|Jordanie|Kazakhstan|Kirghizistan|Koweït|Laos|Liban|Malaisie|Maldives|Mongolie|Népal|Oman|Ouzbékistan|Pakistan|Palestine|Philippines|Qatar|Singapour|Sri Lanka|Syrie|Tadjikistan|Taïwan|Thaïlande|Timor oriental|Turkménistan|Turquie|Vietnam|Yémen'.split('|') },
  { nom: 'Océanie', pays: 'Australie|Fidji|Îles Marshall|Îles Salomon|Kiribati|Micronésie|Nauru|Nouvelle-Calédonie|Nouvelle-Zélande|Palaos|Papouasie-Nouvelle-Guinée|Polynésie française|Samoa|Tonga|Tuvalu|Vanuatu|Wallis-et-Futuna'.split('|') },
];
const PAYS_HORS_AFRIQUE = ZONES_HORS_AFRIQUE.flatMap((z) => z.pays);

// À l'inscription : la situation choisie décide de la question posée et des pays proposés.
const SITUATIONS = [
  { id: 'afrique', nom: 'En Afrique', aide: 'Vit sur le continent', question: 'Pays' },
  { id: 'diaspora', nom: 'Diaspora', aide: 'D’Afrique, vit ailleurs', question: 'Pays de résidence' },
  { id: 'afrodescendant', nom: 'Afrodescendant', aide: 'Ancêtres venus d’Afrique', question: 'Pays' },
];

// Couleurs de la carte, du seuil le plus haut au plus bas.
const SEUILS_CARTE = [
  { min: 10, classe: 'n3', libelle: '10 bibliothèques et plus' },
  { min: 5, classe: 'n2', libelle: '5 à 9' },
  { min: 1, classe: 'n1', libelle: '1 à 4' },
  { min: 0, classe: 'n0', libelle: 'Pas encore' },
];

export { SITE, LIENS, CATEGORIES, OUTILS, RENCONTRES, DUREE_MAX, TAILLE_MAX_MO, LANGUES_SITE, DUREES, FORMATS, ILES, PAYS_DIASPORA, TERRITOIRES_AFRIQUE, ZONES_HORS_AFRIQUE, PAYS_HORS_AFRIQUE, SITUATIONS, SEUILS_CARTE };
