import { FORMES } from './carte.js';

// La carte d'Afrique : en photos (accueil) ou en couleurs (visas, météo, mémoire, agenda).
// x, y d'un lieu : longitude et latitude passées en projection de Mercator, au cadre du dessin.

const PLAN = { x: 396, y: 349, l: 247, h: 217 };
const placer = (lat, lon) => ({ x: 2.80656 * lon + 474.8343, y: -2.78768 * Math.log(Math.tan(Math.PI / 4 + (lat * Math.PI) / 360)) * (180 / Math.PI) + 462.9022 });
// Trop petites pour être touchées : un rond les entoure.
const ILES = ['cv', 'st', 'km', 'mu', 'sc'];
const centrePays = (c) => { const [x, y, l, h] = FORMES[c].cadre; return { x: x + l / 2, y: y + h / 2 }; };

export { PLAN, placer, ILES, centrePays };
