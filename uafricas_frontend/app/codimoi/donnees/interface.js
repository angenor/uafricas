// Dessins et listes de l'interface de Codimoi (maquette v110).
export const ICONES = {
  palette: 'M12 3a9 9 0 1 0 0 18c1.200 0 1.800-.8 1.800-1.700 0-.5-.2-.9-.5-1.200-.3-.3-.5-.7-.5-1.200 0-.9.8-1.700 1.700-1.700H16a5 5 0 0 0 5-5C21 6.400 17 3 12 3zM7.500 11h.01M10.500 7h.01M15.500 7.500h.01',
  cle: 'M13 9a4 4 0 1 1-8 0 4 4 0 0 1 8 0zM11.9 11.9l8.1 8.1M16 16l2.5-2.5M18.5 18.5l2-2',
  lune: 'M20 14.500A8.500 8.500 0 1 1 9.500 4a7 7 0 0 0 10.500 10.500z', soleil: 'M12 16.500a4.500 4.500 0 1 0 0-9 4.500 4.500 0 0 0 0 9zM12 2v2.500M12 19.500V22M2 12h2.500M19.500 12H22M5 5l1.700 1.700M17.300 17.300L19 19M19 5l-1.700 1.700M6.700 17.300L5 19', regler: 'M4 7h9M17 7h3M4 17h3M11 17h9M15 9.500a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5zM9 19.500a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5z',
  retour: 'M19 12H5M11 6l-6 6 6 6', suite: 'M5 12h14M13 6l6 6-6 6', bas: 'M6 9l6 6 6-6', croix: 'M6 6l12 12M18 6L6 18', plus: 'M12 5v14M5 12h14', coche: 'M5 12.5l4.5 4.5L19 7.5',
  monde: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18', cloche: 'M6 17V11a6 6 0 0 1 12 0v6l1.5 2h-15zM10 21.5h4', aide: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.7.3-1 .8-1 1.7M12 16.5v.1',
  chercher: 'M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM16 16l5 5', lieu: 'M12 21s7-6.5 7-12A7 7 0 0 0 5 9c0 5.500 7 12 7 12zM12 11.500a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5z', coeur: 'M12 20s-8-4.500-8-10.500A4.500 4.500 0 0 1 12 7a4.500 4.500 0 0 1 8 2.500C20 15.500 12 20 12 20z',
  photo: 'M4 8h4l1.500-3h5L16 8h4v11H4zM12 16.500a3.500 3.500 0 1 0 0-7 3.500 3.500 0 0 0 0 7z', plume: 'M20 4c-7 .5-12 5-13.500 12.500L5 20M20 4c0 7-5 11.500-13.500 12.500M11 12l4 .5', message: 'M4 5h16v11H9l-5 4V5z', dehors: 'M9 5H5v14h14v-4M13 4h7v7M20 4l-9 9',
  garder: 'M6 4h12v16l-6-4-6 4z', points: 'M5 11h1.500v2H5zM11.250 11h1.500v2h-1.500zM17.500 11H19v2h-1.500z', cadenas: 'M6 11h12v9H6zM8.500 11V8a3.500 3.500 0 0 1 7 0v3', gens: 'M9 11a3.500 3.500 0 1 0 0-7 3.500 3.500 0 0 0 0 7zM2.500 20c0-4 2.500-6.500 6.500-6.500s6.500 2.500 6.500 6.500M16 4.500a3.500 3.500 0 0 1 0 6.500M18 14c2.300.8 3.500 3 3.500 6',
  jouer: 'M8 5l11 7-11 7z', pause: 'M8 5v14M16 5v14', envoyer: 'M4 12l16-8-5 16-3.500-6.500z', lien: 'M10 14a4 4 0 0 0 6 0l3-3a4 4 0 0 0-6-6l-1 1M14 10a4 4 0 0 0-6 0l-3 3a4 4 0 0 0 6 6l1-1', micro: 'M12 14a3 3 0 0 0 3-3V6a3 3 0 0 0-6 0v5a3 3 0 0 0 3 3zM6 11a6 6 0 0 0 12 0M12 17v4', drapeau: 'M5 21V4h13l-3 4.500 3 4.500H5',
};

export const ICONES_PARTAGE = {
  "amis": "<svg viewBox=\"4 4 40 40\" aria-hidden=\"true\"><circle cx=\"17\" cy=\"15\" r=\"6.5\" fill=\"#E0761F\"/><path d=\"M5 38c0-7.5 5.4-13 12-13s12 5.5 12 13z\" fill=\"#E0761F\"/><circle cx=\"31\" cy=\"17\" r=\"6\" fill=\"#187A18\"/><path d=\"M20 39c0-7 5-12 11-12s11 5 11 12z\" fill=\"#187A18\"/><path d=\"M24 31.5c1.6-1.4 3.6-1.4 5 0\" stroke=\"#FFC24B\" stroke-width=\"2.6\" stroke-linecap=\"round\" fill=\"none\"/></svg>",
  "famille": "<svg viewBox=\"4 4 40 40\" aria-hidden=\"true\"><path d=\"M5 22 24 7l19 15\" stroke=\"#A74916\" stroke-width=\"3.4\" stroke-linecap=\"round\" stroke-linejoin=\"round\" fill=\"none\"/><circle cx=\"15\" cy=\"21\" r=\"4.6\" fill=\"#E0761F\"/><path d=\"M7.5 40c0-5.6 3.4-10 7.5-10s7.5 4.4 7.5 10z\" fill=\"#E0761F\"/><circle cx=\"33\" cy=\"21\" r=\"4.6\" fill=\"#187A18\"/><path d=\"M25.5 40c0-5.6 3.4-10 7.5-10s7.5 4.4 7.5 10z\" fill=\"#187A18\"/><circle cx=\"24\" cy=\"29\" r=\"3.4\" fill=\"#FFC24B\"/><path d=\"M19 41c0-4 2.2-7.4 5-7.4s5 3.4 5 7.4z\" fill=\"#FFC24B\"/></svg>",
  "afrique": "<svg viewBox=\"4 4 40 40\" aria-hidden=\"true\"><rect x=\"7\" y=\"5\" width=\"34\" height=\"38\" rx=\"7\" fill=\"#FFFDF8\" stroke=\"#A74916\" stroke-width=\"3\"/><rect x=\"12\" y=\"10\" width=\"24\" height=\"13\" rx=\"3.5\" fill=\"#E0761F\"/><path d=\"M21 12.5c2-.6 4.3-.3 5.6 1l1.5 2.4-1.6 2.3-1.6 3.1-1.8-2.2-2.6-1.4-.6-2.6z\" fill=\"#FFC24B\"/><rect x=\"12\" y=\"27\" width=\"24\" height=\"3.4\" rx=\"1.7\" fill=\"#187A18\"/><rect x=\"12\" y=\"33.5\" width=\"15\" height=\"3.4\" rx=\"1.7\" fill=\"#E8C9A6\"/></svg>",
  "lien": "<svg viewBox=\"4 4 40 40\" aria-hidden=\"true\"><path d=\"M21 27a7 7 0 0 0 10 .4l6-6a7 7 0 0 0-10-9.9l-2.4 2.4\" stroke=\"#E0761F\" stroke-width=\"4.4\" stroke-linecap=\"round\" fill=\"none\"/><path d=\"M27 21a7 7 0 0 0-10-.4l-6 6a7 7 0 0 0 10 9.9l2.4-2.4\" stroke=\"#A74916\" stroke-width=\"4.4\" stroke-linecap=\"round\" fill=\"none\"/></svg>"
}

// Les motifs de fond, dessinés pour Codimoi d'après des savoir-faire textiles.
export const MOTIFS = (() => {
  const m = (l, h, fond, d) => `url("data:image/svg+xml,${encodeURIComponent(`<svg xmlns='http://www.w3.org/2000/svg' width='${l}' height='${h}'><rect width='${l}' height='${h}' fill='${fond}'/>${d}</svg>`)}")`;
  return {
    bogolan: { nom: 'Terre', fond: '#3A2417', image: m(120, 80, '#3A2417', "<g fill='none' stroke='#E3C79A' stroke-width='4' opacity='.5'><path d='M0 14l15-9 15 9 15-9 15 9 15-9 15 9 15-9 15 9M0 68l15 9 15-9 15 9 15-9 15 9 15-9 15 9 15-9'/><path d='M22 40h16M30 32v16M82 40h16M90 32v16'/></g><g fill='#E3C79A' opacity='.5'><circle cx='60' cy='40' r='4'/><circle cx='0' cy='40' r='4'/><circle cx='120' cy='40' r='4'/></g>") },
    indigo: { nom: 'Indigo', fond: '#1F2A63', image: m(90, 90, '#1F2A63', "<g fill='none' stroke='#A9B8F0' opacity='.45'><circle cx='45' cy='45' r='8' stroke-width='3'/><circle cx='45' cy='45' r='18' stroke-width='2' stroke-dasharray='3 5'/><circle cx='45' cy='45' r='29' stroke-width='4' stroke-dasharray='1 7'/><path d='M0 8l8-8M82 90l8-8M0 82l8 8M82 0l8 8' stroke-width='3'/></g>") },
    bandes: { nom: 'Bandes', fond: '#8A3A0F', image: m(96, 96, '#8A3A0F', "<g opacity='.6'><path d='M0 0h24v24H0zM48 48h24v24H48z' fill='#FFC24B'/><path d='M24 24h24v24H24zM72 72h24v24H72z' fill='#187A18'/><path d='M48 0h24v8H48zM48 16h24v8H48zM0 48h24v8H0zM0 64h24v8H0z' fill='#2A251E'/><path d='M72 24h8v24h-8zM88 24h8v24h-8zM24 72h8v24h-8zM40 72h8v24h-8z' fill='#FFC24B'/></g>") },
    soleils: { nom: 'Soleils', fond: '#B4530F', image: m(110, 110, '#B4530F', "<g opacity='.5'><circle cx='55' cy='55' r='30' fill='#FFC24B'/><circle cx='55' cy='55' r='21' fill='#B4530F'/><circle cx='55' cy='55' r='12' fill='#FFF1D6'/><g stroke='#FFC24B' stroke-width='5' stroke-linecap='round'><path d='M55 12v7M55 91v7M12 55h7M91 55h7M25 25l5 5M80 80l5 5M85 25l-5 5M30 80l-5 5'/></g></g>") },
    foret: { nom: 'Forêt', fond: '#0F4A1C', image: m(80, 100, '#0F4A1C', "<g fill='none' stroke='#9CD08A' stroke-width='3' opacity='.45'><path d='M40 0v100M40 22c-14 0-24-8-26-20M40 22c14 0 24-8 26-20M40 55c-14 0-24-8-26-20M40 55c14 0 24-8 26-20M40 88c-14 0-24-8-26-20M40 88c14 0 24-8 26-20'/></g>") },
  };
})();

export const NIVEAUX = {
  "identifier": {
    "nom": "À identifier",
    "aide": "Il manque un lieu, une date ou des personnes."
  },
  "publiee": {
    "nom": "Publiée",
    "aide": "Racontée par son auteur."
  },
  "documentee": {
    "nom": "Documentée",
    "aide": "Lieu, date et contexte renseignés."
  },
  "verifiee": {
    "nom": "Vérifiée",
    "aide": "Relue, avec au moins une source."
  },
  "source": {
    "nom": "Source à compléter",
    "aide": "Reprise du premier Codimoi : il manque la source."
  }
}

export const ACCES = [
  {
    "id": "moi",
    "nom": "Moi seul",
    "icone": "cadenas",
    "aide": "Personne d’autre"
  },
  {
    "id": "famille",
    "nom": "Ma famille",
    "icone": "coeur",
    "aide": "Mon cercle Famille et mes coffres partagés"
  },
  {
    "id": "communaute",
    "nom": "Ma communauté",
    "icone": "gens",
    "aide": "Mes ami(e)s sur AfricanS"
  },
  {
    "id": "public",
    "nom": "Tout le monde",
    "icone": "monde",
    "aide": "Même sans compte"
  }
]

export const ROLES = [
  [
    "Éclaireur",
    0,
    "pousse"
  ],
  [
    "Passeur",
    40,
    "baton"
  ],
  [
    "Tisserand",
    90,
    "pagne"
  ],
  [
    "Griot",
    160,
    "veillee"
  ],
  [
    "Gardien",
    260,
    "coffre"
  ]
]

export const FONDS = [
  {
    "id": "photo",
    "nom": "Photos",
    "illus": "souvenirs",
    "types": [
      "temps",
      "photos",
      "mystere",
      "rendezvous"
    ]
  },
  {
    "id": "document",
    "nom": "Documents",
    "illus": "passeport",
    "types": [
      "vote"
    ]
  },
  {
    "id": "parole",
    "nom": "Proverbes",
    "illus": "calebasse",
    "types": [
      "parole"
    ]
  },
  {
    "id": "conte",
    "nom": "Contes",
    "illus": "veillee",
    "types": [
      "conte"
    ]
  },
  {
    "id": "son",
    "nom": "Sons et voix",
    "illus": "micro",
    "types": [
      "son"
    ]
  },
  {
    "id": "recit",
    "nom": "Traditions",
    "illus": "palabre",
    "types": [
      "alliance",
      "recueil"
    ]
  }
]

export const CATEGORIES = [
  "Proverbes & Adages",
  "Citations",
  "Histoire",
  "Bonnes pratiques"
]

// Le jeu « Complétez le proverbe » : début, trois fins (la première est la bonne), sens, origine.
export const PROVERBES = [
  [
    "La vraie beauté est dans…",
    [
      "le caractère",
      "le pagne",
      "la parole"
    ],
    "Ce qui rend quelqu’un beau, c’est sa conduite et sa bonté.",
    "Sénégal, wolof"
  ],
  [
    "Toute calebasse a…",
    [
      "son couvercle",
      "son eau",
      "sa fissure"
    ],
    "Chacun finit par rencontrer la personne qui lui correspond.",
    "Sénégal, wolof"
  ],
  [
    "Ce n’est pas le jour du combat qu’on…",
    [
      "aiguise sa lance",
      "compte ses amis",
      "cherche la route"
    ],
    "Il faut se préparer longtemps à l’avance.",
    "Guinée, toma"
  ],
  [
    "La fourmi va lentement, mais…",
    [
      "elle arrive",
      "elle oublie",
      "elle dort"
    ],
    "Avancer sans relâche mène au but plus sûrement que la précipitation.",
    "Guinée-Bissau, kriol"
  ],
  [
    "Tout a une fin, sauf…",
    [
      "la banane qui en a deux",
      "le fleuve",
      "la dette"
    ],
    "Dit avec humour : tout finit un jour par s’achever.",
    "Mali, bambara"
  ],
  [
    "Montre ton or à un ignorant, il en fera…",
    [
      "une hache",
      "un collier",
      "un cadeau"
    ],
    "Ne confie un bien précieux qu’à quelqu’un capable d’en mesurer la valeur.",
    "Guinée, toma"
  ],
  [
    "La vache bouscule son veau, mais…",
    [
      "ne le hait pas",
      "ne l’attend pas",
      "le perd souvent"
    ],
    "Les parents punissent leurs enfants sans cesser de les aimer.",
    "Guinée, peul"
  ]
]

// Les alliances à plaisanterie : qui peut taquiner qui.
export const ALLIES = [
  [
    "Mossi",
    "Samo"
  ],
  [
    "Bissa",
    "Gourounsi"
  ],
  [
    "Bobo",
    "Peul"
  ]
]

export const TAQUINERIES = [
  "{a}, tu arrives toujours quand le repas est prêt. C’est un don.",
  "Je t’ai gardé une place, {a} : celle qui est au soleil.",
  "{a}, même ton ombre marche plus vite que toi.",
  "On m’a dit qu’un {a} travaillait. J’ai demandé une preuve."
]

export const LANGUES = [
  [
    "fr",
    "Français"
  ],
  [
    "en",
    "English"
  ],
  [
    "es",
    "Español"
  ],
  [
    "pt",
    "Português"
  ],
  [
    "ar",
    "العربية"
  ],
  [
    "ha",
    "Hausa"
  ],
  [
    "am",
    "አማርኛ"
  ],
  [
    "zu",
    "isiZulu"
  ],
  [
    "yo",
    "Èdè Yorùbá"
  ],
  [
    "mg",
    "Malagasy"
  ],
  [
    "ig",
    "Asụsụ Igbo"
  ],
  [
    "wo",
    "Wolof"
  ],
  [
    "ln",
    "Lingála"
  ],
  [
    "ff",
    "Fulfulde"
  ]
]

export const EPOQUES = ['Je ne sais pas', 'Aujourd’hui', 'Années 2000 ou après', 'Années 1980-1990', 'Années 1960-1970', 'Années 1940-1950', 'Avant 1940']

export const PROVENANCES = [{ id: 'moi', nom: 'De moi', aide: 'Ma vie, mes moments' }, { id: 'famille', nom: 'De ma famille', aide: 'Mes proches, mes ancêtres', illus: 'famille' }, { id: 'archive', nom: 'Archive publique', aide: 'Archives, musée, mairie', illus: 'coffre' }, { id: 'heritage', nom: 'Hérité en Occident', aide: 'Famille de colon, de missionnaire', illus: 'passeport' }]

export const IDEES_PHOTO = [
        { nom: 'Souvenirs', illus: 'souvenirs', rubrique: '' },
        { nom: 'Tenue africaine', illus: 'pagne', rubrique: 'mode' },
        { nom: 'Coiffure nappy', illus: 'bienetre', rubrique: 'mode', sujet: 'Coiffures, tresses et nattes' },
        { nom: 'Mode', illus: 'pagne', rubrique: 'mode', sujet: 'Créatrices et créateurs d’aujourd’hui' },
        { nom: 'Fête', illus: 'culture', rubrique: 'fetes' },
        { nom: 'Mariage', illus: 'famille', rubrique: 'fetes' },
        { nom: 'Repas', illus: 'gastronomie', rubrique: 'cuisine' },
        { nom: 'Musique, danse', illus: 'festival', rubrique: 'arts' },
        { nom: 'Vieille photo de famille', illus: 'famille', rubrique: 'famille' },
        { nom: 'Mémoire de l’esclavage', illus: 'chaine', rubrique: 'traites', sujet: '' },
        { nom: 'Souvenir de la colonisation', illus: 'memoire', rubrique: 'colonial' },
        { nom: 'Indépendance', illus: 'couronne', rubrique: 'colonial' },
        { nom: 'Diaspora', illus: 'monde', rubrique: 'diasporas' }
      ]

export const THEMES = [
  { id: 'jour', nom: 'Jour', fond: '#F6F0E3', encre: '#A74916' },
  { id: 'nuit', nom: 'Veillée', fond: '#15173A', encre: '#FFC24B' },
  { id: 'savane', nom: 'Savane', fond: '#F7EBCF', encre: '#C27A12' },
  { id: 'foret', nom: 'Forêt', fond: '#E8F0E2', encre: '#1E6B2E' },
  { id: 'indigo', nom: 'Indigo', fond: '#E9ECF6', encre: '#2C3A8C' },
]

// Les autres applications d'AfricanS, reliées à Codimoi.
export const APPLIS = [
  { id: 'afrolang', nom: 'AfroLang', texte: 'Sauvons nos langues', lien: '/afrolang', illus: 'parole' },
  { id: 'africalive', nom: 'Africalive', texte: 'Les évènements autour de l’Afrique', lien: '/evenements', illus: 'agenda' },
  { id: 'africamood', nom: 'Africamood', texte: 'Musique, vidéos, télé et radio', lien: '/medias/tele', illus: 'micro' },
  { id: 'afripulse', nom: 'Afripulse', texte: 'Les opportunités en Afrique', lien: '/afripulse', illus: 'pousse' },
]

export const ACTIVITES = [
  { nom: 'Contes du terroir', texte: 'Un conte scène par scène, à la veillée.', illus: 'veillee', lien: '/activites/contes', photo: 'anansi' },
  { nom: 'Mémoire des familles', texte: 'Les photos et récits des familles.', illus: 'famille', lien: '/activites/memoire-des-familles', photo: 'djenne-1972' },
  { nom: 'Bataille des alliances', texte: 'Joutes amicales entre peuples alliés.', illus: 'alliance', lien: '/activites/joutes', motif: 'soleils' },
  { nom: 'Alliances à plaisanterie', texte: 'Retrouvez les alliés d’un peuple.', illus: 'palabre', lien: '/activites/alliances', motif: 'bandes' },
]
