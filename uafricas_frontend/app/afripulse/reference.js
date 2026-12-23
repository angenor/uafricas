// Les listes d'Afripulse. Elles ne changent pas d'un pays à l'autre.

const MOIS = ['Janvier', 'Février', 'Mars', 'Avril', 'Mai', 'Juin', 'Juillet', 'Août', 'Septembre', 'Octobre', 'Novembre', 'Décembre'];
const REGIONS = { nord: 'Afrique du Nord', ouest: 'Afrique de l’Ouest', centre: 'Afrique centrale', est: 'Afrique de l’Est', sud: 'Afrique australe' };
const LANGUES_SITE = ['Français', 'English', 'Español', 'Português', 'العربية', 'Hausa', 'አማርኛ', 'isiZulu', 'Èdè Yorùbá', 'Malagasy', 'Asụsụ Igbo', 'Wolof', 'Lingála', 'Fulfulde'];

// Du plus simple au plus lourd. facile : on part sans rien demander avant.
const REGIMES = {
  '=': { id: 'chez', nom: 'Chez vous', court: 'Chez vous', couleur: '#4A4238', facile: true, texte: 'Redécouvrez votre pays.' },
  L: { id: 'libre', nom: 'Sans visa', court: 'Sans visa', couleur: '#1E8A1E', facile: true, texte: 'Aucune demande avant le départ.' },
  A: { id: 'arrivee', nom: 'Visa à l’arrivée', court: 'À l’arrivée', couleur: '#93C456', facile: true, texte: 'Le visa se prend à l’aéroport ou à la frontière.' },
  T: { id: 'eta', nom: 'Autorisation en ligne', court: 'En ligne', couleur: '#FFC24B', facile: false, texte: 'Une demande simple sur Internet avant le départ.' },
  E: { id: 'evisa', nom: 'E-visa', court: 'E-visa', couleur: '#FF8746', facile: false, texte: 'Le visa se demande en ligne avant le départ.' },
  R: { id: 'requis', nom: 'Visa à demander', court: 'Visa', couleur: '#A74916', facile: false, texte: 'Le visa se demande au consulat avant le départ.' },
};

const ENVIES = [
  { id: 'nature', nom: 'Nature', illus: 'nature' },
  { id: 'safari', nom: 'Parcs', illus: 'safari' },
  { id: 'plage', nom: 'Mer et eau', illus: 'plage' },
  { id: 'aventure', nom: 'Montagne', illus: 'aventure' },
  { id: 'culture', nom: 'Monuments', illus: 'culture' },
  { id: 'memoire', nom: 'Mémoire', illus: 'memoire' },
];

// Pourquoi l'on voyage, quand on vit hors d'Afrique.
const OBJETS = [
  { id: 'touriste', nom: 'Touriste', illus: 'souvenirs' },
  { id: 'afrodescendant', nom: 'Afrodescendant', illus: 'racines' },
  { id: 'diaspora', nom: 'Diaspora', illus: 'retour' },
];

const ONGLETS = [
  { id: 'decouvrir', nom: 'Découvrir', aide: 'Lieux, plats, visages', illus: 'souvenirs', couleur: '#FFC24B' },
  { id: 'preparer', nom: 'Préparer son voyage', aide: 'Visa, vaccins, saison', illus: 'passeport', couleur: '#8CC98C' },
  { id: 'sortir', nom: 'Dormir, goûter, sortir', aide: 'Les bonnes adresses', illus: 'hebergement', couleur: '#FF9F6B' },
  { id: 'racines', nom: 'Racines', aide: 'Mémoire et savoir-faire', illus: 'racines', couleur: '#D9A06B' },
  { id: 'rester', nom: 'Opportunités', aide: 'Investir, revenir', illus: 'budget', couleur: '#A9ABDF' },
];

const CRITERES = [
  { id: 'arrivee', nom: 'L’accueil à l’arrivée', illus: 'passeport', aide: 'Ex. : un guichet d’information en plusieurs langues' },
  { id: 'securite', nom: 'La sécurité', illus: 'securite', aide: 'Ex. : des taxis enregistrés à la sortie' },
  { id: 'proprete', nom: 'La propreté', illus: 'nature', aide: 'Ex. : des poubelles près des sites' },
  { id: 'transports', nom: 'Les transports', illus: 'bus', aide: 'Ex. : des horaires affichés' },
  { id: 'prix', nom: 'La qualité et les prix', illus: 'budget', aide: 'Ex. : des tarifs clairs pour tous' },
];

// Les autres applications d'AfricanS. adresse : à remplacer par l'adresse de la plateforme.
const MODULES = {
  afroback: { nom: 'Afroback', illus: 'retour', texte: 'Le guichet du retour : statut, nationalité, foncier.' },
  diapertise: { nom: 'Afrodiapertise', illus: 'contribuer', texte: 'Un emploi, une mission, votre expertise.', adresse: '/afrodiapertise' },
  sabbafrica: { nom: 'Sabbafrica', illus: 'weekend', texte: 'Un congé sabbatique utile, quelques semaines.', adresse: '/afrodiapertise/conges' },
  marche: { nom: 'AfroZmarket', illus: 'budget', texte: 'Acheter, vendre et investir entre Africains.', adresse: '/marche-africain' },
  rootstree: { nom: 'Rootstree', illus: 'arbre', texte: 'Construire son arbre généalogique.', adresse: '/arbre-genealogique' },
  africonnect: { nom: 'Africonnect', illus: 'famille', texte: 'Retrouver des proches perdus de vue.', adresse: '/retrouve-amis' },
  humantech: { nom: 'Humantech', illus: 'origines', texte: 'Écouter les gardiens de la mémoire.', adresse: '/bibliotheque/humaine' },
  africalive: { nom: 'Africalive', illus: 'mobile', texte: 'Vidéos, récits et forum Pontafrodia.', adresse: '/evenements/liste' },
  goodways: { nom: 'Goodways', illus: 'securite', texte: 'Signaler une tracasserie pendant le voyage.', adresse: '/universite/gouvernance/goodways' },
};

const GENRES_ADRESSE = [
  { nom: 'Hôtels', illus: 'hebergement', couleur: '#FFC24B' }, { nom: 'Résidences', illus: 'retour', couleur: '#F2B38C' }, { nom: 'Restaurants', illus: 'gastronomie', couleur: '#FF9F6B' },
  { nom: 'Bars et maquis', illus: 'festival', couleur: '#E9C46A' }, { nom: 'Plages privées', illus: 'plage', couleur: '#9ED8D0' }, { nom: 'Fermes touristiques', illus: 'nature', couleur: '#A8D49A' },
  { nom: 'Événements festifs', illus: 'culture', couleur: '#F4A6A0' }, { nom: 'Safaris', illus: 'safari', couleur: '#DDBB7C' }, { nom: 'Guides touristiques', illus: 'famille', couleur: '#BFC1EA' },
  { nom: 'Jeux et discothèques', illus: 'aventure', couleur: '#C9D97B' },
];
// Qui contribue. verifiable : l'équipe peut contrôler l'activité et lui donner la coche verte.
const PROFILS = [
  { id: 'citoyen', nom: 'Citoyen', illus: 'local' },
  { id: 'diaspora', nom: 'Diaspora', illus: 'monde' },
  { id: 'voyageur', nom: 'Voyageur', illus: 'weekend' },
  { id: 'hote', nom: 'Hôte touristique', illus: 'hebergement', verifiable: true },
  { id: 'office', nom: 'Office de tourisme', illus: 'carte', verifiable: true },
  { id: 'agence', nom: 'Agence de voyage', illus: 'bus', verifiable: true },
];
// Ce qu'un professionnel peut acheter pour une semaine. Les prix se fixent dans « Publicités et prix » (administrateur).
const FORMULES = [
  { id: 'avant', nom: 'Mise en avant', illus: 'souvenirs', texte: 'En tête des listes du pays, avec un badge.' },
  { id: 'pub', nom: 'Publicité', illus: 'avis', texte: 'Une carte sur l’accueil d’Afripulse, plus la tête de liste.' },
];
const SEMAINE = 7 * 24 * 3600 * 1000;
// Les secteurs où investir. cle : indicateur de la Banque mondiale (OFFICIEL[pays].eco) ; fait : comment le lire ; idees : pistes générales.
const pourCent = (v) => v.toLocaleString('fr-FR', { maximumFractionDigits: 1 }) + ' %';
const SECTEURS = [
  { id: 'agriculture', nom: 'Agriculture', image: 'agriculture', cle: 'agr', fait: (v) => pourCent(v) + ' de la richesse du pays', idees: 'Transformer sur place, stocker au frais, irriguer, vendre en ligne.' },
  { id: 'energie', nom: 'Énergie', image: 'energie', cle: 'elec', fait: (v) => pourCent(v) + ' des habitants ont l’électricité', idees: 'Solaire, mini-réseaux, cuisson propre, entretien.' },
  { id: 'numerique', nom: 'Numérique', image: 'informatique', cle: 'net', fait: (v) => pourCent(v) + ' des habitants utilisent Internet', idees: 'Paiement mobile, services en ligne, formation, centres de données.' },
  { id: 'tourisme', nom: 'Tourisme', image: 'tourisme', cle: '', fait: (v) => (v ? v + ' mois de beau temps par an' : 'Nature, culture, accueil'), idees: 'Hébergements, guides, écotourisme, artisanat.' },
  { id: 'habitat', nom: 'Villes et habitat', image: 'habitat', cle: 'croit', fait: (v) => 'Villes : ' + (v > 0 ? '+' : '') + pourCent(v) + ' d’habitants par an', idees: 'Logements abordables, matériaux locaux, transports urbains.' },
  { id: 'sante', nom: 'Santé', image: 'sante', cle: 'med', fait: (v) => (v < .05 ? 'Moins de 0,1' : v.toLocaleString('fr-FR')) + ' médecin pour 1 000 habitants', idees: 'Cliniques, médicaments, télémédecine, maintenance.' },
  { id: 'education', nom: 'Éducation', image: 'education', cle: 'jeune', fait: (v) => pourCent(v) + ' de la population a moins de 15 ans', idees: 'Écoles, métiers techniques, livres et contenus numériques.' },
  { id: 'eau', nom: 'Eau', image: 'eau', cle: 'eau', fait: (v) => pourCent(v) + ' des habitants ont un accès de base à l’eau', idees: 'Forages, traitement, assainissement, recyclage.' },
  { id: 'industrie', nom: 'Industrie', image: 'industrie', cle: 'man', fait: (v) => pourCent(v) + ' de la richesse du pays', idees: 'Agroalimentaire, textile, emballage, assemblage.' },
  { id: 'services', nom: 'Commerce et services', image: 'commerce', cle: 'srv', fait: (v) => pourCent(v) + ' de la richesse du pays', idees: 'Distribution, logistique, services aux entreprises.' },
  { id: 'mines', nom: 'Ressources naturelles', image: 'mines', cle: 'mine', fait: (v) => pourCent(v) + ' de la richesse du pays', idees: 'Transformation locale, sous-traitance, remise en état des sites.' },
  { id: 'foret', nom: 'Forêts et climat', image: 'climat', cle: 'foret', fait: (v) => pourCent(v) + ' du pays est couvert de forêts', idees: 'Reboisement, bois certifié, produits forestiers.' },
];
const GENRES_SITE = ['Relief naturel', 'Site naturel', 'Parc naturel', 'Plage', 'Mer et rivière', 'Monument', 'Édifice', 'Mosquée', 'Église', 'Pont'];
const GENRES_PERSONNE = ['Musique', 'Arts et lettres', 'Histoire', 'Politique', 'Sport', 'Sciences', 'Entreprise', 'Société'];

// Les rubriques que l'on peut enrichir. id : aussi le nom du tableau dans la fiche. points : gagnés après relecture.
// champs : type texte, long, choix ou photo ; requis : obligatoire ; aide : exemple affiché. Un champ facultatif rempli ajoute 2 points.
const RUBRIQUES = [
  { id: 'sites', nom: 'Un site emblématique', illus: 'souvenirs', points: 20, couleur: '#FFD98F', question: 'Le lieu que tout visiteur doit voir, c’est lequel ?', champs: [
    { id: 'nom', nom: 'Nom du site', type: 'texte', requis: true, aide: 'Lac Rose' },
    { id: 'genre', nom: 'Type de site', type: 'choix', requis: true, options: GENRES_SITE },
    { id: 'ville', nom: 'Ville ou village', type: 'texte', requis: true, aide: 'Dakar' },
    { id: 'gestionnaire', nom: 'Gestionnaire', type: 'texte', aide: 'Commune, ministère…' },
    { id: 'horaires', nom: 'Horaires et tarif', type: 'texte', aide: 'Tous les jours, gratuit' },
    { id: 'acces', nom: 'Comment y aller', type: 'texte', aide: 'Bus, taxi, pirogue…' },
    { id: 'site', nom: 'Site web', type: 'texte', aide: 'https://…' },
    { id: 'position', nom: 'Position', type: 'position' },
    { id: 'photo', nom: 'Photo', type: 'photo' },
    { id: 'texte', nom: 'Ce qu’on y voit, ce qu’on y ressent', type: 'long', requis: true },
    { id: 'conseil', nom: 'Le conseil d’un habitant', type: 'long', aide: 'Venez le matin, avant la chaleur' },
  ] },
  { id: 'plats', nom: 'Une recette populaire', illus: 'gastronomie', points: 20, couleur: '#FFC2A0', question: 'Quel plat sent la maison ?', champs: [
    { id: 'nom', nom: 'Titre de la recette', type: 'texte', requis: true, aide: 'Thiéboudienne' },
    { id: 'ou', nom: 'Où la mange-t-on ?', type: 'texte', requis: true, aide: 'Saint-Louis' },
    { id: 'ingredients', nom: 'Ingrédients, un par ligne', type: 'long' },
    { id: 'etapes', nom: 'Préparation, une étape par ligne', type: 'long' },
    { id: 'texte', nom: 'Sa petite histoire', type: 'long', requis: true },
    { id: 'photo', nom: 'Photo', type: 'photo' },
  ] },
  { id: 'gens', nom: 'Une personnalité', illus: 'famille', points: 15, couleur: '#C6E3BC', question: 'Qui inspire la jeunesse de votre pays ?', champs: [
    { id: 'nom', nom: 'Nom complet', type: 'texte', requis: true },
    { id: 'genre', nom: 'Domaine', type: 'choix', requis: true, options: GENRES_PERSONNE },
    { id: 'annees', nom: 'Naissance et décès', type: 'texte', aide: '1906 – 2001' },
    { id: 'lien', nom: 'Lien de référence', type: 'texte', aide: 'https://…' },
    { id: 'texte', nom: 'Biographie courte', type: 'long', requis: true },
    { id: 'photo', nom: 'Photo libre de droits', type: 'photo' },
  ] },
  { id: 'memoires', nom: 'Un lieu de mémoire', illus: 'memoire', points: 20, couleur: '#E8C3A0', question: 'Quelle histoire ne doit pas se perdre ?', champs: [
    { id: 'nom', nom: 'Nom du lieu', type: 'texte', requis: true },
    { id: 'ville', nom: 'Ville ou village', type: 'texte', requis: true },
    { id: 'acces', nom: 'Comment le visiter', type: 'texte' },
    { id: 'position', nom: 'Position', type: 'position' },
    { id: 'texte', nom: 'L’histoire à transmettre', type: 'long', requis: true },
    { id: 'photo', nom: 'Photo', type: 'photo' },
  ] },
  { id: 'savoirs', nom: 'Un savoir-faire ancestral', illus: 'origines', points: 20, couleur: '#F4B8A8', question: 'Quel geste des anciens faut-il transmettre ?', champs: [
    { id: 'nom', nom: 'Nom du savoir-faire', type: 'texte', requis: true, aide: 'Teinture à l’indigo' },
    { id: 'genre', nom: 'Type', type: 'choix', requis: true, options: ['Artisanat', 'Agriculture et pêche', 'Santé et plantes', 'Musique et danse', 'Architecture', 'Cuisine', 'Récit et parole'] },
    { id: 'ville', nom: 'Région ou peuple', type: 'texte', requis: true },
    { id: 'contact', nom: 'Qui le pratique encore ?', type: 'texte' },
    { id: 'texte', nom: 'Comment fait-on, et pourquoi ?', type: 'long', requis: true },
    { id: 'photo', nom: 'Photo', type: 'photo' },
  ] },
  { id: 'infos', nom: 'Une info pratique', illus: 'passeport', points: 10, couleur: '#BFE0D2', question: 'Ce qu’on aurait aimé savoir avant de partir ?', champs: [
    { id: 'nom', nom: 'Information', type: 'choix', requis: true, options: ['Visa', 'Vaccins et santé', 'Sécurité', 'Langue internationale', 'Langue locale la plus utilisée', 'Météo', 'Prises électriques', 'Contacts officiels du tourisme', 'Numéros d’urgence', 'Monnaie et paiement', 'Transports', 'Coutumes et politesse', 'Langue et argot'] },
    { id: 'source', nom: 'Source ou lien officiel', type: 'texte', aide: 'https://…' },
    { id: 'texte', nom: 'Votre information', type: 'long', requis: true },
    { id: 'exemple', nom: 'Un exemple', type: 'long' },
  ] },
  { id: 'secteurs', nom: 'Une opportunité', illus: 'budget', points: 15, couleur: '#CFD0F0', question: 'Où investir, et pourquoi maintenant ?', champs: [
    { id: 'genre', nom: 'Secteur', type: 'choix', requis: true, options: SECTEURS.map((s) => s.nom) },
    { id: 'nom', nom: 'L’opportunité', type: 'texte', requis: true, aide: 'Transformer la mangue séchée' },
    { id: 'ville', nom: 'Ville, région ou zone', type: 'texte' },
    { id: 'source', nom: 'Références', type: 'texte', aide: 'Rapport, organisme, lien' },
    { id: 'texte', nom: 'Présentation', type: 'long', requis: true },
    { id: 'contact', nom: 'Contact utile', type: 'long' },
  ] },
  { id: 'fetes', nom: 'Un événement festif', illus: 'festival', points: 15, couleur: '#FFE3A8', question: 'Quelle fête ne faut-il pas manquer ?', champs: [
    { id: 'nom', nom: 'Nom de la fête', type: 'texte', requis: true, aide: 'Fête des ignames' },
    { id: 'genre', nom: 'Quel genre ?', type: 'choix', requis: true, options: ['Fête traditionnelle', 'Festival', 'Concert', 'Carnaval', 'Fête religieuse', 'Foire ou marché', 'Autre'] },
    { id: 'ville', nom: 'Ville ou village', type: 'texte', requis: true },
    { id: 'mois', nom: 'Le mois', type: 'choix', requis: true, options: ['Janvier', 'Février', 'Mars', 'Avril', 'Mai', 'Juin', 'Juillet', 'Août', 'Septembre', 'Octobre', 'Novembre', 'Décembre'] },
    { id: 'quand', nom: 'Les dates', type: 'texte', aide: 'Du 12 au 15, chaque année' },
    { id: 'prix', nom: 'Entrée', type: 'texte', aide: 'Gratuit' },
    { id: 'contact', nom: 'Organisateur et contact', type: 'texte' },
    { id: 'photo', nom: 'Photo', type: 'photo' },
    { id: 'texte', nom: 'Que fait-on, que fête-t-on ?', type: 'long', requis: true },
  ] },
  { id: 'adresses', pro: true, nom: 'Une adresse', illus: 'hebergement', points: 15, couleur: '#FFD98F', question: 'Présentez votre adresse', champs: [
    { id: 'nom', nom: 'Nom', type: 'texte', requis: true },
    { id: 'genre', nom: 'Catégorie', type: 'choix', requis: true, options: GENRES_ADRESSE.map((g) => g.nom) },
    { id: 'ville', nom: 'Ville et quartier', type: 'texte', requis: true },
    { id: 'gestionnaire', nom: 'Gestionnaire', type: 'texte' },
    { id: 'prix', nom: 'Gamme de prix', type: 'choix', options: ['Petit budget', 'Prix moyens', 'Haut de gamme'] },
    { id: 'horaires', nom: 'Horaires ou dates', type: 'texte' },
    { id: 'telephone', nom: 'Téléphone', type: 'texte', aide: '+225…' },
    { id: 'courriel', nom: 'Courriel', type: 'texte' },
    { id: 'site', nom: 'Site web', type: 'texte', aide: 'https://…' },
    { id: 'position', nom: 'Position', type: 'position' },
    { id: 'registre', nom: 'N° d’enregistrement (coche verte)', type: 'texte', aide: 'SARL, RC n° …' },
    { id: 'photo', nom: 'Photo', type: 'photo' },
    { id: 'texte', nom: 'Ce que l’on y vit', type: 'long', requis: true },
  ] },
  { id: 'circuits', pro: true, nom: 'Un circuit', illus: 'bus', points: 25, couleur: '#BFE0D2', question: 'Présentez votre circuit', champs: [
    { id: 'nom', nom: 'Nom du circuit', type: 'texte', requis: true, aide: 'Route des royaumes' },
    { id: 'jours', nom: 'Nombre de jours', type: 'texte', requis: true, aide: '7' },
    { id: 'ville', nom: 'Pays traversés', type: 'texte', aide: 'Ghana, Togo, Bénin' },
    { id: 'gestionnaire', nom: 'Agence ou office', type: 'texte', requis: true },
    { id: 'prix', nom: 'Prix par personne', type: 'texte', aide: 'À partir de…' },
    { id: 'telephone', nom: 'Téléphone', type: 'texte', aide: '+225…' },
    { id: 'courriel', nom: 'Courriel', type: 'texte' },
    { id: 'site', nom: 'Site web', type: 'texte', aide: 'https://…' },
    { id: 'registre', nom: 'N° d’enregistrement (coche verte)', type: 'texte', aide: 'Licence d’agence n° …' },
    { id: 'photo', nom: 'Photo', type: 'photo' },
    { id: 'etapes', nom: 'Étapes, une par ligne', type: 'long', requis: true },
    { id: 'texte', nom: 'Ce qui le rend unique', type: 'long', requis: true },
  ] },
];

// Les grades du voyageur. Les points viennent du jeu, des pays visités et des contributions relues.
const GRADES = [
  { seuil: 0, nom: 'Curieux', illus: 'local' },
  { seuil: 50, nom: 'Éclaireur', illus: 'carte' },
  { seuil: 150, nom: 'Griot', illus: 'festival' },
  { seuil: 400, nom: 'Ambassadeur', illus: 'monde' },
  { seuil: 1000, nom: 'Gardien de la mémoire', illus: 'racines' },
];

const COMPTE_EXEMPLE = { prenom: 'Evan', nom: 'Bado', photo: '/afripulse/images/compte.svg', admin: true };

// Avis fictifs, signalés comme tels dans la page. À retirer avant la mise en ligne.
const AVIS_EXEMPLES = [
  { id: 'x1', pays: 'gh', auteur: 'Keisha', vit: 'États-Unis', note: 5, texte: 'À Assin Manso, j’ai pleuré, puis on m’a accueillie comme une fille du pays.', exemple: true },
  { id: 'x2', pays: 'sn', auteur: 'Claire', vit: 'France', note: 5, texte: 'Le Saloum en pirogue reste mon plus beau souvenir.', exemple: true },
  { id: 'x3', pays: 'bj', auteur: 'Andrea', vit: 'Brésil', note: 5, texte: 'À Ouidah, des familles portent les mêmes noms que chez moi.', exemple: true },
  { id: 'x4', pays: 'rw', auteur: 'Amina', vit: 'Nigeria', note: 5, texte: 'Entrée simple et rapide. On marche partout dans Kigali.', exemple: true },
  { id: 'x5', pays: 'ke', auteur: 'Thabo', vit: 'Afrique du Sud', note: 4, texte: 'Safari magnifique. Réservez les parcs longtemps à l’avance.', exemple: true },
  { id: 'x6', pays: 'cv', auteur: 'Lúcia', vit: 'Portugal', note: 5, texte: 'Une soirée de morna à Mindelo m’a rappelé ma grand-mère.', exemple: true },
];

// Annonces et circuits fictifs, signalés « Exemple » dans la page : ils montrent le rendu. À retirer avant la mise en ligne.
const SANS_MER = ['bf', 'bi', 'bw', 'cf', 'et', 'ls', 'ml', 'mw', 'ne', 'rw', 'ss', 'sz', 'td', 'ug', 'zm', 'zw'];
const ANNONCES_EXEMPLES = [
  { nom: 'Hôtel Les Baobabs', genre: 'Hôtels', profil: 'hote', auteur: 'Aminata', verifie: true, prix: 'Prix moyens', note: 4.6, retours: 18, texte: 'Douze chambres autour d’un jardin, petit déjeuner du marché.' },
  { nom: 'Résidence Soleil', genre: 'Résidences', profil: 'hote', auteur: 'Paul', prix: 'Prix moyens', note: 4.2, retours: 7, texte: 'Des studios équipés, pratiques pour un long séjour.' },
  { nom: 'Chez Tantine', genre: 'Restaurants', profil: 'citoyen', auteur: 'Moussa', prix: 'Petit budget', note: 4.8, retours: 31, texte: 'Le plat du jour, préparé comme à la maison.' },
  { nom: 'Maquis Le Rendez-vous', genre: 'Bars et maquis', profil: 'citoyen', auteur: 'Grâce', prix: 'Petit budget', note: 4.4, retours: 22, texte: 'Grillades, musique et bonne humeur le samedi.' },
  { nom: 'Plage du Grand Large', genre: 'Plages privées', profil: 'hote', auteur: 'Karim', verifie: true, prix: 'Haut de gamme', note: 4.5, retours: 12, texte: 'Transats, paillotes et poisson grillé face à l’eau.' },
  { nom: 'La Ferme aux saveurs', genre: 'Fermes touristiques', profil: 'hote', auteur: 'Esther', prix: 'Petit budget', note: 4.9, retours: 9, texte: 'Cueillir, cuisiner et déjeuner avec les producteurs.' },
  { nom: 'La Nuit des tambours', genre: 'Événements festifs', profil: 'office', auteur: 'L’office de tourisme', verifie: true, prix: 'Petit budget', note: 4.7, retours: 40, texte: 'Une soirée de percussions ouverte à tous.' },
  { nom: 'Sur la piste des animaux', genre: 'Safaris', profil: 'agence', auteur: 'Une agence locale', verifie: true, prix: 'Haut de gamme', note: 4.6, retours: 15, texte: 'Une journée en petit groupe, avec un pisteur.' },
  { nom: 'Awa, guide de la ville', genre: 'Guides touristiques', profil: 'hote', auteur: 'Awa', verifie: true, prix: 'Petit budget', note: 5, retours: 26, texte: 'Trois heures à pied, des marchés aux histoires secrètes.' },
  { nom: 'Le Parc des rires', genre: 'Jeux et discothèques', profil: 'citoyen', auteur: 'Samuel', prix: 'Petit budget', note: 4.1, retours: 6, texte: 'Des jeux pour les enfants, de la danse pour les grands.' },
].map((a, i) => ({ ...a, id: 'ex' + i, exemple: true }));
const CIRCUITS_EXEMPLES = [
  { nom: 'Des forts à la Porte du non-retour', pays: ['gh', 'tg', 'bj'], jours: 9, prix: 'Sur demande', gestionnaire: 'Une agence d’Accra', profil: 'agence', verifie: true, etapes: ['Accra', 'Cape Coast et Elmina', 'Agbodrafo', 'Ouidah', 'Abomey'], texte: 'Une route de mémoire, avec un guide dans chaque ville.' },
  { nom: 'Du Saloum au fleuve Gambie', pays: ['sn', 'gm'], jours: 7, prix: 'Sur demande', gestionnaire: 'Un office de tourisme', profil: 'office', verifie: true, etapes: ['Dakar et Gorée', 'Delta du Saloum', 'Île Kunta Kinteh', 'Wassu'], texte: 'En pirogue, de village en village.' },
  { nom: 'Grands animaux et grands lacs', pays: ['ke', 'tz', 'ug'], jours: 12, prix: 'Sur demande', gestionnaire: 'Une agence de Nairobi', profil: 'agence', etapes: ['Masai Mara', 'Kilimandjaro', 'Bwindi'], texte: 'Savane, sommets et forêt des gorilles.' },
].map((c, i) => ({ ...c, id: 'cx' + i, exemple: true }));

export { MOIS, REGIONS, LANGUES_SITE, REGIMES, ENVIES, OBJETS, ONGLETS, CRITERES, MODULES, GENRES_ADRESSE, PROFILS, FORMULES, SEMAINE, pourCent, SECTEURS, GENRES_SITE, GENRES_PERSONNE, RUBRIQUES, GRADES, COMPTE_EXEMPLE, AVIS_EXEMPLES, SANS_MER, ANNONCES_EXEMPLES, CIRCUITS_EXEMPLES };
