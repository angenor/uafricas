// Réglages de la page : liens, familles, thèmes, types d'auteur, statuts, seuils, territoires.

const SITE = '';

// Adresses relevées dans le menu du site. Goodways a sa propre adresse depuis décembre 2026.
const LIENS = {
  ideaforces: SITE + '/universite/gouvernance/ideaforces',
  novagouv: SITE + '/universite/gouvernance',
  goodways: SITE + '/universite/gouvernance/goodways',
  codimoi: SITE + '/codi-moi',
  factcheck: SITE + '/universite/gouvernance/factcheck',
  diapertise: SITE + '/afrodiapertise',
  africalive: SITE + '/evenements',
  africamood: SITE + '/medias',
  librafrica: SITE + '/bibliotheque/numerique',
};

// Le vote sur une idée dure une semaine à partir de sa publication.
const JOURS_VOTE = 7;
const SEUIL_SYNTHESE = 300; // soutiens nécessaires pour qu'une idée passe en synthèse
const SEUILS_CARTE = [
  { min: 15, classe: 'n3', libelle: '15 et plus' },
  { min: 8, classe: 'n2', libelle: '8 à 14' },
  { min: 1, classe: 'n1', libelle: '1 à 7' },
  { min: 0, classe: 'n0', libelle: 'Pas encore' },
];

const FAMILLES = [
  { id: 'gouvernance', nom: 'Gouvernance', couleur: '#A74916' },
  { id: 'services', nom: 'Services publics', couleur: '#2B2D6E' },
  { id: 'territoires', nom: 'Territoires', couleur: '#1C8C1C' },
  { id: 'economie', nom: 'Économie', couleur: '#FFC24B' },
  { id: 'image', nom: 'Image et culture', couleur: '#FF8746' },
];

// nom : nom court, pour les tuiles ; complet : intitulé de l'annexe.
const THEMES = [
  { id: 'police', famille: 'gouvernance', nom: 'Police et corruption', complet: 'Intégrité de la police et corruption du quotidien', icone: 'M12 3l7 2.500v5.500c0 4.500-3 8-7 10-4-2-7-5.500-7-10V5.500zM9 12l2 2 4-4' },
  { id: 'finances', famille: 'gouvernance', nom: 'Finances publiques', complet: 'Deniers publics et finances de l’État', icone: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM14.800 9c-.5-1-1.500-1.500-2.800-1.500-1.600 0-2.800.8-2.800 2.200 0 3 5.800 1.500 5.800 4.500 0 1.500-1.300 2.300-3 2.300-1.500 0-2.600-.6-3-1.700M12 6v1.500M12 16.500V18' },
  { id: 'communes', famille: 'gouvernance', nom: 'Communes', complet: 'Communes et gouvernance locale', icone: 'M3 21h18M5 21V9l7-5 7 5v12M10 21v-5h4v5M9 12h.1M15 12h.1M12 4V2' },
  { id: 'administration', famille: 'gouvernance', nom: 'Administration et justice', complet: 'Efficacité de l’administration, célérité des services publics et justice', icone: 'M12 4v16M7 20h10M5 7h14M5 7l-3 7a3 3 0 0 0 6 0zM19 7l-3 7a3 3 0 0 0 6 0z' },
  { id: 'citoyennete', famille: 'gouvernance', nom: 'Citoyenneté et valeurs', complet: 'Citoyenneté, participation et valeurs', icone: 'M8 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM16 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM2 20a6 6 0 0 1 12 0M14 15a6 6 0 0 1 8 5' },
  { id: 'papiers', famille: 'gouvernance', nom: 'Papiers et état civil', complet: 'Papiers, état civil et documents administratifs', icone: 'M6 3h9l4 4v14H6zM14 3v5h5M9 13h7M9 17h4' },
  { id: 'paix', famille: 'gouvernance', nom: 'Paix et sécurité', complet: 'Paix, sécurité et réconciliation', icone: 'M12 21V9M12 14c-4 0-7-2.500-7-7 4 0 7 2.500 7 7zM12 11c0-4 2.500-7 7-8 0 5-3 8-7 8zM8 21h8' },
  { id: 'unite', famille: 'gouvernance', nom: 'Unité et souveraineté', complet: 'Unité africaine et souveraineté', icone: 'M9 12a5 5 0 1 0 0-.1M15 12a5 5 0 1 0 0-.1M12 7.700a5 5 0 0 1 0 8.600' },
  { id: 'sante', famille: 'services', nom: 'Santé', complet: 'Santé publique', icone: 'M9 3h6v6h6v6h-6v6H9v-6H3V9h6z' },
  { id: 'eau', famille: 'services', nom: 'Eau et énergie', complet: 'Eau et énergie', icone: 'M9 3c3 4 5 6 5 9.500a5 5 0 0 1-10 0C4 9 6 7 9 3zM19 4l-3 5h4l-3 5' },
  { id: 'education', famille: 'services', nom: 'Éducation et jeunesse', complet: 'Éducation et jeunesse', icone: 'M2 9l10-5 10 5-10 5zM6 11v5c2 2 10 2 12 0v-5M22 9v6' },
  { id: 'femmes', famille: 'services', nom: 'Femmes et familles', complet: 'Femmes, enfants et familles', icone: 'M12 11a4.500 4.500 0 1 0 0-9 4.500 4.500 0 0 0 0 9zM12 11v10M8.500 17h7' },
  { id: 'numerique', famille: 'services', nom: 'Numérique', complet: 'Numérique : services et paiements', icone: 'M7 2h10v20H7zM11 18.500h2M10 7h4M10 10h4' },
  { id: 'sciences', famille: 'services', nom: 'Sciences et inventions', complet: 'Sciences, recherche et inventions', icone: 'M9 3h6M10 3v6L4.500 18.500A1.700 1.700 0 0 0 6 21h12a1.700 1.700 0 0 0 1.500-2.500L14 9V3M7.500 15h9' },
  { id: 'vie', famille: 'services', nom: 'Conditions de vie', complet: 'Retraite, protection sociale et conditions de vie', icone: 'M3 11l9-7 9 7M5 10v10h14V10M12 17c-2-1.500-3-2.500-3-3.700a1.500 1.500 0 0 1 3-.3 1.500 1.500 0 0 1 3 .3c0 1.200-1 2.200-3 3.700z' },
  { id: 'foncier', famille: 'territoires', nom: 'Terrains et logement', complet: 'Terrains, titres fonciers et logement', icone: 'M3 11l6-5 6 5M5 10v9h8v-9M17 21V10M17 10l4 2-4 2M3 21h18' },
  { id: 'infrastructures', famille: 'territoires', nom: 'Infrastructures', complet: 'Infrastructures publiques et leur entretien', icone: 'M2 17h20M2 12c4 0 5-5 5-5s2 5 5 5 5-5 5-5 1 5 5 5M7 7v13M17 7v13' },
  { id: 'environnement', famille: 'territoires', nom: 'Environnement', complet: 'Déchets et environnement', icone: 'M5 19C4 10 10 4 20 4c0 10-5 16-13 14M5 21c1-5 4-9 9-11' },
  { id: 'agriculture', famille: 'territoires', nom: 'Agriculture', complet: 'Agriculture et alimentation', icone: 'M12 21V10M12 13C6 13 4 10 4 6c5 0 8 2 8 7zM12 10c0-4 3-6 8-6 0 4-2 7-8 7' },
  { id: 'transport', famille: 'territoires', nom: 'Transport', complet: 'Transport et sécurité routière', icone: 'M4 17V6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v11zM4 11h16M7 17v3M17 17v3M8 14h.1M16 14h.1' },
  { id: 'ressources', famille: 'territoires', nom: 'Ressources naturelles', complet: 'Ressources naturelles', icone: 'M6 4h12l4 6-10 11L2 10zM2 10h20M9 10l3 11 3-11-3-6z' },
  { id: 'economie', famille: 'economie', nom: 'Économie et ZLECAf', complet: 'Économie, emploi et ZLECAf', icone: 'M4 20V11h4v9zM10 20V4h4v16zM16 20v-7h4v7zM2 20h20' },
  { id: 'travail', famille: 'economie', nom: 'Travail et emploi', complet: 'Travail, emploi et départs', icone: 'M3 8h18v12H3zM8 8V5h8v3M3 13h18M12 12v2.500' },
  { id: 'circulation', famille: 'economie', nom: 'Circulation', complet: 'Circulation des personnes et des biens : les freins précis', icone: 'M4 8h15l-4-4M20 16H5l4 4' },
  { id: 'tourisme', famille: 'economie', nom: 'Tourisme', complet: 'Tourisme', icone: 'M12 21c5-5 7-8 7-11a7 7 0 0 0-14 0c0 3 2 6 7 11zM12 12.500a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5z' },
  { id: 'diasporas', famille: 'economie', nom: 'Diasporas et afrodescendants', complet: 'Retour et installation des diasporas et des afrodescendants', icone: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18' },
  // Reçoit les sujets proposés qui ne relèvent d'aucun thème. Ne compte pas dans les 19.
  { id: 'image', famille: 'image', nom: 'Image de l’Afrique', complet: 'Image et récits de l’Afrique et des Afrodescendants', icone: 'M2 12s3.500-6.500 10-6.500S22 12 22 12s-3.500 6.500-10 6.500S2 12 2 12zM12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6z' },
  { id: 'ambassadeurs', famille: 'image', nom: 'Artistes et influenceurs', complet: 'Artistes, sportifs et influenceurs, ambassadeurs de l’Afrique', icone: 'M3 10v4h3l8 4V6L6 10zM17.500 9a4 4 0 0 1 0 6M20 6.500a8 8 0 0 1 0 11' },
  { id: 'culture', famille: 'image', nom: 'Culture et patrimoine', complet: 'Culture, création et patrimoine', icone: 'M5 4c3-1.500 11-1.500 14 0v7c0 5.500-3.500 9.500-7 9.500S5 16.500 5 11zM8.500 10h2M13.500 10h2M9.500 15c1.600 1.200 3.400 1.200 5 0' },
  {"id":"mentalites","famille":"image","nom":"Décoloniser les mentalités","complet":"Décolonisation des mentalités et des pratiques","icone":"M9 17H7A5 5 0 0 1 7 7h2M15 7h2a5 5 0 0 1 4 8M8 12h4M3 3l18 18"},
  { id: 'autres', famille: 'economie', nom: 'Autres défis', complet: 'Les défis que vous proposez', icone: 'M12 5v14M5 12h14' },
].map((t) => ({ ...t, couleur: t.id === 'autres' ? '#A74916' : FAMILLES.find((f) => f.id === t.famille).couleur }));

// groupe : choix correspondant dans le filtre « Proposé par ». institution : demande un compte vérifié.
const TYPES_AUTEUR = [
  { id: 'citoyen', nom: 'Citoyen ou citoyenne', badge: 'Citoyen', groupe: 'citoyens', sorte: 'personne', icone: 'M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4 21c0-4 3.500-6.500 8-6.500s8 2.500 8 6.500' },
  { id: 'diaspora', nom: 'Membre des diasporas ou afrodescendant', badge: 'Diasporas', groupe: 'diasporas', sorte: 'personne', icone: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c3 3 3.500 6 3.500 9s-.5 6-3.500 9c-3-3-3.500-6-3.500-9S9 6 12 3z' },
  { id: 'etudiant', nom: 'Élève ou étudiant', badge: 'Étudiant', groupe: 'citoyens', sorte: 'personne', icone: 'M2 9l10-5 10 5-10 5zM6 11.500V17c3.500 3 8.500 3 12 0v-5.500M22 9v6' },
  { id: 'artiste', nom: 'Artiste, créateur de contenu', badge: 'Artiste', groupe: 'citoyens', sorte: 'personne', icone: 'M9 18V5l12-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM21 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z' },
  { id: 'chercheur', nom: 'Chercheur, université', badge: 'Recherche', groupe: 'associations', sorte: 'personne', icone: 'M9 3h6M10 3v6L4.500 18.500A1.700 1.700 0 0 0 6 21h12a1.700 1.700 0 0 0 1.500-2.500L14 9V3M7.500 15h9' },
  { id: 'association', nom: 'Association, ONG', badge: 'Association', groupe: 'associations', sorte: 'groupe', icone: 'M9 11a3.500 3.500 0 1 0 0-7 3.500 3.500 0 0 0 0 7zM2 20c0-3.500 3-5.500 7-5.500s7 2 7 5.500M16 4.500a3.500 3.500 0 0 1 0 6.500M18.500 15c2.200.700 3.500 2.300 3.500 5' },
  { id: 'entreprise', nom: 'Entreprise', badge: 'Entreprise', groupe: 'associations', sorte: 'groupe', icone: 'M3 8h18v12H3zM8 8V5h8v3M3 13h18' },
  { id: 'ecole', nom: 'École, enseignants', badge: 'École', groupe: 'associations', sorte: 'groupe', icone: 'M12 6c-3-2-6-2.500-9-2v14c3-.5 6 0 9 2 3-2 6-2.500 9-2V4c-3-.5-6 0-9 2zM12 6v14' },
  { id: 'media', nom: 'Média, journaliste', badge: 'Média', groupe: 'associations', sorte: 'groupe', icone: 'M3 10v4h3l8 4V6L6 10zM17.500 9a4 4 0 0 1 0 6' },
  { id: 'administration', nom: 'Administration publique', badge: 'Administration', groupe: 'administrations', sorte: 'institution', institution: true, icone: 'M6 3h9l4 4v14H6zM14 3v5h5M9 12h7M9 16h7' },
  { id: 'municipalite', nom: 'Municipalité, collectivité locale', badge: 'Municipalité', groupe: 'municipalites', sorte: 'institution', institution: true, icone: 'M4 21V10l8-6 8 6v11M9 21v-6h6v6M2 21h20' },
  { id: 'gouvernement', nom: 'Gouvernement, ministère', badge: 'Gouvernement', groupe: 'gouvernements', sorte: 'institution', institution: true, icone: 'M3 21h18M4 10h16M12 3L4 10M12 3l8 7M6 10v8M10 10v8M14 10v8M18 10v8M4 18h16' },
  { id: 'organisation', nom: 'Organisation régionale ou continentale', badge: 'Organisation', groupe: 'gouvernements', sorte: 'institution', institution: true, icone: 'M12 3v4M12 7a2.500 2.500 0 1 0 0 5 2.500 2.500 0 0 0 0-5zM10 11.500L6 16M14 11.500l4 4.500M5 21a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5zM19 21a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5z' },
  { id: 'autre', nom: 'Autre', badge: 'Autre', groupe: 'citoyens', sorte: 'autre', icone: 'M12 20h9M16.500 3.500a2 2 0 0 1 3 3L7 19l-4 1 1-4z' },
];
const SORTES_AUTEUR = [{ id: 'personne', nom: 'Une personne' }, { id: 'groupe', nom: 'Un groupe' }, { id: 'institution', nom: 'Une institution' }];
const GROUPES_AUTEUR = [
  { id: 'citoyens', nom: 'Citoyens', icone: 'M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4 21c0-4 3.500-6.500 8-6.500s8 2.500 8 6.500' },
  { id: 'diasporas', nom: 'Diasporas et afrodescendants', icone: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c3 3 3.500 6 3.500 9s-.5 6-3.500 9c-3-3-3.500-6-3.500-9S9 6 12 3z' },
  { id: 'associations', nom: 'Associations, entreprises, recherche', icone: 'M9 11a3.500 3.500 0 1 0 0-7 3.500 3.500 0 0 0 0 7zM2 20c0-3.500 3-5.500 7-5.500s7 2 7 5.500M16 4.500a3.500 3.500 0 0 1 0 6.500M18.500 15c2.200.700 3.500 2.300 3.500 5' },
  { id: 'administrations', nom: 'Administrations', icone: 'M6 3h9l4 4v14H6zM14 3v5h5M9 12h7M9 16h7' },
  { id: 'municipalites', nom: 'Municipalités', icone: 'M4 21V10l8-6 8 6v11M9 21v-6h6v6M2 21h20' },
  { id: 'gouvernements', nom: 'Gouvernements et organisations', icone: 'M3 21h18M4 10h16M12 3L4 10M12 3l8 7M6 10v8M10 10v8M14 10v8M18 10v8M4 18h16' },
];

const STATUTS = [
  { id: 'debat', nom: 'Ouverte au débat', aide: 'On peut aimer, soutenir, commenter.' },
  { id: 'synthese', nom: 'Synthèse de l’auteur', aide: 'Assez de soutiens : l’auteur relit la synthèse, déjà écrite avec les forces.' },
  { id: 'consulter', nom: 'À consulter', aide: 'La synthèse est ouverte à tous.' },
  { id: 'africalive', nom: 'Présentée sur Africalive', aide: 'Débattue en direct.' },
];

const TRIS = [
  { id: 'soutiens', nom: 'Les plus soutenues', icone: 'M3 10v4h3l8 4V6L6 10zM17.500 9a4 4 0 0 1 0 6' },
  { id: 'recentes', nom: 'Les plus récentes', icone: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7v5l3.500 2' },
  { id: 'commentees', nom: 'Les plus commentées', icone: 'M4 5h16v11H9l-5 4V5z' },
  { id: 'completer', nom: 'À compléter', icone: 'M10 4h4v3.500a1.800 1.800 0 1 0 0 3.500V14h-3.500a1.800 1.800 0 1 1-3.500 0H4v-4h3.500a1.800 1.800 0 1 0 2.500-2.500zM17 14v6M14 17h6' },
];

// Les six questions du formulaire, dans l'ordre de la note.
const QUESTIONS = [
  { id: 'probleme', nom: 'Le problème, chez vous', obligatoire: true, etape: 2 },
  { id: 'objectif', nom: 'L’objectif', etape: 2 },
  { id: 'solution', nom: 'Votre solution', titre: 'La solution', obligatoire: true, etape: 2 },
  { id: 'acteurs', nom: 'Les acteurs à mobiliser', etape: 3 },
  { id: 'outils', nom: 'Les outils d’AfricanS utiles', etape: 3 },
  { id: 'chacun', nom: 'Ce que chacun peut faire', etape: 3 },
];

// Première parution des deux indices.
// Les 3 meilleurs restent à l'honneur sur la page des idées pendant 3 jours.
const JOURS_HONNEUR = 3;
// L'agent qui prépare la fiche à partir de quelques phrases. Mettre false pour le retirer.
const AGENT_ACTIF = true;
// Adresses réservées aux États et aux organisations entre États. Le serveur garde la liste complète et décide.
// « go » est officiel au Kenya, en Tanzanie et en Ouganda seulement.
const DOMAINES_OFFICIELS = [/(^|\.)(gouv|gov|gob)\.[a-z]{2}$/, /(^|\.)go\.(ke|tz|ug)$/, /(^|\.)gouv\.qc\.ca$/, /(^|\.)gc\.ca$/, /\.gov$/, /\.int$/, /(^|\.)africanunion\.org$/, /(^|\.)un\.org$/];
// Durée d'une confirmation, en mois. Ensuite, l'institution demande un nouveau code.
const MOIS_CONFIRMATION = 12;
// Thèmes d'idées reliés à chaque sorte d'étude.
const THEMES_ETUDES = { ZLECAf: ['economie', 'circulation', 'unite'], Mobilité: ['circulation'], Diasporas: ['diasporas'] };
// En dessous de ce nombre d'avis, la note des usagers n'est pas montrée.
const MINIMUM_NOTES = 5;
const PREMIER_INDICE = 'décembre 2028';
// Principes généraux de la méthode. Le comité directeur en fixera les détails.
const GARANTIES = [
  'Chaque note s’appuie sur une preuve publique',
  'Une donnée introuvable n’est jamais comptée comme un zéro',
  'Deux experts vérifient chaque pays',
  'Chaque État peut répondre avant la parution',
  'L’avis des usagers reste à part : leurs notes et le baromètre',
];
// Les deux indices de l'observatoire. Le score d'un indice est la moyenne de ses dimensions.
const INDICES = [
  {
    id: 'diasporas', image: 'jeu-diasporas', nom: 'Accueil et intégration des afrodescendants et des diasporas', court: 'Afrodescendants et diasporas',
    dimensions: [
      { id: 'nationalite', image: 'jeu-circulation', themes: ['diasporas', 'papiers'], nom: 'Nationalité et séjour', court: 'Nationalité et séjour', texte: 'Devenir citoyen, entrer, rester.' },
      { id: 'accueil', image: 'jeu-diasporas', themes: ['diasporas', 'administration'], nom: 'Accueil et démarches', court: 'Accueil et démarches', texte: 'Un guichet, des réponses, des délais.' },
      { id: 'activite', image: 'note-diplome', themes: ['travail', 'economie', 'foncier'], nom: 'Travail, terre et entreprise', court: 'Travail et terre', texte: 'Diplômes reconnus, terrain, création d’entreprise.' },
      { id: 'societe', image: 'obs-comite', themes: ['education', 'sante', 'culture'], nom: 'Vie sociale et citoyenne', court: 'Vie sociale', texte: 'École, santé, langue, participation.' },
    ],
  },
  {
    id: 'mobilite', image: 'jeu-echanges', nom: 'Mobilité interne et application effective de la ZLECAf', court: 'Mobilité et ZLECAf',
    dimensions: [
      { id: 'circulation', image: 'note-frontiere', themes: ['circulation'], nom: 'Libre circulation', court: 'Libre circulation', texte: 'Visas, frontières, séjour.' },
      { id: 'zlecaf', image: 'jeu-echanges', themes: ['economie', 'circulation'], nom: 'Application effective de la ZLECAf', court: 'Application de la ZLECAf', texte: 'Ce que l’État applique vraiment.' },
      { id: 'textes', image: 'jeu-ratification', themes: ['unite', 'administration'], nom: 'Conformité des lois aux textes régionaux sur l’intégration', court: 'Conformité aux textes', texte: 'Les lois du pays suivent les traités signés.' },
    ],
  },
];
const OUTILS = [
  { nom: 'Goodways', texte: 'Copier ce qui marche déjà', lien: LIENS.goodways, icone: 'M5 21V4M5 4h13l-3 4.500L18 13H5' },
  { nom: 'Codimoi', texte: 'Partager une bonne pratique', lien: LIENS.codimoi, icone: 'M4 5h16v11H9l-5 4V5zM8 9h8M8 12h5' },
  { nom: 'Afrofactcheck', texte: 'Vérifier une idée reçue', lien: LIENS.factcheck, icone: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM8 12l3 3 5-6' },
  { nom: 'Diapertise', texte: 'Un expert pour porter l’idée', lien: LIENS.diapertise, icone: 'M4 8h16v12H4zM9 8V5h6v3M4 13h16M12 12v2' },
  { nom: 'Africalive', texte: 'Débattre en direct', lien: LIENS.africalive, icone: 'M3 7h13v10H3zM16 10l5-3v10l-5-3' },
  { nom: 'Africa mood', texte: 'Radios et télés africaines', lien: LIENS.africamood, icone: 'M3 9h18v11H3zM8 4l4 5 4-5M7 14h6' },
];

const LANGUES_SITE = ['Français', 'English', 'Español', 'Português', 'العربية', 'Hausa', 'አማርኛ', 'isiZulu', 'Èdè Yorùbá', 'Malagasy', 'Asụsụ Igbo', 'Wolof', 'Lingála', 'Fulfulde'];

// Régions de l'Union africaine, pour le filtre de la carte et de l'indice.
// Couleur d'une région selon la part d'avis favorables.
const PALIERS_AVIS = [
  { min: 80, couleur: '#1C8C1C', libelle: '80 % et plus' },
  { min: 70, couleur: '#3F9D3C', libelle: '70 à 79 %' },
  { min: 60, couleur: '#8CC786', libelle: '60 à 69 %' },
  { min: 0, couleur: '#E3F1DD', libelle: 'Moins de 60 %' },
];
// Un sujet citoyen reste 7 jours en vue. Très apprécié, il revient une semaine sur quatre.
const VUE_CITOYENNE = { jours: 7, part: 80, avis: 50, retour: 4 };
// Couleur d'un État selon son score, sur 100.
const PALIERS_INDICE = [
  { min: 75, couleur: '#2B2D6E', libelle: '75 à 100' },
  { min: 50, couleur: '#5F62AE', libelle: '50 à 74' },
  { min: 25, couleur: '#9C9ED3', libelle: '25 à 49' },
  { min: 0, couleur: '#D0D1EC', libelle: '0 à 24' },
];
const REGIONS = [
  { nom: 'Afrique de l’Ouest', pays: 'Bénin|Burkina Faso|Cap-Vert|Côte d’Ivoire|Gambie|Ghana|Guinée|Guinée-Bissau|Liberia|Mali|Niger|Nigeria|Sénégal|Sierra Leone|Togo'.split('|') },
  { nom: 'Afrique centrale', pays: 'Burundi|Cameroun|Centrafrique|Congo|Gabon|Guinée équatoriale|RD Congo|Sao Tomé-et-Principe|Tchad'.split('|') },
  { nom: 'Afrique de l’Est', pays: 'Comores|Djibouti|Érythrée|Éthiopie|Kenya|Madagascar|Maurice|Ouganda|Rwanda|Seychelles|Somalie|Soudan|Soudan du Sud|Tanzanie'.split('|') },
  { nom: 'Afrique australe', pays: 'Afrique du Sud|Angola|Botswana|Eswatini|Lesotho|Malawi|Mozambique|Namibie|Zambie|Zimbabwe'.split('|') },
  { nom: 'Afrique du Nord', pays: 'Algérie|Égypte|Libye|Maroc|Mauritanie|Tunisie'.split('|') },
];

// Petits États insulaires, dessinés en grand sur la carte. cx, cy : vrai centre de l'île ; x, y : centre sur le dessin ;
// echelle : agrandissement ; rayon : zone où l'on peut cliquer ; tx, ty, ancre : place du nom.
const ILES = {
  cv: { cx: 407.5, cy: 417.7, x: 401, y: 420, echelle: 4.6, rayon: 22, tx: 401, ty: 449, ancre: 'middle' },
  st: { cx: 494.4, cy: 460.5, x: 485, y: 471, echelle: 5, rayon: 14, tx: 468, ty: 473, ancre: 'end' },
  sc: { cx: 630.55, cy: 475.95, x: 640, y: 458, echelle: 28, rayon: 13, tx: 640, ty: 478, ancre: 'middle' },
  km: { cx: 598, cy: 496.3, x: 605, y: 485, echelle: 6, rayon: 14, tx: 621, ty: 491, ancre: 'start' },
  mu: { cx: 636.4, cy: 520.6, x: 638, y: 523, echelle: 13, rayon: 14, tx: 638, ty: 544, ancre: 'middle' },
};

const TERRITOIRES_AFRIQUE = ['Mayotte (Comores)'];
const ZONES_HORS_AFRIQUE = [
  { nom: 'Caraïbes', pays: 'Anguilla|Antigua-et-Barbuda|Aruba|Bahamas|Barbade|Bermudes|Bonaire|Cuba|Curaçao|Dominique|Grenade|Guadeloupe|Haïti|Îles Caïmans|Îles Turques-et-Caïques|Îles Vierges américaines|Îles Vierges britanniques|Jamaïque|Martinique|Montserrat|Porto Rico|République dominicaine|Saint-Barthélemy|Saint-Christophe-et-Niévès|Saint-Martin|Saint-Vincent-et-les-Grenadines|Sainte-Lucie|Sint Maarten|Trinité-et-Tobago'.split('|') },
  { nom: 'Amérique du Nord', pays: 'Canada|États-Unis|Groenland|Mexique|Saint-Pierre-et-Miquelon'.split('|') },
  { nom: 'Amérique centrale et du Sud', pays: 'Argentine|Belize|Bolivie|Brésil|Chili|Colombie|Costa Rica|Équateur|Guatemala|Guyana|Guyane française|Honduras|Nicaragua|Panama|Paraguay|Pérou|Salvador|Suriname|Uruguay|Venezuela'.split('|') },
  { nom: 'Europe', pays: 'Albanie|Allemagne|Andorre|Autriche|Belgique|Biélorussie|Bosnie-Herzégovine|Bulgarie|Chypre|Croatie|Danemark|Espagne|Estonie|Finlande|France|La Réunion (France)|Mayotte (France)|Grèce|Hongrie|Irlande|Islande|Italie|Kosovo|Lettonie|Liechtenstein|Lituanie|Luxembourg|Macédoine du Nord|Malte|Moldavie|Monaco|Monténégro|Norvège|Pays-Bas|Pologne|Portugal|Roumanie|Royaume-Uni|Russie|Saint-Marin|Serbie|Slovaquie|Slovénie|Suède|Suisse|Tchéquie|Ukraine|Vatican'.split('|') },
  { nom: 'Asie et Moyen-Orient', pays: 'Afghanistan|Arabie saoudite|Arménie|Azerbaïdjan|Bahreïn|Bangladesh|Bhoutan|Birmanie|Brunei|Cambodge|Chine|Corée du Nord|Corée du Sud|Émirats arabes unis|Géorgie|Inde|Indonésie|Irak|Iran|Israël|Japon|Jordanie|Kazakhstan|Kirghizistan|Koweït|Laos|Liban|Malaisie|Maldives|Mongolie|Népal|Oman|Ouzbékistan|Pakistan|Palestine|Philippines|Qatar|Singapour|Sri Lanka|Syrie|Tadjikistan|Taïwan|Thaïlande|Timor oriental|Turkménistan|Turquie|Vietnam|Yémen'.split('|') },
  { nom: 'Océanie', pays: 'Australie|Fidji|Îles Marshall|Îles Salomon|Kiribati|Micronésie|Nauru|Nouvelle-Calédonie|Nouvelle-Zélande|Palaos|Papouasie-Nouvelle-Guinée|Polynésie française|Samoa|Tonga|Tuvalu|Vanuatu|Wallis-et-Futuna'.split('|') },
];

// En dessous de ce nombre de réponses, le baromètre d'un État n'est pas montré.
const MINIMUM_BAROMETRE = 20;
// Le baromètre a deux thèmes, de trois questions chacun.
const GROUPES_BAROMETRE = [
  { id: 'integration', nom: 'Intégration africaine', image: 'icone-explorer' },
  { id: 'diasporas', nom: 'Afrodescendants et diasporas', image: 'jeu-diasporas', aide: 'Vous vivez hors d’Afrique ? Répondez pour votre pays d’origine ou de cœur.' },
];
// Textes fixes de l'observatoire : les questions du baromètre, les études et les jeux de données prévus, les fonctions du comité directeur.
const OBSERVATOIRE = {
  barometre: [
    { id: 'appartenance', groupe: 'integration', nom: 'Sentiment d’appartenance', texte: 'Se sentir Africain avant tout, au-delà de son pays', question: 'Je me sens Africain ou Africaine avant tout.', icone: 'M12 20s-8-4.500-8-10.500A4.500 4.500 0 0 1 12 7a4.500 4.500 0 0 1 8 2.500C20 15.500 12 20 12 20z' },
    { id: 'confiance', groupe: 'integration', nom: 'Confiance entre territoires', texte: 'Faire confiance aux citoyens des autres pays africains', question: 'Je fais confiance aux citoyens des autres pays africains.', icone: 'M8 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM16 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM2 20a6 6 0 0 1 12 0M14 15a6 6 0 0 1 8 5' },
    { id: 'zlecaf', groupe: 'integration', nom: 'Connaissance de la ZLECAf', texte: 'Savoir ce qu’est la ZLECAf et ce qu’elle change', question: 'Je sais ce que la ZLECAf change pour moi.', icone: 'M4 20V11h4v9zM10 20V4h4v16zM16 20v-7h4v7zM2 20h20' },
    { id: 'accueil', groupe: 'diasporas', nom: 'Accueil', question: 'Les afrodescendants et les diasporas sont bien accueillis dans mon pays.', icone: 'M3 11l9-7 9 7M5 10v10h14V10M10 20v-6h4v6' },
    { id: 'nationalite', groupe: 'diasporas', nom: 'Nationalité et séjour', question: 'Ils peuvent facilement y obtenir un long séjour ou la nationalité.', icone: 'M6 3h12v18H6zM12 13a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM9 17h6' },
    { id: 'installation', groupe: 'diasporas', nom: 'Travail et installation', question: 'Ils peuvent facilement y travailler et s’y installer.', icone: 'M4 8h16v12H4zM9 8V5h6v3M4 13h16M12 12v2' },
  ],
  etudes: [
    { type: 'ZLECAf', titre: 'Les barrières non tarifaires vues par les PME' },
    { type: 'ZLECAf', titre: 'Les textes nationaux adoptés, pays par pays' },
    { type: 'Mobilité', titre: 'Visas et frontières : les protocoles et leur application' },
    { type: 'Diasporas', titre: 'Revenir s’installer : obstacles et attentes' },
    { type: 'Diasporas', titre: 'Les dispositifs d’accueil : visas, nationalité, diplômes' },
  ],
  donnees: [
    { image: 'jeu-echanges', titre: 'Échanges intra-africains', texte: 'Par pays et par secteur', formats: ['CSV', 'XLSX', 'API'] },
    { image: 'jeu-circulation', titre: 'Indice mobilité et ZLECAf', texte: 'Libre circulation, ZLECAf, textes juridiques', formats: ['CSV', 'XLSX', 'API'] },
    { image: 'obs-indice', titre: 'Indice afrodescendants et diasporas', texte: 'Nationalité, accueil, travail, vie sociale', formats: ['CSV', 'XLSX'] },
    { image: 'obs-barometre', titre: 'Baromètre de perception', texte: 'Réponses anonymisées, par pays', formats: ['CSV'] },
    { image: 'jeu-diasporas', titre: 'Dispositifs d’accueil des diasporas', texte: 'Visas, nationalité, reconnaissance des diplômes', formats: ['CSV', 'XLSX'] },
    { image: 'jeu-ratification', titre: 'Ratification des protocoles', texte: 'ZLECAf et libre circulation, par État', formats: ['CSV', 'API'] },
  ],
  comite: ['Direction de l’observatoire', 'Présidence du comité directeur', 'Économiste · ZLECAf et commerce', 'Juriste · libre circulation', 'Sociologue · diasporas et retour', 'Statisticien · données et méthodes'],
};

export { SITE, LIENS, JOURS_VOTE, SEUIL_SYNTHESE, SEUILS_CARTE, FAMILLES, THEMES, TYPES_AUTEUR, SORTES_AUTEUR, GROUPES_AUTEUR, STATUTS, TRIS, QUESTIONS, JOURS_HONNEUR, AGENT_ACTIF, DOMAINES_OFFICIELS, MOIS_CONFIRMATION, THEMES_ETUDES, MINIMUM_NOTES, PREMIER_INDICE, GARANTIES, INDICES, OUTILS, LANGUES_SITE, PALIERS_AVIS, VUE_CITOYENNE, PALIERS_INDICE, REGIONS, ILES, TERRITOIRES_AFRIQUE, ZONES_HORS_AFRIQUE, MINIMUM_BAROMETRE, GROUPES_BAROMETRE, OBSERVATOIRE };
