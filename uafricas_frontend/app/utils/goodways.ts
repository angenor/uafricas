/**
 * Goodways (`Bouillons/goodways-v1`) : ce qui ne change pas d'une pratique à
 * l'autre — thèmes, familles, jarres, gestes, valeurs du pagne, trocs. Les noms
 * sont dans `goodways.json`, les conseils par thème dans `contenus/goodways`,
 * les pratiques elles-mêmes en base (seed 032).
 */

export type Theme = 'sante' | 'ecole' | 'alim' | 'agri' | 'eau' | 'corruption' | 'argent' | 'services' | 'paix' | 'infra' | 'environnement' | 'dechets' | 'emploi' | 'numerique' | 'valeurs' | 'femmes' | 'savoirs' | 'tourisme' | 'retour' | 'afro'
export type Famille = 'vivre' | 'gouverner' | 'batir' | 'ensemble' | 'diaspora'
export type Zone = 'afrique' | 'afro'

export interface Branche { pays: string, lieu: string, date?: string | null }
export interface Pratique {
  /** Code d'une fiche de l'équipe, identifiant d'un récit de membre. */
  ref: string
  id: string
  origine: 'africans' | 'membre'
  titre: string
  pays: string | null
  lieu: string
  afro: boolean
  themes: Theme[]
  theme_libre: string | null
  niveau: 1 | 2 | 3
  chiffre: string | null
  legende: string | null
  portee: string | null
  photo: string | null
  position: string | null
  arbre: Branche[]
  fuite: string | null
  solution: string | null
  bravo_a: string | null
  bravo_pour: string | null
  branches: number
}
export interface Reprise { id: string, ville: string, pays: string, semaines: number[], publique: boolean, depuis: string }
export interface Fiche extends Pratique {
  recit: string
  effet: string | null
  etapes: string[]
  limite: string | null
  source: string | null
  lien: string | null
  document: string | null
  alt: string | null
  credit: string | null
  voyage: string | null
  bravo_merci: string | null
  etat: 'publie' | 'en_attente' | 'suspendu' | string
  motif_refus: string | null
  mienne: boolean
  preuve_attendue: boolean
  auteur: { id: string, nom: string } | null
  groupe: boolean
  whatsapp: string | null
  bravos: number
  mon_bravo: boolean
  reprises: { ville: string, pays: string }[]
  raisons: { ville: string, pays: string, echeance: number, raison: string }[]
  ma_reprise: Reprise | null
}

/** Icône de chaque thème (tracé 24 × 24). */
export const ICONES_THEME: Record<Theme, string> = {
  sante: 'M12 20s-7.500-4.600-7.500-10A4.300 4.300 0 0 1 12 7a4.300 4.300 0 0 1 7.500 3c0 5.400-7.500 10-7.500 10zM12 10v5M9.500 12.500h5',
  ecole: 'M3 9l9-4 9 4-9 4zM7 11v5c3 2.500 7 2.500 10 0v-5M21 9v6',
  alim: 'M12 8c-1.500-1.500-6-1.500-6.500 3.500C5 16 8 21 10 21c1 0 1.300-.600 2-.600s1 .600 2 .600c2 0 5-5 4.500-9.500C18 6.500 13.500 6.500 12 8zM12 8c0-2.500 1-4 3-5',
  agri: 'M12 21V9M12 13c-4 0-6-2-6-5.500 4 0 6 2 6 5.500zM12 10c0-4 2-6 6-6 0 4-2 6-6 6zM5 21h14',
  eau: 'M12 3s6.500 7 6.500 11.500a6.500 6.500 0 0 1-13 0C5.500 10 12 3 12 3zM9 15a3 3 0 0 0 3 3',
  corruption: 'M12 3l8 3v6c0 4.500-3.500 7.500-8 9-4.500-1.500-8-4.500-8-9V6zM8.500 12l2.500 2.500 4.500-5',
  argent: 'M9 11c3 0 5.500-1.100 5.500-2.500S12 6 9 6 3.500 7.100 3.500 8.500 6 11 9 11zM3.500 8.500v7C3.500 16.900 6 18 9 18M14.500 8.500V11M15 19c3 0 5.500-1.100 5.500-2.500S18 14 15 14s-5.500 1.100-5.500 2.500S12 19 15 19z',
  services: 'M6 5h12v16H6zM9 3h6v4H9zM9 13.500l2 2 4-4',
  paix: 'M3 12l4-5 5 2 5-2 4 5-4 5-2-1M7 17l2 2 2-1 2 1.500 2-1.500M8 12l3-1 6 5',
  infra: 'M7 21L10 3M17 21L14 3M12 5v2M12 11v2M12 17v2',
  environnement: 'M12 21V11M12 11c0-5 3.500-8 9-8 0 5.500-3.500 8-9 8zM12 14c0-4-3-6.500-8-6.500C4 12 7 14 12 14z',
  dechets: 'M7 8l3-5h4l2 3.500M16 3l.5 4-4 .5M19 11l2 4-2 4h-5M16 16l-2.500 3 2.500 3M8 19H4l-2-4 2.500-4M1.500 12.500L5 11l1.500 3.500',
  emploi: 'M4 8h16v11H4zM9 8V5h6v3M4 13h16M12 12v2',
  numerique: 'M7 3h10v18H7zM11 18h2M10 7h4M10 10h4',
  valeurs: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM15.500 8.500l-2 5-5 2 2-5z',
  femmes: 'M12 3a5 5 0 1 1 0 10 5 5 0 0 1 0-10zM12 13v8M9 18h6',
  savoirs: 'M12 21v-8M12 13c-4 0-7-2-7-5.500S8 3 12 3s7 1 7 4.500-3 5.500-7 5.500zM8 21h8',
  tourisme: 'M3 19l6-10 4 6 2-3 6 7zM17 8.500a2 2 0 1 0 0-4 2 2 0 0 0 0 4z',
  retour: 'M4 11l8-7 8 7M6 10v10h12V10M15 14H9m0 0l2.500-2.500M9 14l2.500 2.500',
  afro: 'M12 4v16M8 20h8M5 7h14M5 7l-2.500 6a2.700 2.700 0 0 0 5 0zM19 7l-2.500 6a2.700 2.700 0 0 0 5 0z',
}
export const THEMES_GOODWAYS = Object.keys(ICONES_THEME) as Theme[]

export const FAMILLES: { cle: Famille, d: string, themes: Theme[], affiche: string }[] = [
  { cle: 'vivre', affiche: 'soignantes', themes: ['sante', 'alim', 'ecole', 'agri', 'eau'], d: 'M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM12 3v2M12 19v2M3 12h2M19 12h2M5.600 5.600l1.400 1.400M17 17l1.400 1.400M18.400 5.600L17 7M7 17l-1.400 1.400' },
  { cle: 'gouverner', affiche: 'budget', themes: ['corruption', 'argent', 'services', 'paix'], d: 'M4 10l8-6 8 6M5 10v8M10 10v8M14 10v8M19 10v8M3 20h18' },
  { cle: 'batir', affiche: 'gando', themes: ['infra', 'environnement', 'dechets', 'emploi', 'numerique'], d: 'M3 5h18v14H3zM3 9.700h18M3 14.300h18M9 5v4.700M15 5v4.700M12 9.700v4.600M6 9.700v4.600M18 9.700v4.600M9 14.300V19M15 14.300V19' },
  { cle: 'ensemble', affiche: 'banc', themes: ['valeurs', 'femmes', 'savoirs', 'tourisme'], d: 'M8 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM16 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM3 19c0-3 2-5 5-5s5 2 5 5M13 15c.800-.700 1.800-1 3-1 3 0 5 2 5 5' },
  { cle: 'diaspora', affiche: 'benin', themes: ['retour', 'afro'], d: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18' },
]
export const familleDe = (t: Theme) => FAMILLES.find(f => f.themes.includes(t))!

export const ICONES = {
  carte: 'M9 4L3 6.500v13.500l6-2.500 6 2.500 6-2.500V4l-6 2.500zM9 4v13.500M15 6.500V20',
  liste: 'M9 6h11M9 12h11M9 18h11M4.500 6h.01M4.500 12h.01M4.500 18h.01',
  themes: 'M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM16.500 13l3.500 3.500-3.500 3.500-3.500-3.500z',
  pays: 'M12 21s-6.500-6-6.500-11a6.500 6.500 0 0 1 13 0c0 5-6.500 11-6.500 11zM12 12.500a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5z',
  crayon: 'M4 20l1-4.500L16.500 4a2.100 2.100 0 0 1 3 3L8 18.500zM14.500 6l3 3',
  micro: 'M12 15a3.500 3.500 0 0 0 3.500-3.500v-5a3.500 3.500 0 0 0-7 0v5A3.500 3.500 0 0 0 12 15zM5.500 11.500a6.500 6.500 0 0 0 13 0M12 18v3M8.500 21h7',
  fleche: 'M5 12h14M13 6l6 6-6 6',
  avant: 'M15 5l-7 7 7 7',
  apres: 'M9 5l7 7-7 7',
  coche: 'M4 13l5 5L20 6',
  graphique: 'M4 5h16v14H4zM8 14l3-3 2 2 4-5',
  copier: 'M8 8h12v12H8zM4 16V4h12',
  photo: 'M4 7h4l1.500-2.500h5L16 7h4v12H4zM12 16.500a3.500 3.500 0 1 0 0-7 3.500 3.500 0 0 0 0 7z',
  document: 'M6 3h8l4 4v14H6zM14 3v4h4M9 12h6M9 16h6',
  bouclier: 'M12 3l8 3v6c0 4.500-3.500 7.500-8 9-4.500-1.500-8-4.500-8-9V6zM8.500 12l2.500 2.500 4.500-5',
  plus: 'M12 5v14M5 12h14',
  echange: 'M7 7h12l-3.500-3.500M17 17H5l3.500 3.500',
  fil: 'M4 4h16v16H4zM8 8h8M8 12h8M8 16h4',
  lien: 'M10 14a4 4 0 0 0 6 .500l3-3a4 4 0 0 0-5.700-5.700l-1.500 1.500M14 10a4 4 0 0 0-6-.500l-3 3a4 4 0 0 0 5.700 5.700l1.500-1.500',
  son: 'M4 9.500v5h3.500L12 19V5L7.500 9.500zM15.500 9a4 4 0 0 1 0 6M18 6.500a7.500 7.500 0 0 1 0 11',
  muet: 'M4 9.500v5h3.500L12 19V5L7.500 9.500zM16 10l5 5M21 10l-5 5',
  oui: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM8 14c1 1.500 2.500 2.200 4 2.200s3-.700 4-2.200M9 9.500h.01M15 9.500h.01',
  dur: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM8.500 15h7M9 9.500h.01M15 9.500h.01',
  stop: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM9.500 9v6M14.500 9v6',
} as const

/** Jarres du jeu : cinq pratiques de cinq pays. Les 10ᵉ et 11ᵉ ouvrent la zone afrodescendante. */
export const JARRES = [
  ['banc', 'brouillard', 'ecoles', 'zai', 'huduma'],
  ['djenne', 'telephone', 'maris', 'parcs', 'caisse'],
  ['gando', 'tracka', 'benin', 'namibie', 'tostan'],
  ['caboverde', 'niveau', 'sasa', 'umuganda', 'integrite'],
  ['bresil', 'colombie', 'ghana', 'sousou', 'konbit'],
  ['caire', 'arbres', 'briques', 'kigali', 'rna'],
  ['wecyclers', 'mpesa', 'songhai', 'drone', 'setsetal'],
  ['soignantes', 'jemna', 'cheffe', 'poulpes', 'fambul'],
  ['budget', 'novissi', 'foggara', 'panzi', 'ocean'],
  ['barbiers', 'jamaique', 'jardin', 'titres', 'soil'],
  ['patate', 'olivier', 'sekem', 'dtown', 'songhai'],
]
/** Trous de la jarre : x, y, côté où l'eau sort. */
export const TROUS = [[85, 172, -1], [375, 172, 1], [230, 322, 0], [82, 352, -1], [378, 352, 1]] as const
/** « La graine » : pratique, puis trois pays ; le bon est l'origine de l'arbre. */
export const GRAINES = [['banc', 'zw', 'us', 'ke'], ['sousou', 'ca', 'jm', 'ng'], ['caisse', 'tz', 'ne', 'ke'], ['zai', 'gh', 'bf', 'ng'], ['telephone', 'ke', 'ug', 'bw']]

export const GESTES = {
  lieu: 'M14 6a4 4 0 0 1 5-3l-2.500 3 1.500 2 3-1a4 4 0 0 1-5.500 4L8 19a2.200 2.200 0 0 1-3-3l8-7.500A4 4 0 0 1 14 6z',
  enfant: 'M3 9l9-4 9 4-9 4zM7 11v5c3 2.500 7 2.500 10 0v-5M21 9v6',
  aine: 'M12 20s-7.500-4.600-7.500-10A4.300 4.300 0 0 1 12 7a4.300 4.300 0 0 1 7.500 3c0 5.400-7.500 10-7.500 10z',
  merci: 'M4 5h16v11H10l-5 4v-4H4zM9 10.500h6',
  billet: 'M12 3l8 3v6c0 4.500-3.500 7.500-8 9-4.500-1.500-8-4.500-8-9V6zM8.500 12l2.500 2.500 4.500-5',
  artisan: 'M5 9h14l-1 11H6zM9 9V7a3 3 0 0 1 6 0v2',
} as const
export type Geste = keyof typeof GESTES
/** Gestes qu'il faut pour remplir sa jarre. */
export const GESTES_PAR_JARRE = 5

export const TROCS = {
  cours: 'M3 9l9-4 9 4-9 4zM7 11v5c3 2.500 7 2.500 10 0v-5M21 9v6',
  metier: 'M14 6a4 4 0 0 1 5-3l-2.500 3 1.500 2 3-1a4 4 0 0 1-5.500 4L8 19a2.200 2.200 0 0 1-3-3l8-7.500A4 4 0 0 1 14 6z',
  langue: 'M4 5h16v11H10l-5 4v-4H4zM8 9.500h8M8 12.500h5',
  conseil: 'M9 18h6M10 21h4M8.500 15c-2-1.300-3-3.200-3-5.500a6.500 6.500 0 0 1 13 0c0 2.300-1 4.200-3 5.500z',
  accueil: 'M3 11l9-7 9 7M5.500 9.500V20h13V9.500M12 17s-3-1.800-3-4a1.700 1.700 0 0 1 3-1 1.700 1.700 0 0 1 3 1c0 2.200-3 4-3 4z',
  main: 'M6 3h8l4 4v14H6zM14 3v4h4M9 12h6M9 16h6',
  surprise: 'M4 11h16v9H4zM3 7h18v4H3zM12 7v13M12 7c-5 0-5-4-2.500-4S12 7 12 7zM12 7c5 0 5-4 2.500-4S12 7 12 7z',
} as const
export type ObjetTroc = keyof typeof TROCS

/** Le velours du Kasaï : couleurs, treillis et un motif par valeur. */
export const TISSU = { r: 'fill-af-sable-fonce', s: 'fill-af-sable', o: 'fill-af-or', t: 'fill-af-chocolat', b: 'fill-af-tampon', c: 'fill-af-chocolat-fonce' }
export const TREILLIS = 'M30 0L60 30L30 60L0 30zM30 6L6 30L30 54L54 30z'
export const VALEURS: { cle: string, fond: keyof typeof TISSU, motif: string, encre: keyof typeof TISSU }[] = [
  { cle: 'honnetete', fond: 'r', encre: 't', motif: 'M30 13L47 30L30 47L13 30zM30 21L21 30L30 39L39 30zM0 0H15L0 15zM60 0V15L45 0zM60 60H45L60 45zM0 60V45L15 60z' },
  { cle: 'partage', fond: 's', encre: 'b', motif: 'M30 11L38 19L30 27L22 19zM30 33L38 41L30 49L22 41zM19 22L27 30L19 38L11 30zM41 22L49 30L41 38L33 30z' },
  { cle: 'savoir', fond: 'o', encre: 'c', motif: 'M27 12H33V21H39V27H48V33H39V39H33V48H27V39H21V33H12V27H21V21H27zM0 0H15L0 15zM60 0V15L45 0zM60 60H45L60 45zM0 60V45L15 60z' },
  { cle: 'courage', fond: 'r', encre: 'b', motif: 'M30 10L46 26V34L30 18L14 34V26zM30 25L42 37L38 41L30 33L22 41L18 37zM0 0H15L0 15zM60 0V15L45 0zM60 60H45L60 45zM0 60V45L15 60z' },
  { cle: 'respect', fond: 's', encre: 't', motif: 'M18 22L22 18L30 26L38 18L42 22L34 30L42 38L38 42L30 34L22 42L18 38L26 30zM0 0H15L0 15zM60 0V15L45 0zM60 60H45L60 45zM0 60V45L15 60z' },
  { cle: 'travail', fond: 'o', encre: 't', motif: 'M27 11H33L49 27V33zM19 19L23 15L45 37L41 41zM11 27V33L27 49H33z' },
]

/** Pays proposés dans les formulaires et sur la carte. */
export const PAYS_GOODWAYS = ['za', 'dz', 'ao', 'bj', 'bw', 'br', 'bf', 'bi', 'cv', 'cm', 'ca', 'cf', 'co', 'km', 'cg', 'ci', 'cu', 'dj', 'eg', 'er', 'sz', 'us', 'et', 'fr', 'ga', 'gm', 'gh', 'gp', 'gn', 'gq', 'gw', 'gf', 'ht', 'jm', 'ke', 'ls', 'lr', 'ly', 'mg', 'mw', 'ml', 'ma', 'mq', 'mu', 'mr', 'mx', 'mz', 'na', 'ne', 'ng', 'ug', 'cd', 'do', 'gb', 'rw', 'st', 'sn', 'sc', 'sl', 'so', 'sd', 'ss', 'tz', 'td', 'tg', 'tt', 'tn', 've', 'zm', 'zw']
/** Des pays où vivent les Afrodescendants : une idée passée par là paraît dans les deux zones. */
const TERRES_AFRO = ['us', 'ca', 'jm', 'tt', 'ht', 'br', 'co', 'mq', 'gp', 'gf', 'cu', 'do', 'mx', 've']

export const estAfro = (p: Pratique) =>
  p.afro || p.themes.some(t => t === 'afro' || t === 'retour') || p.arbre.some(b => TERRES_AFRO.includes(b.pays))
export const dansZone = (p: Pratique, zone: Zone) => (zone === 'afro' ? estAfro(p) : !p.afro)
/** Une carte du jeu a besoin d'un problème et d'une solution écrits. */
export const jouable = (p: Pratique) => !!p.fuite && !!p.solution

/** Drapeaux : une planche de 10 × 7 cases (`public/goodways/drapeaux.webp`). */
const PLANCHE = 'za,dz,ao,bj,bw,bf,bi,cv,cm,cf,km,cg,cd,ci,dj,eg,er,sz,et,ga,gm,gh,gn,gw,gq,ke,ls,lr,ly,mg,mw,ml,ma,mu,mr,mz,na,ne,ng,ug,rw,st,sn,sc,sl,so,sd,ss,tz,td,tg,tn,zm,zw,ht,br,us,co,ca,fr,gp,mq,gf,cu,jm,gb,do,tt,ve,mx'.split(',')
export function positionDrapeau(iso: string | null | undefined): string | null {
  const n = iso ? PLANCHE.indexOf(iso) : -1
  return n < 0 ? null : `${(n % 10) * 100 / 9}% ${Math.floor(n / 10) * 100 / 6}%`
}

/** Photo d'une carte (480 px) ou d'une fiche (1 000 px) : les deux tailles ne diffèrent que par leur nom. */
export const petitePhoto = (url: string) => url.replace('-1000.', '-480.')

const RANG_HAITI = PLANCHE.indexOf('ht')
/** Les pays d'un formulaire, selon « En Afrique » ou « Chez les Afrodescendants ». */
export const paysDeZone = (zone: Zone) => PAYS_GOODWAYS.filter(id => (PLANCHE.indexOf(id) < RANG_HAITI) === (zone === 'afrique'))

/** Un lien de preuve : `https://` et un nom de domaine. */
export const lienPreuve = (l: string) => /^https:\/\/\S+\.\S+/.test(l.trim())
