// La carte de perles : une perle par langue, à sa position connue. Aucune frontière n'est tracée : les langues dessinent le continent.
const COULEURS_FAMILLE = { 'Nigéro-congolaise': '#A74916', 'Afro-asiatique': '#FFC24B', 'Mandé': '#187A18', 'Nilotique': '#2B2D6E', 'Créole ou langue de contact': '#FF8746', 'Langue des signes': '#2A251E' };
const AUTRE_FAMILLE = '#655A4A';
const couleurFamille = (f) => COULEURS_FAMILLE[f] || AUTRE_FAMILLE;
const TEINTE_VIE = ['#DDD1BB', '#B3261E', '#FF8746', '#FFC24B', '#187A18'];

export { COULEURS_FAMILLE, AUTRE_FAMILLE, couleurFamille, TEINTE_VIE };
