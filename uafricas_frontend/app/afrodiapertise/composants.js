import { DOMAINES } from './reference.js';
import { PAYS_AFRIQUE } from './carte.js';

// Petits blocs réutilisés dans plusieurs pages : une icône au trait, le billet d'un besoin, la carte d'un expert.

const ICONES = {
  retour: 'M19 12H5M11 6l-6 6 6 6',
  suite: 'M5 12h14M13 6l6 6-6 6',
  bas: 'M6 9l6 6 6-6',
  direct: 'M3 6h12v12H3zM15 10.500l6-3.500v10l-6-3.500M7.500 9.500v5l4-2.500z',
  radio: 'M3 9h18v11H3zM6 9l11-5M8 17.500a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM14.500 12.500h3.500M14.500 16.500h3.500',
  annoncer: 'M4 10v4h3l8 4.500v-13L7 10zM7 14l1.500 6h3L10 15.500M18.500 9.500a4 4 0 0 1 0 5',
  pouce: 'M7 11v9H3v-9zM7 11l4-8c2 0 3 1.200 2.600 3L13 9h6.500c1.200 0 2 1 1.700 2.200l-1.800 7c-.2 1-1 1.800-2.200 1.800H7',
  photo: 'M4 8h4l1.500-3h5L16 8h4v11H4zM12 16.500a3.500 3.500 0 1 0 0-7 3.500 3.500 0 0 0 0 7z',
  pouls: 'M2 12h5l3-8 4 16 3-8h5',
  arbre: 'M12 22v-7M12 15a6 6 0 1 1 0-12 6 6 0 0 1 0 12zM12 15V8M12 12l3-3M12 13l-3-3',
  reglages: 'M4 7h9M19 7h1M4 17h1M11 17h9M16 4.500a2.500 2.500 0 1 0 0 5 2.500 2.500 0 0 0 0-5zM8 14.500a2.500 2.500 0 1 0 0 5 2.500 2.500 0 0 0 0-5z',
  liste: 'M4 5h6v6H4zM14 5h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z',
  monde: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18',
  cloche: 'M6 17V11a6 6 0 0 1 12 0v6l1.5 2h-15zM10 21.5h4',
  aide: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM9.5 9.5a2.500 2.500 0 1 1 3.500 2.300c-.7.300-1 .8-1 1.700M12 16.500v.1',
  chercher: 'M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM16 16l5 5',
  lieu: 'M12 21s7-6.500 7-12A7 7 0 0 0 5 9c0 5.500 7 12 7 12zM12 11.500a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5z',
  pont: 'M2 17c4-9 16-9 20 0M2 17h20M7 17v-4.500M12 17v-6.500M17 17v-4.500',
  temps: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7v5l3.500 2',
  ecran: 'M4 5h16v11H4zM9 20h6M12 16v4',
  avion: 'M21 3L3 10.500l7 3.500 3.500 7zM10 14l4-4',
  contrat: 'M6 3h9l4 4v14H6zM9 11h7M9 15h7',
  coeur: 'M12 20s-8-4.500-8-10.500A4.500 4.500 0 0 1 12 7a4.500 4.500 0 0 1 8 2.500C20 15.500 12 20 12 20z',
  coche: 'M5 12.500l4.500 4.500L19 7.500',
  croix: 'M6 6l12 12M18 6L6 18',
  partager: 'M18 8a3 3 0 1 0-3-3M6 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM18 22a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM8.600 13.500l6.800 4M15.400 6.500l-6.800 4',
  garder: 'M6 3h12v18l-6-4.500L6 21z',
  message: 'M4 5h16v11H9l-5 4V5z',
  etoile: 'M12 3l2.700 5.800 6.300.800-4.600 4.300 1.200 6.200L12 17l-5.600 3.100 1.200-6.200L3 9.600l6.300-.8z',
  dehors: 'M9 5H5v14h14v-4M13 4h7v7M20 4l-9 9',
  alerte: 'M12 4l9 16H3zM12 10v4M12 17v.1',
  cadeau: 'M4 11h16v9H4zM3 7h18v4H3zM12 7v13M12 7c-2-5-7-4-5 0M12 7c2-5 7-4 5 0',
  imprimer: 'M7 9V3h10v6M7 18H4v-9h16v9h-3M7 14h10v7H7z',
  plus: 'M12 5v14M5 12h14',
  lettre: 'M3 6h18v13H3zM3 7l9 7 9-7',
  personnes: 'M9 11a3.500 3.500 0 1 0 0-7 3.500 3.500 0 0 0 0 7zM2.500 20c0-4 3-6 6.500-6s6.500 2 6.500 6M16 4.500a3.500 3.500 0 0 1 0 6M18 14.500c2.200.800 3.500 2.700 3.500 5.500',
  billet_avion: 'M2.500 13l19-7-6.500 14-3.500-5.500zM11.500 14.500L21.500 6',
  hebergement: 'M4 11l8-7 8 7v9H4zM10 20v-5h4v5',
  frais_subsistance: 'M7 3v7a2.500 2.500 0 0 0 5 0V3M9.500 3v18M17.500 21V3c-2.500 1.500-3 5-3 9h3',
};

const trouver = (liste, id) => liste.find((x) => x.id === id) || { id: '', nom: '' };
// Le domaine d'une fiche ou d'une annonce, même s'il n'est pas dans la liste.
const domaineDe = (x) => (x.domaine === 'autre' ? { id: 'autre', nom: x.domaineAutre || 'Autre domaine' } : trouver(DOMAINES, x.domaine));
const accorder = (n, mot, pluriel = mot + 's') => `${n} ${n > 1 ? pluriel : mot}`;
const paysAfrique = (nom) => PAYS_AFRIQUE.find((p) => p.nom === nom);


// Une annonce ressemble à un billet de voyage : le contrat ou la durée à gauche, la destination à droite.

export { ICONES, trouver, domaineDe, accorder, paysAfrique };
