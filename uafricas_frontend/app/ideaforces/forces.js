// Les six forces d'une idée. L'auteur en donne quelques-unes, la communauté ajoute les autres.
const FORCES = [
  { id: 'probleme', nom: 'Le problème', court: 'Ce que l’on vit', manque: 'le problème', question: 'Que vit-on, chez vous ?', aide: 'Un fait vécu suffit.', icone: 'M12 3l10 18H2zM12 10v5M12 18h.1' },
  { id: 'solution', nom: 'La solution', court: 'Ce que l’on propose', manque: 'une solution', question: 'Que fait-on à la place ?', aide: 'En mots simples.', icone: 'M9 18h6M10 21h4M12 3a6 6 0 0 1 4 10.500c-.8.800-1 1.500-1 2.500H9c0-1-.2-1.700-1-2.500A6 6 0 0 1 12 3z' },
  { id: 'pas', nom: 'Le premier pas', court: 'Ce que l’on fait dès lundi', manque: 'le premier pas', question: 'Que peut-on faire dès lundi ?', aide: 'Sans attendre personne.', icone: 'M5 21V4M5 4h13l-3 4.500L18 13H5' },
  { id: 'cout', nom: 'Le coût', court: 'Ce qu’il faut réunir', manque: 'le coût', question: 'Que faut-il réunir ?', aide: 'De l’argent, du temps, du matériel.', icone: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM14.800 9c-.5-1-1.500-1.500-2.800-1.500-1.600 0-2.800.8-2.800 2.200 0 3 5.800 1.500 5.800 4.500 0 1.500-1.300 2.300-3 2.300-1.500 0-2.600-.6-3-1.700M12 6v1.500M12 16.500V18' },
  { id: 'exemple', nom: 'La preuve', court: 'Ce qui marche déjà', manque: 'une preuve', question: 'Qu’est-ce qui montre que c’est possible ?', aide: 'Un essai, un chiffre, une pratique vue sur Goodways.', icone: 'M12 21c5-5 7-8 7-11a7 7 0 0 0-14 0c0 3 2 6 7 11zM12 12.500a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5z' },
  { id: 'limite', nom: 'La limite', court: 'Ce qui peut coincer', manque: 'la limite', question: 'Qu’est-ce qui peut mal tourner ?', aide: 'Une idée honnête est plus forte.', icone: 'M12 3l7 2.500v5.500c0 4.500-3 8-7 10-4-2-7-5.500-7-10V5.500zM9 12h6' },
];
// Qui peut commencer. La première ne dépend de personne d'autre.
const ECHELLES = [
  { id: 'nous', icone: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM8 12.500l3 3 5-6', nom: 'À faire nous-mêmes', court: 'Nous-mêmes' },
  { id: 'commune', icone: 'M4 21V10l8-6 8 6v11M9 21v-6h6v6M4 21h16', nom: 'Un quartier, une ville', court: 'Une commune' },
  { id: 'pays', icone: 'M5 21V4M5 4h13l-3 4.500L18 13H5', nom: 'Tout un pays', court: 'Un pays' },
  { id: 'afrique', icone: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c3 3 3.500 6 3.500 9s-.5 6-3.500 9c-3-3-3.500-6-3.500-9S9 6 12 3z', nom: 'Plusieurs pays', court: 'Plusieurs pays' },
];
const COUTS = ['Rien, sauf du temps', 'Une petite cotisation', 'Le budget d’un quartier', 'Un budget public'];
// Pour qui est l'idée, comme sur la page en ligne (« bénéficiaires »).
const BENEFICIAIRES = ['Tout le monde', 'Enfants', 'Jeunes', 'Femmes', 'Anciens', 'Agriculteurs', 'Commerçants', 'Malades', 'Personnes handicapées', 'Diasporas'];
// L'étincelle : un défi, des gens, une contrainte.
const GENS = ['avec les vendeuses du marché', 'avec les enfants d’une école', 'avec les anciens du quartier', 'avec la diaspora', 'avec les agriculteurs', 'avec les artisans', 'avec les étudiants', 'avec les chauffeurs de taxi', 'avec les soignants', 'avec dix voisins', 'avec les pêcheurs', 'avec la radio locale'];
const CONTRAINTES = ['sans argent', 'avec un simple téléphone', 'en sept jours', 'sans électricité', 'dans deux pays à la fois', 'en réutilisant des déchets', 'sans Internet', 'en une seule matinée', 'sans quitter le quartier', 'dans une langue du pays', 'avec une seule moto'];

// Exemples FICTIFS, pour la démonstration. « exemple » (la preuve) renvoie à une vraie pratique de Goodways, dans donnees/pratiques.js.
const FORCES_EXEMPLES = {
  'Voyager partout en Afrique avec sa carte d’identité': { pour: ['Jeunes', 'Commerçants'], echelle: 'afrique', limite: 'Tous les pays n’ont pas de cartes d’identité difficiles à copier.' },
  'Les amendes payées uniquement par mobile, avec reçu par SMS': { pour: ['Commerçants'], echelle: 'pays', exemple: 'mpesa', limite: 'Celui qui n’a pas de téléphone doit garder un guichet.' },
  'Rapporter ses plastiques, gagner du crédit téléphonique': { pour: ['Jeunes'], echelle: 'nous', pas: ['Trouver un coin du marché et une balance', 'Convenir d’un jour de collecte', 'Trouver un acheteur de plastique'], cout: 'Une petite cotisation', exemple: 'wecyclers', limite: 'Il faut un acheteur de plastique pas trop loin.' },
  'Suivre son dossier administratif comme un colis': { echelle: 'commune', pas: ['Commencer par un seul papier, l’acte de naissance'], exemple: 'huduma' },
  'Choisir ensemble 10 % des dépenses de la commune': { echelle: 'commune', pas: ['Réunir un quartier et choisir un seul projet'], cout: 'Le budget d’un quartier', exemple: 'budget', limite: 'Les plus timides ne votent pas : il faut aller les voir.' },
  'Le budget de la commune expliqué en une page': { echelle: 'nous', pas: ['Demander une copie du budget à la commune', 'Le dessiner sur une grande feuille'], cout: 'Rien, sauf du temps', exemple: 'ecoles' },
  'Une appli pour suivre les chantiers publics': { echelle: 'nous', pas: ['Photographier trois chantiers de son quartier'], exemple: 'tracka' },
  'Réparer les forages en 48 heures': { pour: ['Femmes', 'Enfants'], echelle: 'commune', pas: ['Lister les pièces qui cassent le plus souvent'], limite: 'Les réparateurs formés peuvent partir en ville.' },
  'Des cours dans la langue de la maison les trois premières années': { pour: ['Enfants'], echelle: 'pays' },
  'Du solaire sur le toit de chaque école': { pour: ['Enfants'], echelle: 'pays', cout: 'Un budget public' },
  'La retraite pour les travailleurs de l’informel, dès une petite pièce par jour': { pour: ['Anciens', 'Commerçants'], echelle: 'nous', pas: ['Réunir vingt personnes de confiance'], cout: 'Une petite cotisation', exemple: 'caisse', limite: 'La caisse doit avoir plusieurs gardiens.' },
  'Des tuteurs numériques dans chaque marché': { pour: ['Anciens'], echelle: 'nous', pas: ['Trouver deux jeunes et un samedi'], cout: 'Rien, sauf du temps' },
  'Des médecins de la diaspora en téléconsultation': { pour: ['Malades'], echelle: 'afrique', cout: 'Rien, sauf du temps', limite: 'Le médecin de loin ne remplace pas l’infirmier sur place.' },
  'Un stock de médicaments visible par tous': { pour: ['Malades'], echelle: 'pays', exemple: 'drone' },
  'Des circuits de mémoire guidés par les habitants': { pour: ['Diasporas'], echelle: 'nous', pas: ['Écouter trois anciens et noter leurs récits'], exemple: 'parcs' },
  'Un passeport pour les afrodescendants': { pour: ['Diasporas'], echelle: 'afrique', exemple: 'benin' },
  'Un badge lisible avec un QR code pour chaque agent': { echelle: 'pays', origine: 'Publier en ligne la carte de chaque poste de contrôle' },
  'Publier en ligne la carte de chaque poste de contrôle': { echelle: 'nous', pas: ['Noter les postes croisés sur un seul trajet'], cout: 'Rien, sauf du temps' },
  'Un label pour les créateurs qui élèvent l’Afrique': { pour: ['Jeunes'], echelle: 'nous', pas: ['Écrire une charte d’une page', 'Choisir dix premiers créateurs'], cout: 'Rien, sauf du temps' },
  'Une banque de photos libres, faite par des photographes africains': { pour: ['Tout le monde'], echelle: 'nous', pas: ['Réunir cinq photographes d’une ville'], limite: 'Il faut l’accord des personnes photographiées.' },
  'L’argent de la diaspora versé par étapes, photo à l’appui': { pour: ['Diasporas'], echelle: 'nous', pas: ['Découper le projet en quatre étapes', 'Écrire l’accord sur une page'], limite: 'Le voisin peut être de mèche : mieux vaut en choisir deux.' },
  'Afficher les prix officiels à l’entrée de chaque guichet': { echelle: 'commune', cout: 'Rien, sauf du temps' },
};
// Forces ajoutées par la communauté. FICTIF.
const APPORTS_EXEMPLES = {
  'Voyager partout en Afrique avec sa carte d’identité': [['Ama', 'pas', 'Commencer par deux pays voisins, un jour de marché.'], ['Yao P.', 'aide', 'Je connais une association d’étudiants des deux côtés de la frontière.']],
  'Les amendes payées uniquement par mobile, avec reçu par SMS': [['Koffi A.', 'pas', 'Demander un reçu à chaque contrôle, et le garder.']],
  'Suivre son dossier administratif comme un colis': [['Fatou S.', 'limite', 'Si le SMS ne part pas, on ne sait plus où en est le dossier.']],
  'Une appli pour suivre les chantiers publics': [['Hawa S.', 'cout', 'Un téléphone avec appareil photo, et une heure par semaine.']],
  'Des tuteurs numériques dans chaque marché': [['Thandi M.', 'aide', 'Je peux former les premiers tuteurs.']],
};

export { FORCES, ECHELLES, COUTS, BENEFICIAIRES, GENS, CONTRAINTES, FORCES_EXEMPLES, APPORTS_EXEMPLES };
