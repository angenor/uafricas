import { PAYS_AFRIQUE, TRACE_SAHARA } from './carte.js';

// La carte interactive et les listes « une page à la fois ».

// Sur un grand écran, chaque page tient dans la fenêtre. Sur téléphone, la page défile normalement.
// Le serveur Nuxt lit ce fichier sans écran : il reçoit une réponse neutre.
const GRAND_ECRAN = typeof matchMedia === 'function' ? matchMedia('(min-width: 1024px) and (min-height: 560px)') : { matches: false };

// L'Afrique est une plaque en relief : un seul dégradé, du doré au chocolat.
const TRACE_AFRIQUE = PAYS_AFRIQUE.map((p) => p.trace).join('') + TRACE_SAHARA;
// Le reste du monde est dessiné en points : [fond, point, rayon].
const POINTS = { terre: ['#F6F0E3', '#DED2BB', 1], afro: ['#FBEBDF', '#CC6E38', 1.2], diaspora: ['#FDF4DF', '#E0A43C', 1.2] };

const VUE_MONDE = [70, 20, 950, 620], VUE_AFRIQUE = [490, 150, 400, 480];
// Garde les repères qui ne se touchent pas : les autres apparaissent quand on s'approche.
const espacer = (liste, ecart) => liste.reduce((gardes, p) => (gardes.some((g) => Math.hypot(g.x - p.x, g.y - p.y) < ecart) ? gardes : [...gardes, p]), []);


// Une liste qui remplit la place disponible, sans défiler : le reste est sur les pages suivantes.

// La fiche d’un pays : offres, congés, experts, Afripulse.

// Recherche par la carte : la carte à gauche, les résultats à droite.

export { GRAND_ECRAN, TRACE_AFRIQUE, POINTS, VUE_MONDE, espacer, VUE_AFRIQUE };
