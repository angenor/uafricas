// Contenus éditoriaux d'AfroLang. Les mots et phrases sont à faire valider, puis enregistrer, par des locuteurs.
// PHRASES : code de langue -> { prononcer (facultatif), bonjour, merci, bienvenue, nom (« Je m'appelle… ») }
const PHRASES = {
  wol: { bonjour: 'Nanga def ?', sens: 'Comment vas-tu ?', merci: 'Jërëjëf', bienvenue: 'Dalal ak jàmm', nom: 'Maa ngi tudd…' },
  bam: { bonjour: 'I ni sɔgɔma', sens: 'Bonjour, le matin', merci: 'I ni ce', bienvenue: 'I bisimila', nom: 'N tɔgɔ ye…' },
  fuc: { bonjour: 'Jam waali ?', sens: 'As-tu passé la nuit en paix ?', merci: 'Jaaraama', bienvenue: 'Bisimilla' },
  mos: { bonjour: 'Ne y yibeoogo', sens: 'Bonjour, le matin', merci: 'Barka', bienvenue: 'Ne y waoongo', nom: 'Mam yʋʋr la…' },
  swh: { bonjour: 'Habari za asubuhi ?', sens: 'Quelles nouvelles ce matin ?', merci: 'Asante', bienvenue: 'Karibu', nom: 'Jina langu ni…' },
  yor: { bonjour: 'Ẹ káàárọ̀', sens: 'Bonjour, le matin', merci: 'Ẹ ṣé', bienvenue: 'Ẹ káàbọ̀', nom: 'Orúkọ mi ni…' },
  lin: { bonjour: 'Mbote', sens: 'Bonjour', merci: 'Matondo', bienvenue: 'Boyei malamu', nom: 'Nkombo na ngai…' },
  amh: { bonjour: 'ሰላም', dit: 'selam', sens: 'Paix, bonjour', merci: 'አመሰግናለሁ', bienvenue: 'እንኳን ደህና መጡ' },
  kng: { bonjour: 'Mbote', sens: 'Bonjour', merci: 'Matondo', bienvenue: 'Tukutukidila' },
  hat: { bonjour: 'Kijan ou ye ?', sens: 'Comment vas-tu ?', merci: 'Mèsi', bienvenue: 'Byenvini', nom: 'Mwen rele…' },
  hau: { bonjour: 'Sannu', sens: 'Bonjour', merci: 'Na gode', bienvenue: 'Barka da zuwa', nom: 'Sunana…' },
  zul: { bonjour: 'Sawubona', sens: 'Je te vois, bonjour', merci: 'Ngiyabonga', bienvenue: 'Siyakwamukela', nom: 'Igama lami ngu…' },
  ibo: { bonjour: 'Ụtụtụ ọma', sens: 'Bon matin', merci: 'Daalụ', bienvenue: 'Nnọọ', nom: 'Aha m bụ…' },
  plt: { bonjour: 'Manao ahoana', sens: 'Comment vas-tu ?', merci: 'Misaotra', bienvenue: 'Tonga soa' },
  kin: { bonjour: 'Muraho', sens: 'Bonjour, après une absence', merci: 'Murakoze', bienvenue: 'Murakaza neza', nom: 'Nitwa…' },
  som: { bonjour: 'Iska warran ?', sens: 'Donne de tes nouvelles', merci: 'Mahadsanid', bienvenue: 'Soo dhowow', nom: 'Magacaygu waa…' },
  kab: { bonjour: 'Azul', sens: 'Bonjour', merci: 'Tanemmirt', bienvenue: 'Ansuf', nom: 'Isem-iw…' },
  jam: { bonjour: 'Wah gwaan ?', sens: 'Quoi de neuf ?', merci: 'Tanks', nom: 'Mi name…' },
  pap: { bonjour: 'Bon dia', sens: 'Bonjour', merci: 'Danki', bienvenue: 'Bon bini', nom: 'Mi nòmber ta…' },
  srn: { bonjour: 'Fa waka ?', sens: 'Comment ça marche ?', merci: 'Grantangi' },
  cab: { bonjour: 'Buiti binafi', sens: 'Bonjour, le matin', merci: 'Seremein' },
  crs: { bonjour: 'Bonzour', sens: 'Bonjour', merci: 'Mersi', bienvenue: 'Byenveni' },
  kea: { bonjour: 'Bon dia', sens: 'Bonjour', merci: 'Obrigadu' },
  sna: { bonjour: 'Mangwanani', sens: 'Bonjour, le matin', merci: 'Maita basa', nom: 'Zita rangu ndi…' },
};
const USAGES = [['bonjour', 'Saluer'], ['merci', 'Remercier'], ['bienvenue', 'Accueillir'], ['nom', 'Dire son nom']];

// Académie : les treize langues de départ de Crezbafuli, données par AfricanS. « parente » signale des formes proches.
const SOURCES = [['swh', 'Swahili'], ['bam', 'Bambara'], ['arb', 'Arabe'], ['ful', 'Fulfulde'], ['plt', 'Malgache'], ['zul', 'Zoulou'], ['amh', 'Amharique'], ['hau', 'Haoussa'], ['yor', 'Yoruba'], ['ibo', 'Igbo'], ['lin', 'Lingala'], ['wol', 'Wolof'], ['hat', 'Créole haïtien']];
const NOTIONS = [
  { id: 'paix', nom: 'Paix', mots: ['amani', 'hɛrɛ', 'سلام|salām', 'jam', 'fiadanana', 'ukuthula', 'ሰላም|selam', 'lafiya', 'àlàáfíà', 'udo', 'kimia', 'jàmm', 'lapè'], parentes: [['arb', 'amh'], ['ful', 'wol'], ['hau', 'yor']] },
  { id: 'eau', nom: 'Eau', mots: ['maji', 'ji', 'ماء|māʼ', 'ndiyam', 'rano', 'amanzi', 'ውሃ|wəha', 'ruwa', 'omi', 'mmiri', 'mai', 'ndox', 'dlo'], parentes: [['swh', 'lin', 'zul']] },
  { id: 'maison', nom: 'Maison', mots: ['nyumba', 'so', 'بيت|bayt', 'suudu', 'trano', 'indlu', 'ቤት|bet', 'gida', 'ilé', 'ụlọ', 'ndako', 'kër', 'kay'], parentes: [['arb', 'amh'], ['swh', 'zul', 'lin']] },
  { id: 'main', nom: 'Main', mots: ['mkono', 'bolo', 'يد|yad', 'jungo', 'tanana', 'isandla', 'እጅ|əj', 'hannu', 'ọwọ́', 'aka', 'lobɔkɔ', 'loxo', 'men'], parentes: [['arb', 'amh']] },
  { id: 'merci', nom: 'Merci', mots: ['asante', 'i ni ce', 'شكرا|shukran', 'jaaraama', 'misaotra', 'ngiyabonga', 'አመሰግናለሁ|ameseginalehu', 'na gode', 'ẹ ṣé', 'daalụ', 'matondo', 'jërëjëf', 'mèsi'], parentes: [] },
];

// Salles d'exemple. Les personnes et les horaires sont fictifs.
const TYPES = {
  cours: { nom: 'Leçon', noms: 'Leçons', icone: 'apprendre', dit: 'Pour adultes ou enfants', duree: 45 },
  causerie: { nom: 'Causerie', noms: 'Causeries', icone: 'rencontrer', dit: '20 minutes pour parler', duree: 20 },
  atelier: { nom: 'Atelier', noms: 'Ateliers', icone: 'atelier', dit: 'Conversation ou écriture, en petit groupe', duree: 60 },
  pratique: { nom: 'Groupe de pratique', noms: 'Groupes de pratique', icone: 'cercle', dit: 'Des locuteurs d’une ville ou d’une diaspora', duree: 60 },
};
// Les anciennes salles « nid » deviennent des leçons.
Object.defineProperty(TYPES, 'nid', { value: TYPES.cours, enumerable: false });
const SALLES = [
  { id: 's1', code: 'wol', type: 'causerie', titre: 'Saluer et prendre des nouvelles', guide: 'sadio', dans: 0, pris: 4, places: 6, niveau: 'Premiers mots' },
  { id: 's2', code: 'hat', type: 'cours', pour: 'enfants', titre: 'Ti kont, ti chante', guide: 'papa', dans: 25, pris: 5, places: 8, niveau: 'Familles' },
  { id: 's3', code: 'mos', type: 'cours', titre: 'Au marché : acheter, compter, négocier', guide: 'awa', dans: 70, pris: 11, places: 20, niveau: 'Débutants' },
  { id: 's4', code: 'bam', type: 'causerie', titre: 'Raconter sa journée', guide: 'mariam', dans: 190, pris: 2, places: 6, niveau: 'Je me débrouille' },
  { id: 's5', code: 'yor', type: 'pratique', titre: 'Yoruba de Salvador et de Lagos', guide: 'ines', dans: 1500, pris: 9, places: 15, niveau: 'Tous niveaux' },
  { id: 's6', code: 'wol', type: 'cours', titre: 'Écrire le wolof', guide: 'sadio', dans: 1620, pris: 7, places: 20, niveau: 'Débutants', prive: true },
  { id: 's8', code: 'luq', type: 'cours', titre: 'Chanter et saluer en lucumí', guide: 'ines', dans: 0, pris: 312, places: 2000, niveau: 'Tous niveaux' },
  { id: 's7', code: 'swh', type: 'causerie', titre: 'Parler de son quartier', guide: 'kofi', dans: 2940, pris: 1, places: 6, niveau: 'Premiers mots' },
];
const CARTES = ['Salue une personne de la salle par son nom.', 'Dis ce que tu as mangé ce matin.', 'Demande des nouvelles de la famille.', 'Compte jusqu’à cinq avec les doigts.', 'Apprends un mot à toute la salle.', 'Remercie, puis passe la parole.'];
const MEMBRES = {
  moi: { nom: 'Vous', ville: 'Montréal', p: '#6B3B22', c: '#2A251E', f: 'boule', h: '#187A18', b: '#FFC24B' },
  awa: { nom: 'Awa D.', ville: 'Bobo-Dioulasso', p: '#5A2E1A', c: '#B3261E', f: 'foulard', h: '#FFC24B', b: '#CFE8E4' },
  kofi: { nom: 'Kofi A.', ville: 'Kumasi', p: '#4A2615', c: '#2A251E', f: 'ras', h: '#2B2D6E', b: '#FFD98F' },
  mariam: { nom: 'Mariam T.', ville: 'Bamako', p: '#7A4527', c: '#2B2D6E', f: 'foulard', h: '#A74916', b: '#F3D3BF' },
  sadio: { nom: 'Sadio N.', ville: 'Dakar', p: '#4E2A18', c: '#FFF1D6', f: 'bonnet', h: '#FFF1D6', b: '#187A18' },
  ines: { nom: 'Inès B.', ville: 'Salvador de Bahia', p: '#8A5230', c: '#2A251E', f: 'boule', h: '#B3261E', b: '#E4EEDC' },
  afrolang: { nom: 'AfroLang', ville: 'Salle ouverte à tous', logo: true },
  papa: { nom: 'Tonton Élie', ville: 'Port-au-Prince', p: '#5A2E1A', c: '#E9E4DA', f: 'ras', h: '#2B2D6E', b: '#E3D3B6' },
};

// Descriptions reprises des salles actuelles d'AfricanS. Les autres sont à reprendre lors de l'import.
const DESCRIPTIONS = { lou: 'Créole à base française de Louisiane, marqué par les apports gbe et ouest-africains.', gul: 'Créole anglais des îles de la côte sud-est des États-Unis, héritier des langues de Sierra Leone et de Sénégambie.', luq: 'Parler rituel yorùbá conservé à Cuba dans la pratique de la Santería (Regla de Ocha).', pln: 'Créole espagnol de Colombie, premier village libre d’Amérique, au substrat kikongo affirmé.', jam: 'Créole jamaïcain (Patwa) porté par un fort substrat akan (Ghana) et igbo (Nigeria).', hat: 'Langue créole née en Haïti du contact des langues gbe (Fon, Ewe) et kikongo avec le français.', trf: 'Créole de Trinité-et-Tobago nourri par les langues akan et yorùbá de la diaspora.', srm: 'Langue des Marrons Saamaka du Suriname, riche en racines gbe et kikongo.', srn: 'Créole anglais du Suriname structuré par les langues akan et gbe.', yor: 'Au Brésil, le yorùbá nagô est transmis comme langue liturgique par le Candomblé.' };
const GROUPES = { lou: 'Créoles afro-louisianais' };
// Chiffres lus sur la page publique d'AfroLang le 18 décembre 2026
const SUR_LE_SITE = [['Salles', 379], ['Cours privés', 7], ['Sessions en cours', 11], ['Participants', 8]];
// Titres du quiz : noms d'exemple
const TITRES = [{ titre: 'Champion', qui: 'kofi', dit: 'Le plus de points sur 90 jours' }, { titre: 'Légende locale', qui: 'awa', dit: 'Le plus de jours joués sur 90' }];
// Accompagnateurs bénévoles acceptés par les administrateurs (inscription par Afrodiapertise).
// verifie : identité vérifiée par l'équipe AfricanS. Exemples de démonstration.
const MENTORS = [
  { qui: 'sadio', langues: ['wol', 'srr'], dit: 'Conversation, deux soirs par semaine', verifie: true, depuis: 2024 },
  { qui: 'awa', langues: ['mos', 'dyu'], dit: 'Débutants et enfants', verifie: true, depuis: 2025 },
  { qui: 'mariam', langues: ['bam', 'wol'], dit: 'Prononciation et chansons', verifie: false, depuis: 2026 },
  { qui: 'papa', langues: ['hat'], dit: 'Contes et chansons', verifie: false, depuis: 2026 },
];
// Sujets de salles privées proposés par des membres (exemples de démonstration). Le serveur fournit les vrais.
const SUJETS_PRIVES = [{ id: 'sp1', type: 'atelier', titre: 'Cuisine de chez nous', qui: 'mariam', places: 8, inscrits: 3, quand: 'Ce soir, 20 h' }, { id: 'sp2', type: 'cours', titre: 'Contes du soir pour les enfants', qui: 'awa', places: 6, inscrits: 2, quand: 'Samedi, 17 h' }];
const IDEES_SUJETS = ['Cuisine de chez nous', 'Contes du soir', 'Devoirs des enfants', 'Chansons d’enfance', 'Proverbes', 'Préparer un voyage au pays'];
const IDEES_THEMES = ['Les salutations', 'La famille', 'Au marché', 'Les proverbes', 'Les chiffres', 'La cuisine'];
// Motifs de signalement : [id, nom, précision, icône].
const MOTIFS_SIGNAL = [
  ["injures","Injures","Insultes, menaces, moqueries","<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M4 5h16v11h-9l-5 4v-4H4zM12 8v3.5M12 13.5v.1\"/></svg>"],
  ["fraude","Arnaque","Argent, faux compte, vol d’identité","<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6zM14.4 9.6c-.3-.8-1.2-1.3-2.4-1.3-1.4 0-2.4.7-2.4 1.7 0 2.5 4.8 1.3 4.8 3.9 0 1-1 1.8-2.4 1.8-1.3 0-2.2-.6-2.5-1.5M12 6.8v1.5M12 15.7v1.5\"/></svg>"],
  ["haine","Haine","Racisme, mépris d’un peuple ou d’une langue","<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M12 20s-8-4.6-8-10.5A4.5 4.5 0 0 1 12 7a4.5 4.5 0 0 1 8 2.5C20 15.4 12 20 12 20zM12 7l-1.6 4 3.2 2-1.6 3.5\"/></svg>"],
  ["sexuel","Contenu sexuel","Images, propos ou avances","<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M3 3l18 18M10.6 6.1A9 9 0 0 1 21 12a14 14 0 0 1-2.3 3M6.6 6.6A14 14 0 0 0 3 12s3.5 6 9 6a9 9 0 0 0 4.4-1.1\"/></svg>"],
  ["danger","Personne en danger","Un enfant ou une personne fragile menacée","<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM5.6 5.6l3.6 3.6M14.8 14.8l3.6 3.6M18.4 5.6l-3.6 3.6M9.2 14.8l-3.6 3.6\"/></svg>"],
  ["faux","Fausse info","Rumeur, traduction faussée exprès","<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M5 4h11l3 3v13H5zM9.5 10.5l5 5M14.5 10.5l-5 5\"/></svg>"],
  ["spam","Spam","Publicité, liens, messages répétés","<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M3 10v4h4l6 4V6l-6 4zM17 9a4 4 0 0 1 0 6M19.5 6.5a8 8 0 0 1 0 11\"/></svg>"],
  ["autre","Autre chose","Explique en quelques mots","<svg viewBox=\"0 0 24 24\" aria-hidden=\"true\"><path d=\"M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.7.3-1 .8-1 1.7M12 16.5v.1\"/></svg>"],
];
const THEMES_GROUPES = [
  { nom: 'Tous les jours', i: 'soleil', c: '#E0962A', t: ['Les salutations', 'Se présenter', 'La famille', 'La maison', 'Au marché', 'Les chiffres', 'Les jours et les mois', 'L’heure', 'Le temps qu’il fait', 'Les couleurs', 'Le corps', 'Les vêtements'] },
  { nom: 'À table', i: 'calebasse', c: '#A74916', t: ['La cuisine', 'Les fruits', 'Les céréales', 'Les boissons', 'Une recette de grand-mère', 'Le repas en famille'] },
  { nom: 'Culture', i: 'tambour', c: '#7A3B8F', t: ['Les proverbes', 'Les contes', 'Les devinettes', 'Les chants', 'Les danses', 'Les instruments', 'Les fêtes', 'Le mariage', 'Les noms et leur sens', 'Les cousins à plaisanterie'] },
  { nom: 'Nature', i: 'feuille', c: '#187A18', t: ['Les animaux', 'Les plantes', 'Le fleuve et la mer', 'La brousse', 'Les saisons', 'Le ciel et les étoiles'] },
  { nom: 'Vivre ensemble', i: 'gens', c: '#2F6FB0', t: ['L’école', 'Les métiers', 'Le voyage', 'La santé', 'Le sport', 'La ville et le village', 'Le respect des anciens'] },
  { nom: 'Jeunes et monde', i: 'etoile', c: '#C2410C', t: ['La musique d’aujourd’hui', 'Les réseaux sociaux', 'Le téléphone', 'Le cinéma', 'L’amitié', 'Les rêves et projets', 'La diaspora'] }
];
// Modérateurs désignés par les administrateurs, par langue. Le serveur les fournit.
const MODERATEURS = { wol: ['sadio'], mos: ['awa'] };
// Inscription des accompagnateurs : passe par Afrodiapertise, le réseau d'experts d'AfricanS.
const INSCRIPTION_ACCOMPAGNATEUR = '/afrodiapertise/offrir';

// Parcours « Interroge tes aînés »
const QUESTIONS = [
  ['Un mot', 'Quel mot de ton enfance n’entend-on plus ?'], ['Un proverbe', 'Quel proverbe tes parents répétaient-ils ?'], ['Un métier', 'Comment appelle-t-on les outils de ce métier ?'],
  ['Un récit', 'Raconte le jour où tu as changé de village ou de ville.'], ['Un chant', 'Que chantait-on pour endormir les enfants ?'], ['La nature', 'Quels sont les noms des plantes et des animaux d’ici ?'],
];
const VERS = [
  ['codimoi', 'Codimoi', 'Proverbes, et alliances entre peuples'], ['librafrica', 'Librafrica', 'Dictionnaires, grammaires, études'], ['humantech', 'Humantech', 'Rencontrer un griot ou un ancien'],
  ['africamood', 'Africamood', 'Vidéos, télé et radio dans nos langues'], ['centres', 'Afroculture', 'Cours dans un centre culturel'], ['africalive', 'Africalive', 'Festival des langues et des alliances'],
];
const ADRESSES = { codimoi: '/codi-moi', librafrica: '/bibliotheque/numerique', humantech: '/bibliotheque/humaine', africamood: '/medias', centres: '/centres', africalive: '/evenements/liste' };

// Dictionnaires existants, vérifiés le 18 décembre 2026. Nombre de mots : catégorie de la langue sur le Wiktionnaire à cette date.
const DICTIONNAIRES = Object.fromEntries([['wol', 'wo', 'wolof', 1111], ['bam', 'bm', 'bambara', 2874], ['fuc', 'ff', 'peul', 786], ['mos', 'mos', 'moré', 339], ['swh', 'sw', 'swahili', 1786], ['yor', 'yo', 'yoruba', 364], ['lin', 'ln', 'lingala', 4358], ['amh', 'am', 'amharique', 318], ['kng', 'kg', 'kikongo', 68], ['hat', 'ht', 'créole haïtien', 2447], ['hau', 'ha', 'haoussa', 3256], ['zul', 'zu', 'zoulou', 668], ['ibo', 'ig', 'igbo', 14], ['plt', 'mg', 'malgache', 24432], ['kin', 'rw', 'kinyarwanda', 366], ['som', 'so', 'somali', 127], ['kab', 'kab', 'kabyle', 216], ['jam', 'jam', 'créole jamaïcain', 13], ['pap', 'pap', 'papiamento', 3441], ['srn', 'srn', 'sranan', 962], ['cab', 'cab', 'garifuna', 4], ['crs', 'crs', 'créole seychellois', 75], ['kea', 'kea', '', 0], ['sna', 'sn', 'shona', 24]].map(([c, g, w, n]) => [c, [...(n ? [['Wiktionnaire', 'https://fr.wiktionary.org/wiki/Cat%C3%A9gorie:' + encodeURIComponent(w), n.toLocaleString('fr-FR') + (n > 1 ? ' mots' : ' mot') + ', libre et collaboratif']] : []), ['Glosbe', 'https://glosbe.com/' + g + '/fr', 'Dictionnaire bilingue avec le français']]]));

export { PHRASES, USAGES, SOURCES, NOTIONS, TYPES, SALLES, CARTES, MEMBRES, DESCRIPTIONS, GROUPES, SUR_LE_SITE, TITRES, MENTORS, SUJETS_PRIVES, IDEES_SUJETS, IDEES_THEMES, MOTIFS_SIGNAL, THEMES_GROUPES, MODERATEURS, INSCRIPTION_ACCOMPAGNATEUR, QUESTIONS, VERS, ADRESSES, DICTIONNAIRES };
