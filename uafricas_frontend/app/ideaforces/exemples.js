import { THEMES, REGIONS } from './reference.js';
import { BENEFICIAIRES, FORCES_EXEMPLES, APPORTS_EXEMPLES } from './forces.js';
// Idées, auteurs, résultats et chiffres FICTIFS, pour montrer la page. Rien ici ne vient de la plateforme.

// Une ligne : titre, sujet (mot pour mot celui de la liste), auteur, type, pays, jours, j'aime, soutiens, statut, problème, solution, commentaires.
const EXEMPLES_IDEES = [
  ['Les amendes payées uniquement par mobile, avec reçu par SMS', 'Les amendes payées sans reçu', 'Awa D.', 'citoyen', 'Sénégal', 2, 319, 413, 'synthese', 'On paie en espèces, sans papier, et personne ne sait où va l’argent.', 'Un numéro unique de paiement. Le reçu arrive par SMS avec le lieu, l’heure et le motif.', ['Et pour ceux qui n’ont pas de téléphone ? Prévoir un guichet.', 'Le reçu doit marcher sans Internet.'],
    { objectif: 'Que chaque amende entre dans les caisses publiques.', acteurs: 'Police, trésor public, opérateurs de téléphonie, associations de chauffeurs.', outils: 'Goodways pour signaler, Africalive pour débattre.', chacun: 'Demander un reçu, toujours.' }],
  ['Publier en ligne la carte de chaque poste de contrôle', 'Le nombre et l’emplacement des postes de contrôle', 'Mairie (exemple)', 'municipalite', 'Côte d’Ivoire', 4, 204, 268, 'debat', 'Les voyageurs ne savent pas quels postes sont officiels.', 'Une carte publique, mise à jour chaque mois, avec un panneau numéroté à chaque poste.', ['Un numéro par poste, c’est simple et clair.']],
  ['Une caméra portée par chaque agent lors des contrôles routiers', 'Les rackets aux postes de contrôle routiers', 'Koffi A.', 'citoyen', 'Togo', 2, 187, 231, 'debat', 'C’est la parole du chauffeur contre celle de l’agent.', 'Une caméra allumée pendant tout le contrôle, et des images gardées trente jours.', ['Qui regarde les images ?', 'Cela protège aussi les agents honnêtes.'], null, true],
  ['Un numéro gratuit et anonyme pour signaler un racket', 'Les rackets aux postes de contrôle routiers', 'Fatou S.', 'diaspora', 'Mali', 3, 142, 176, 'debat', 'Les victimes ont peur de se plaindre.', 'Un numéro court, relié à Goodways, avec un suivi par code secret.', [], null, true],
  ['Un badge lisible avec un QR code pour chaque agent', 'Les rackets aux postes de contrôle routiers', 'Ibrahim T.', 'citoyen', 'Niger', 1, 96, 121, 'debat', 'On ne sait jamais à qui on a affaire.', 'Un badge visible. Le QR code confirme que l’agent est bien en service.', [], null, true],
  ['Afficher les prix officiels à l’entrée de chaque guichet', 'Les « frais de dossier » illégaux dans les administrations', 'Moussa K.', 'citoyen', 'Sénégal', 6, 210, 254, 'debat', 'Le prix d’un papier change selon la personne.', 'Un grand panneau avec les prix, les délais et un numéro de réclamation.', ['À faire dès demain, cela ne coûte rien.']],
  ['Le budget de la commune expliqué en une page', 'La transparence des comptes communaux', 'Association (exemple)', 'association', 'Sénégal', 1, 133, 159, 'debat', 'Le budget existe, mais personne ne le comprend.', 'Une page illustrée, affichée au marché et lue à la radio locale.', []],
  ['Choisir ensemble 10 % des dépenses de la commune', 'Le budget participatif', 'Mairie (exemple)', 'municipalite', 'Cameroun', 12, 244, 318, 'consulter', 'Les habitants découvrent les projets une fois finis.', 'Chaque quartier propose, tout le monde vote, la mairie publie le suivi.', ['Nous l’avons fait dans notre quartier, cela marche.']],
  ['Suivre son dossier administratif comme un colis', 'Le suivi de son dossier', 'Grace N.', 'citoyen', 'Cameroun', 5, 276, 331, 'synthese', 'On revient dix fois pour entendre « revenez demain ».', 'Un numéro de suivi, et un SMS à chaque étape.', ['Avec le nom du service responsable à chaque étape.']],
  ['Des juges de passage dans les villages, une fois par mois', 'L’éloignement des tribunaux', 'Université (exemple)', 'chercheur', 'RD Congo', 15, 88, 104, 'debat', 'Le tribunal est parfois à deux jours de route.', 'Des audiences foraines à dates fixes, annoncées à la radio.', []],
  ['Un stock de médicaments visible par tous', 'Les ruptures de stock de médicaments essentiels', 'Aminata B.', 'citoyen', 'Burkina Faso', 3, 198, 239, 'debat', 'On fait des kilomètres pour une pharmacie vide.', 'Chaque centre de santé publie son stock chaque semaine, par SMS.', ['Les infirmiers peuvent aider à le remplir.']],
  ['Des médecins de la diaspora en téléconsultation', 'L’accès aux soins en zone rurale', 'Dr S. (exemple)', 'diaspora', 'Sénégal', 7, 225, 301, 'synthese', 'Dans beaucoup de villages, il n’y a pas de spécialiste.', 'Deux heures par semaine offertes par des médecins installés à l’étranger.', ['Je suis volontaire.']],
  ['Réparer les forages en 48 heures', 'Les forages en panne', 'Adjoa M.', 'citoyen', 'Ghana', 2, 167, 203, 'debat', 'Un forage en panne, et les filles ne vont plus à l’école.', 'Former deux réparateurs par village et garder les pièces au chef-lieu.', []],
  ['Du solaire sur le toit de chaque école', 'L’énergie solaire décentralisée', 'Entreprise (exemple)', 'entreprise', 'Kenya', 4, 191, 226, 'debat', 'Pas de lumière le soir pour réviser.', 'Des panneaux loués à petit prix. Le surplus est vendu au quartier.', []],
  ['Des cours dans la langue de la maison les trois premières années', 'Les langues africaines à l’école', 'Université (exemple)', 'chercheur', 'Mali', 3, 154, 188, 'debat', 'L’enfant apprend à lire dans une langue qu’il ne parle pas.', 'Commencer dans la langue locale, puis ajouter le français.', ['Il faut d’abord des manuels.']],
  ['Un stage garanti à chaque jeune diplômé', 'L’adéquation entre formation et emploi', 'Yao P.', 'citoyen', 'Côte d’Ivoire', 4, 263, 296, 'debat', 'On demande de l’expérience à ceux qui n’ont jamais travaillé.', 'Six mois de stage payé, partagé entre l’État et l’entreprise.', ['Oui, mais avec un vrai contrat.']],
  ['Envoyer de l’argent entre tous les opérateurs, au même prix', 'L’interopérabilité du paiement mobile', 'Chinedu O.', 'citoyen', 'Nigeria', 6, 178, 214, 'debat', 'Changer d’opérateur coûte plus cher que le transfert.', 'Un tarif unique, fixé et publié par le régulateur.', []],
  ['Des tuteurs numériques dans chaque marché', 'L’inclusion numérique', 'Association (exemple)', 'association', 'Bénin', 14, 92, 117, 'debat', 'Les anciens restent à l’écart des services en ligne.', 'Des jeunes formés aident gratuitement, un jour par semaine.', []],
  ['La retraite pour les travailleurs de l’informel, dès une petite pièce par jour', 'L’absence de retraite pour les travailleurs de l’informel', 'Mariam C.', 'citoyen', 'Côte d’Ivoire', 5, 147, 182, 'debat', 'Vendeuses, maçons, chauffeurs : rien à la fin d’une vie de travail.', 'Une épargne par téléphone, complétée par l’État.', []],
  ['Une appli pour suivre les chantiers publics', 'Le suivi citoyen des chantiers', 'Samuel E.', 'citoyen', 'Nigeria', 5, 121, 149, 'debat', 'Des routes payées ne sont jamais finies.', 'Photo, budget et date de fin de chaque chantier, à vérifier par les habitants.', []],
  ['Rapporter ses plastiques, gagner du crédit téléphonique', 'La gestion des déchets plastiques', 'Nadia R.', 'citoyen', 'Sénégal', 3, 288, 342, 'africalive', 'Les caniveaux sont bouchés par les sachets.', 'Des points de collecte au marché : un kilo rapporté, du crédit offert.', ['Les écoles peuvent être des points de collecte.', 'Qui paie le crédit ? Les producteurs.']],
  ['Des chambres froides solaires près des champs', 'Les pertes après récolte', 'Coopérative (exemple)', 'association', 'Kenya', 1, 173, 219, 'debat', 'Une part de la récolte pourrit avant d’être vendue.', 'Des chambres froides partagées, gérées par les coopératives.', []],
  ['Un casque offert avec chaque permis moto', 'Les motos-taxis', 'Issouf Z.', 'citoyen', 'Burkina Faso', 2, 136, 151, 'debat', 'Trop d’accidents, trop peu de casques.', 'Un casque compris dans le prix du permis, et un gilet numéroté.', []],
  ['Publier tous les contrats miniers', 'La transparence des contrats miniers et pétroliers', 'Association (exemple)', 'association', 'RD Congo', 16, 201, 262, 'debat', 'Les habitants ne savent pas ce que la mine doit leur verser.', 'Un site public, avec un résumé dans les langues locales.', []],
  ['Un guichet unique pour créer son entreprise en un jour', 'La création d’entreprise', 'Thandi M.', 'citoyen', 'Afrique du Sud', 0, 164, 197, 'debat', 'Dix bureaux, dix files d’attente.', 'Une seule démarche en ligne, un seul paiement.', []],
  ['Voyager partout en Afrique avec sa carte d’identité', 'Les visas entre pays africains', 'Lindiwe K.', 'citoyen', 'Toute l’Afrique', 4, 342, 438, 'consulter', 'Il est parfois plus simple d’aller en Europe que chez le voisin.', 'Quatre-vingt-dix jours sans visa pour tout Africain, sur simple carte d’identité.', ['Et pour les afrodescendants ?', 'Commencer par les étudiants et les commerçants.']],
  ['Un seul document pour passer la frontière avec ses marchandises', 'La multiplicité des documents pour les marchandises', 'Entreprise (exemple)', 'entreprise', 'Ghana', 3, 118, 163, 'debat', 'Chaque pays demande ses propres papiers.', 'Un document unique, reconnu par tous les pays de la ZLECAf.', []],
  ['Des circuits de mémoire guidés par les habitants', 'Le tourisme de mémoire et des racines', 'Marcus J.', 'diaspora', 'États-Unis', 5, 157, 174, 'debat', 'On visite les lieux sans rencontrer ceux qui y vivent.', 'Des guides formés sur place et des nuits chez l’habitant.', ['Relier ces circuits à Humantech.']],
  ['Un passeport pour les afrodescendants', 'L’accès à la nationalité pour les afrodescendants', 'Joana L.', 'diaspora', 'Brésil', 5, 251, 289, 'debat', 'Beaucoup se sentent africains, sans pouvoir s’installer.', 'Un statut commun, accepté par plusieurs États volontaires.', ['Le Brésil est prêt.']],
  ['Un guichet d’accueil pour ceux qui reviennent', 'L’information avant le retour', 'Serge B.', 'diaspora', 'France', 6, 139, 168, 'debat', 'On rentre sans savoir par où commencer.', 'Une personne à qui parler avant, pendant et après le retour.', []],
  ['Comment passer les examens quand Internet est coupé ?', 'L’inclusion numérique', 'Moussa B.', 'citoyen', 'Tchad', 1, 58, 74, 'debat', 'Les candidats ne peuvent ni réviser ni s’inscrire.', '', []],
  ['Un label pour les créateurs qui élèvent l’Afrique', 'Des artistes et des influenceurs ambassadeurs de l’Afrique', 'Nadège T.', 'citoyen', 'Afrique centrale', 2, 164, 207, 'debat', 'On suit ceux qui font rire de nous, faute de connaître les autres.', 'Le public vote chaque mois pour dix créateurs. Ils portent le label pendant un an.', []],
  ['Une banque de photos libres, faite par des photographes africains', 'L’Afrique racontée par les autres', 'Kwame O.', 'citoyen', 'Afrique de l’Ouest', 3, 131, 188, 'debat', 'Les journaux prennent toujours les mêmes photos de misère.', 'Chaque pays offre cent photos de sa vie de tous les jours.', []],
  ['L’argent de la diaspora versé par étapes, photo à l’appui', 'Un argent débloqué étape par étape', 'Solange M.', 'diaspora', 'Cameroun', 1, 176, 221, 'debat', 'On envoie tout d’avance, et le chantier s’arrête aux fondations.', 'L’argent reste bloqué. Chaque étape est payée après une photo datée et la visite d’un voisin choisi ensemble.', ['Il faut aussi un écrit entre les deux.']],
].map(([titre, sujet, auteur, type, territoire, jours, aime, soutiens, statut, probleme, solution, commentaires, plus, concours], i) => ({
  // Pour la démonstration : un signalement de plus la cache.
  signalements: titre.startsWith('Des juges de passage') ? 5 : 0,
  id: 'ex' + (i + 1), titre, sujet, auteur, type, territoire, jours, aime, naime: Math.round(aime / 25), soutiens, statut, concours: !!concours,
  pour: FORCES_EXEMPLES[titre]?.pour || ['Tout le monde'], echelle: FORCES_EXEMPLES[titre]?.echelle || 'pays', origine: FORCES_EXEMPLES[titre]?.origine || '', appel: !solution,
  verifie: /exemple/.test(auteur) && ['municipalite', 'administration', 'gouvernement', 'organisation'].includes(type),
  reponses: { probleme, solution, ...(FORCES_EXEMPLES[titre] && (({ echelle, origine, pour, ...f }) => f)(FORCES_EXEMPLES[titre])), ...plus },
  commentaires: [...(APPORTS_EXEMPLES[titre] || []).map(([auteur, force, texte]) => ({ auteur, force, texte })), ...commentaires.map((texte, n) => ({ auteur: ['Salif', 'Ama', 'Kemi'][n], texte }))],
}));

// Résultats saisis dans l'administration. « participants » et « idees » vides : encore ouvert.
// regions : [participants, % favorables], dans l'ordre de REGIONS, puis les diasporas.
const EXEMPLES_RESULTATS = [
  { periode: 'Cette semaine', type: 'Concours', theme: 'police', question: 'Zéro racket sur nos routes', ouvert: true, suite: 'En cours' },
  { periode: 'Novembre', type: 'Consultation', theme: 'circulation', question: 'Supprimer les visas entre pays africains ?', participants: 3240, idees: 212, favorables: 84, regions: [[1240, 90], [560, 82], [620, 85], [380, 71], [240, 74], [200, 88]], suite: 'À consulter' },
  { periode: 'Semaine dernière', type: 'Concours', theme: 'environnement', question: 'Un quartier sans plastique', participants: 512, idees: 67, resultat: 'Du crédit contre des plastiques', suite: 'Présentée sur Africalive' },
  { periode: 'Octobre', type: 'Consultation', theme: 'police', question: 'Payer les amendes uniquement par mobile ?', participants: 2105, idees: 188, favorables: 71, regions: [[860, 78], [390, 74], [350, 68], [205, 55], [170, 58], [130, 67]], suite: 'À consulter' },
  { periode: 'Semaine 44', type: 'Concours', theme: 'police', question: 'Des documents officiels sans paiement informel', participants: 356, idees: 44, resultat: 'Délai affiché et suivi par SMS', suite: 'Présentée sur Africalive' },
  { periode: 'Septembre', type: 'Consultation', theme: 'education', question: 'Enseigner dans les langues africaines ?', participants: 1870, idees: 143, favorables: 66, regions: [[720, 73], [340, 61], [390, 70], [190, 57], [110, 48], [120, 60]], suite: 'Synthèse en cours' },
];

// Sujets proposés par des citoyens. jours : depuis la publication.
const EXEMPLES_SUJETS = [
  { titre: 'Les coupures d’Internet pendant les examens', theme: 'numerique', auteur: 'Moussa B.', pays: 'Tchad', jours: 2, aime: 64, naime: 5 },
  { titre: 'Des bourses pour apprendre un métier ancien', theme: 'education', auteur: 'Hawa S.', pays: 'Mali', jours: 5, aime: 38, naime: 4 },
  { titre: 'Un numéro gratuit pour les femmes au marché', theme: 'vie', auteur: 'Esther M.', pays: 'RD Congo', jours: 29, aime: 187, naime: 12 },
  { titre: 'Des gares routières sans intermédiaires', theme: 'transport', auteur: 'Koffi A.', pays: 'Togo', jours: 16, aime: 21, naime: 19 },
].map((s) => ({ ...s, enjeu: '', question: '', date: Date.now() - s.jours * 864e5 }));

const CONSULTATION = {
  question: 'Quelles valeurs africaines pour un développement durable ?', theme: 'citoyennete',
  choix: ['Solidarité', 'Respect des aînés', 'Goût du travail', 'Intégrité', 'Palabre et dialogue', 'Respect de la terre'],
};
const CONCOURS = { question: 'Zéro racket sur nos routes', theme: 'police', sujet: 'Les rackets aux postes de contrôle routiers' };

// Récompense 1 : les 3 meilleurs votes. Ils sont à l'honneur 3 jours après la clôture.
const GAGNANTS = {
  concours: {
    question: 'Un quartier sans plastique', cadeau: { lot: 'Une formation en ligne', sponsor: 'Fondation (exemple)' },
    podium: [
      { auteur: 'Nadia R.', pays: 'Sénégal', photo: '/ideaforces/images/portrait-1.svg', votes: 342, texte: 'Rapporter ses plastiques, gagner du crédit téléphonique' },
      { auteur: 'Boubacar D.', pays: 'Mali', photo: '/ideaforces/images/portrait-2.svg', votes: 297, texte: 'Des poubelles peintes par chaque école' },
      { auteur: 'Chipo M.', pays: 'Zimbabwe', photo: '/ideaforces/images/portrait-3.svg', votes: 241, texte: 'Des pavés en plastique recyclé' },
    ],
  },
  consultation: {
    question: 'Supprimer les visas entre pays africains ?',
    podium: [
      { auteur: 'Kwame A.', pays: 'Ghana', photo: '/ideaforces/images/portrait-4.svg', votes: 512, texte: 'Nos grands-parents voyageaient sans visa.' },
      { auteur: 'Salma H.', pays: 'Maroc', photo: '/ideaforces/images/portrait-5.svg', votes: 468, texte: 'Le commerce suivra les voyageurs.' },
      { auteur: 'Jean-Paul N.', pays: 'RD Congo', photo: '/ideaforces/images/portrait-6.svg', votes: 395, texte: 'On ne bâtit rien avec un voisin inconnu.' },
    ],
  },
};
// Récompense 2 : un sponsor s'associe au concours, à la consultation ou à un sujet de la liste.
const RECOMPENSES = [
  { id: 'r1', cible: 'concours', sponsor: 'Entreprise (exemple)', lot: 'Un ordinateur portable', etat: 'promis' },
  { id: 'r2', cible: 'La gestion des déchets plastiques', sponsor: 'Fondation (exemple)', lot: 'Une formation en ligne', etat: 'remis' },
];
// Avis déjà donnés à la consultation en cours : chacun peut les soutenir.
const EXEMPLES_AVIS = [
  { id: 'av1', auteur: 'Aïcha T.', pays: 'Niger', choix: 'Solidarité', texte: 'La tontine finance déjà nos projets.', votes: 184 },
  { id: 'av2', auteur: 'Tendai K.', pays: 'Zimbabwe', choix: 'Respect de la terre', texte: 'On n’hérite pas de la terre, on l’emprunte.', votes: 163 },
  { id: 'av3', auteur: 'Paul E.', pays: 'Cameroun', choix: 'Palabre et dialogue', texte: 'Sous l’arbre, chacun est écouté.', votes: 129 },
];

// Observatoire : titres de la maquette. Les valeurs arrivent avec la première édition.
// Réponses au baromètre, de 1 à 5, dans l'ordre de REGIONS, puis les diasporas.
const EXEMPLES_BAROMETRE = {
  appartenance: [[12, 25, 71, 148, 164], [10, 21, 46, 70, 63], [13, 27, 55, 84, 71], [16, 26, 42, 45, 31], [14, 19, 25, 20, 12], [3, 8, 21, 51, 71]],
  confiance: [[24, 55, 128, 139, 74], [19, 38, 72, 53, 28], [21, 43, 84, 68, 34], [22, 37, 51, 34, 16], [11, 20, 30, 20, 9], [8, 20, 47, 51, 28]],
  zlecaf: [[96, 118, 104, 68, 34], [62, 61, 48, 27, 12], [51, 64, 66, 45, 24], [33, 39, 43, 29, 16], [22, 25, 22, 14, 7], [24, 34, 42, 33, 21]],
  accueil: [[24, 45, 84, 98, 61], [14, 25, 45, 48, 28], [16, 28, 52, 56, 34], [15, 25, 35, 27, 16], [12, 17, 22, 14, 7], [38, 58, 72, 48, 24]],
  nationalite: [[40, 62, 90, 72, 48], [24, 36, 46, 34, 20], [26, 40, 54, 41, 25], [20, 28, 34, 23, 13], [16, 19, 19, 12, 6], [58, 70, 58, 34, 20]],
  installation: [[44, 72, 94, 68, 34], [26, 40, 48, 30, 16], [24, 42, 58, 41, 21], [19, 29, 36, 23, 11], [14, 20, 21, 12, 5], [52, 74, 62, 35, 17]],
};
// Exemple : les réponses d'une région, réparties entre ses pays (la somme reste exacte).
function partDuPays(region, nombre, rang) {
  return region.map((total, note) => {
    const poids = Array.from({ length: nombre }, (_, i) => 1 + (i * 7 + 3) % 5 + (i + note * 2) % 3), somme = poids.reduce((a, b) => a + b, 0);
    const jusque = (n) => Math.round(poids.slice(0, n).reduce((a, b) => a + b, 0) / somme * total);
    return jusque(rang + 1) - jusque(rang);
  });
}
const EXEMPLES_NOTES = [
  { type: 'Alerte', image: 'note-alerte', titre: 'Fermeture soudaine d’une frontière aux produits vivriers', pour: 'États concernés' },
  { type: 'Note', image: 'note-frontiere', titre: 'Lever les visas entre pays africains : les étapes possibles', pour: 'Union africaine' },
  { type: 'Note', image: 'note-diplome', titre: 'Reconnaître les diplômes des diasporas qui reviennent', pour: 'États' },
];

// Compte de démonstration.
const COMPTE_EXEMPLE = { prenom: 'Evan', nom: 'Bado', photoUrl: "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 96 96'%3E%3Crect width='96' height='96' fill='%23E9B25E'/%3E%3Cpath d='M14 96c0-24 14-34 34-34s34 10 34 34z' fill='%232A6B6B'/%3E%3Cpath d='M40 52h16v14q-8 7-16 0z' fill='%235A2C16'/%3E%3Ccircle cx='48' cy='40' r='17' fill='%236B3A1E'/%3E%3Cpath d='M30 38c-2-18 8-24 18-24s20 6 18 24c-4-10-10-12-18-12s-14 2-18 12z' fill='%238F3E14'/%3E%3C/svg%3E" };

// Notes des usagers FICTIVES, pour montrer la page : [nombre d'avis, total des notes de 1 à 5].
function appreciationExemple(pays, dimension) {
  let g = 11;
  for (const c of pays + dimension) g = (g * 31 + c.charCodeAt(0)) >>> 0;
  const nombre = 6 + g % 170;
  return [nombre, Math.round(nombre * (2.1 + (g >>> 8) % 22 / 10))];
}
// Contributions fictives aux études.
const EXEMPLES_CONTRIBUTIONS = [
  { etude: 'Revenir s’installer : obstacles et attentes', genre: 'Témoignage', auteur: 'Serge B.', pays: 'France', texte: 'J’ai mis onze mois à ouvrir mon atelier, dont sept pour un seul papier.' },
  { etude: 'Les barrières non tarifaires vues par les PME', genre: 'Chiffre', auteur: 'Aïssatou N.', pays: 'Guinée', texte: 'Quatre arrêts et deux jours d’attente pour un camion de fruits.' },
  { etude: 'Visas et frontières : les protocoles et leur application', genre: 'Témoignage', auteur: 'Kemi O.', pays: 'Nigeria', texte: 'Le passeport suffisait sur le papier. Au poste, on m’a demandé un visa.' },
];

// L'agent de la DÉMONSTRATION : il compare les mots du texte aux 420 défis. En ligne, un vrai agent IA répond (POST /idees/preparer).
function preparerExemple(texte) {
  const simple = (t) => t.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '').replace(/’/g, '\'');
  const vides = new Set('avec dans pour nous vous leur leurs elle elles cette sont plus sans tout tous toute toutes faut propose proposer faire comme mais chez entre afrique africain africaine africains pays quand parce chaque aussi etre avoir beaucoup souvent gens peut peuvent notre votre quelle quel comment meme encore trop bien'.split(' '));
  const mots = (t) => [...new Set(simple(t).split(/[^a-z0-9]+/).filter((m) => m.length > 3 && !vides.has(m)).map((m) => m.slice(0, 6)))];
  const fiches = SUJETS.map((s) => ({ s, titre: mots(s.titre), reste: mots([s.enjeu, s.question, THEMES.find((t) => t.id === s.theme)?.nom].join(' ')) }));
  const rare = (m) => Math.log(fiches.length / (1 + fiches.filter((f) => f.titre.includes(m) || f.reste.includes(m)).length));
  const notes = fiches.map(({ s, titre, reste }) => ({ s, note: mots(texte).reduce((n, m) => n + (titre.includes(m) ? 2 * rare(m) : reste.includes(m) ? rare(m) : 0), 0) / Math.sqrt(titre.length + 4) })).sort((a, b) => b.note - a.note);
  const dit = ' ' + simple(texte).replace(/[^a-z0-9]+/g, ' ') + ' ', cite = (nom) => dit.includes(' ' + simple(nom).replace(/[^a-z0-9]+/g, ' ').trim() + ' ');
  const lieux = [...PAYS, ...TERRITOIRES_LARGES].filter(cite).sort((a, b) => b.length - a.length);
  const phrases = (texte.match(/[^.!?\n]+[.!?]*/g) || []).map((p) => p.trim()).filter(Boolean);
  const agit = (p) => /propos|il faut|il faudrait|on peut|on pourrait|je veux|je voudrais|solution|creer|installer|mettre en place/.test(simple(p));
  const solution = phrases.filter(agit), probleme = phrases.filter((p) => !agit(p)), une = (solution[0] || phrases[0] || '').replace(/[.]+$/, '');
  return {
    autres: notes.slice(1, 3).filter((n) => n.note > 1).map((n) => n.s.titre),
    theme: notes[0].note > 1.2 ? notes[0].s.theme : '', sujet: notes[0].note > 1.2 ? notes[0].s.titre : '', territoire: lieux[0] || '',
    titre: une.length <= 140 ? une : une.slice(0, 140).replace(/\s+\S*$/, ''), probleme: probleme.join(' '), solution: solution.join(' '), appel: solution.length === 0,
    pour: BENEFICIAIRES.filter((b) => mots(b).some((m) => mots(texte).includes(m))),
  };
}

export { EXEMPLES_IDEES, EXEMPLES_RESULTATS, EXEMPLES_SUJETS, CONSULTATION, CONCOURS, GAGNANTS, RECOMPENSES, EXEMPLES_AVIS, EXEMPLES_BAROMETRE, partDuPays, EXEMPLES_NOTES, COMPTE_EXEMPLE, appreciationExemple, EXEMPLES_CONTRIBUTIONS, preparerExemple };
