import { ETAT, COMMUNS, SERVICES } from './services.js';

// Relecture : ce que les membres proposent attend ici la décision d'un administrateur.
const SORTES_RELECTURE = { dico: ['Mot', 'livre'], depots: ['Ressource', 'apprendre'], voix: ['Voix', 'micro'], alliances: ['Alliance', 'alliances'], mots: ['Langue commune', 'academie'] };
const enRelecture = () => [
  ...COMMUNS.aRelire,
  ...(SERVICES.mode === 'api' ? [] : Object.keys(SORTES_RELECTURE).flatMap((sorte) => ETAT[sorte].filter((x) => !x.statut || x.statut === 'attente').map((x) => ({ ...x, sorte })))),
];

export { SORTES_RELECTURE, enRelecture };
