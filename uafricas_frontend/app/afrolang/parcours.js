import { ETAT } from './services.js';

// Mes cinq minutes : écouter, répéter, jouer, parler. Une langue à la fois, sans série à ne pas casser.
const aujourdhui = () => new Date().toISOString().slice(0, 10);
const PAS = [['ecouter', 'Écouter'], ['micro', 'Répéter'], ['jouer', 'Jouer'], ['bulles', 'Parler']];
const avancee = () => (ETAT.parcours?.jour === aujourdhui() && ETAT.parcours.code === ETAT.maLangue ? ETAT.parcours.n : 0);

export { aujourdhui, PAS, avancee };
