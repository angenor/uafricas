import { MOIS } from './reference.js';
import { PAYS } from './pays.js';
import { MONDE } from './visas.js';

// Petits blocs réutilisés dans plusieurs pages : icônes, photos, cartes de pays, climat, formulaires.

const ICONES = {
  retour: 'M19 12H5M11 6l-6 6 6 6',
  suite: 'M5 12h14M13 6l6 6-6 6',
  bas: 'M6 9l6 6 6-6',
  monde: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18',
  cloche: 'M6 17V11a6 6 0 0 1 12 0v6l1.5 2h-15zM10 21.5h4',
  aide: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM9.5 9.5a2.5 2.5 0 1 1 3.500 2.300c-.7.300-1 .8-1 1.700M12 16.500v.1',
  chercher: 'M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM16 16l5 5',
  lieu: 'M12 21s7-6.500 7-12A7 7 0 0 0 5 9c0 5.500 7 12 7 12zM12 11.500a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5z',
  avion: 'M21 3L3 10.500l7 3.500 3.500 7zM10 14l4-4',
  temps: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7v5l3.500 2',
  coeur: 'M12 20s-8-4.500-8-10.500A4.500 4.500 0 0 1 12 7a4.500 4.500 0 0 1 8 2.500C20 15.500 12 20 12 20z',
  coche: 'M5 12.500l4.500 4.500L19 7.500',
  croix: 'M6 6l12 12M18 6L6 18',
  partager: 'M18 8a3 3 0 1 0-3-3M6 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM18 22a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM8.600 13.500l6.800 4M15.400 6.500l-6.800 4',
  etoile: 'M12 3l2.700 5.800 6.300.800-4.600 4.300 1.200 6.200L12 17l-5.600 3.100 1.200-6.200L3 9.600l6.300-.8z',
  dehors: 'M9 5H5v14h14v-4M13 4h7v7M20 4l-9 9',
  plus: 'M12 5v14M5 12h14',
  moins: 'M5 12h14',
  plume: 'M20 4c-7 .5-12 5-13.500 12.500L5 20M20 4c0 7-5 11.500-13.500 12.500M11 12l4 .5',
  comparer: 'M8 4v16M16 4v16M3 8l5-4 5 4M11 16l5 4 5-4',
  de: 'M5 5h14v14H5zM9 9v.1M15 15v.1M15 9v.1M9 15v.1M12 12v.1',
  tampon: 'M9 4h6v4l-1.500 2v4h-3v-4L9 8zM5 14h14v4H5zM7 21h10',
  imprimer: 'M7 9V3h10v6M7 18H4v-9h16v9h-3M7 14h10v7H7z',
  photo: 'M4 8h4l1.500-3h5L16 8h4v11H4zM12 16.500a3.500 3.500 0 1 0 0-7 3.500 3.500 0 0 0 0 7z',
  valise: 'M4 8h16v12H4zM9 8V5h6v3M8 8v12M16 8v12',
  calendrier: 'M4 6h16v14H4zM4 10h16M8 3v4M16 3v4',
  soleil: 'M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM12 2v2M12 20v2M2 12h2M20 12h2M5 5l1.500 1.500M17.500 17.500L19 19M19 5l-1.500 1.500M6.500 17.500L5 19',
  alerte: 'M12 4l9 16H3zM12 10v4M12 17v.1',
  jeu: 'M7 8h10a5 5 0 0 1 5 5c0 3-1.500 5-3.500 5-2 0-2.500-2.500-4-2.500h-5C8 15.500 7.500 18 5.500 18 3.500 18 2 16 2 13a5 5 0 0 1 5-5zM8 11v3M6.500 12.500h3M16 11.500v.1M18 13.500v.1',
};

Object.assign(ICONES, {
  pouce: 'M7 11v9H3v-9zM7 11l4-8c2 0 3 1.2 2.6 3L13 9h6.5c1.2 0 2 1 1.7 2.2l-1.8 7c-.2 1-1 1.800-2.200 1.800H7',
  non: 'M17 13V4h4v9zM17 13l-4 8c-2 0-3-1.200-2.600-3l.6-3H4.500c-1.200 0-2-1-1.700-2.200l1.800-7C4.800 4.800 5.600 4 6.800 4H17',
  message: 'M4 5h16v11H9l-5 4V5z',
  telephone: 'M6 3h4l2 5-2.500 1.500a11 11 0 0 0 5 5L16 12l5 2v4c0 1.500-1 3-3 3C10 21 3 14 3 6c0-2 1.500-3 3-3z',
  lettre: 'M3 6h18v13H3zM3 7l9 7 9-7',
  lien: 'M10 14a4 4 0 0 0 6 0l3-3a4 4 0 0 0-6-6l-1 1M14 10a4 4 0 0 0-6 0l-3 3a4 4 0 0 0 6 6l1-1',
});

const accorder = (n, mot, pluriel = mot + 's') => `${n} ${n > 1 ? pluriel : mot}`;
const simplifier = (t) => (t || '').toLowerCase().normalize('NFD').replace(/[̀-ͯ]/g, '').replace(/[’-]/g, ' ').trim();
const nomPays = (c) => PAYS[c]?.nom || MONDE[c]?.nom || '';
const trierPays = (codes) => [...codes].sort((a, b) => nomPays(a).localeCompare(nomPays(b), 'fr'));
// Les petits mots devant un pays : au Bénin, en Égypte, aux Comores, à Maurice.
const SANS_ARTICLE = ['dj', 'mg', 'mu', 'st'], PLURIELS = ['km', 'sc'], FEMININS = ['cf', 'ci', 'gm', 'gn', 'gq', 'gw', 'ly', 'mr', 'na', 'cd', 'sl', 'so', 'tz', 'tn', 'zm'], ELISION = ['za', 'dz', 'ao', 'eg', 'er', 'et', 'ug', 'sz'];
const auPays = (c) => (SANS_ARTICLE.includes(c) ? 'à ' : PLURIELS.includes(c) ? 'aux ' : FEMININS.includes(c) || ELISION.includes(c) ? 'en ' : 'au ') + nomPays(c);
const duPays = (c) => (SANS_ARTICLE.includes(c) ? 'de ' : PLURIELS.includes(c) ? 'des ' : FEMININS.includes(c) ? 'de la ' : ELISION.includes(c) ? 'de l’' : 'du ') + nomPays(c);
const lePays = (c) => (SANS_ARTICLE.includes(c) ? '' : PLURIELS.includes(c) ? 'les ' : FEMININS.includes(c) ? 'la ' : ELISION.includes(c) ? 'l’' : 'le ') + nomPays(c);

// Une photo de la plateforme porte un nom court ; une photo ajoutée par un contributeur est une adresse complète.
let baseMedias = '';
const reglerBaseMedias = (base) => { baseMedias = base || ''; };
const adressePhoto = (nom, petite) => (!nom ? '' : nom.startsWith('/uploads/') ? baseMedias + nom : /^(data:|https?:|\/)/.test(nom) ? nom : `/afripulse/images/photos/${petite ? 'mini-' : ''}${nom}.webp`);

// --- Le climat : [température maximale, pluie en mm, jours de pluie] pour chaque mois ---
const METEOS = {
  beau: { id: 'beau', nom: 'Beau temps', couleur: '#1E8A1E' },
  averses: { id: 'averses', nom: 'Quelques pluies', couleur: '#93C456' },
  frais: { id: 'frais', nom: 'Frais', couleur: '#8FB8E8' },
  chaud: { id: 'chaud', nom: 'Très chaud', couleur: '#FF8746' },
  pluie: { id: 'pluie', nom: 'Saison des pluies', couleur: '#2B2D6E' },
};
const meteoDe = (c, mois) => { const [t, , j] = PAYS[c].climat[mois]; return j >= 10 ? METEOS.pluie : t >= 37 ? METEOS.chaud : t < 20 ? METEOS.frais : j <= 4 ? METEOS.beau : METEOS.averses; };
// Les bons mois, écrits comme on les dit : « novembre à mai ».
const beauxMois = (c) => {
  let bons = MOIS.map((_, m) => ['beau'].includes(meteoDe(c, m).id));
  if (!bons.some(Boolean)) bons = MOIS.map((_, m) => meteoDe(c, m).id === 'averses');
  if (!bons.some(Boolean)) { const min = Math.min(...PAYS[c].climat.map((x) => x[2])); bons = PAYS[c].climat.map((x) => x[2] === min); }
  if (bons.every(Boolean)) return 'Toute l’année';
  const suites = [];
  for (let m = 0; m < 12; m += 1) if (bons[m] && !bons[(m + 11) % 12]) { let n = m; while (bons[(n + 1) % 12]) n += 1; suites.push(n === m ? MOIS[m] : `${MOIS[m]} à ${MOIS[n % 12].toLowerCase()}`); }
  return suites.slice(0, 2).map((t, i) => (i ? t.toLowerCase() : t)).join(', ');
};


// Les icônes illustrées (donnees/illustrations.js), en couleurs.


// Une photo, ou à défaut la silhouette du pays. Le crédit s'affiche au survol et se lit toujours.

// Le régime d'entrée : une pastille de couleur, partout la même.

// Les douze mois d'un pays : la hauteur dit la pluie, la couleur dit s'il fait bon voyager.

// Le choix d'un pays : on tape quelques lettres, la liste se réduit.

// Cinq étoiles, à lire ou à choisir.

// La coche verte : l'équipe a contrôlé cette activité.

// La silhouette du pays, remplie par son drapeau.

// Un tampon de passeport, dessiné à partir de la silhouette du pays. Encre et angle changent avec le pays.

export { reglerBaseMedias, ICONES, accorder, simplifier, nomPays, trierPays, SANS_ARTICLE, auPays, duPays, lePays, adressePhoto, METEOS, meteoDe, beauxMois };
