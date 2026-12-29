import { ICONES_LIBRAFRICA } from './librafricaIcones'

const LOUPE = 'M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.5 15.5L21 21'
const GLOBE = 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c3 3 3.5 6 3.5 9s-.5 6-3.5 9c-3-3-3.5-6-3.5-9S9 6 12 3z'

/** Icônes de la maquette, celles des formes, des territoires, des vues et des gestes comprises. */
export const TRAITS_LIBRAFRICA: Record<string, string> = {
  ...ICONES_LIBRAFRICA,
  'loupe': LOUPE,
  'globe': GLOBE,
  'retour': 'M20 12H5M11 6l-6 6 6 6',
  'aller': 'M4 12h15M13 6l6 6-6 6',
  'chevron': 'M6 9l6 6 6-6',
  'fermer': 'M6 6l12 12M18 6L6 18',
  'coche': 'M5 12l5 5 9-11',
  'refaire': 'M20 11a8 8 0 1 0-2 6M20 5v6h-6',
  'lire': 'M4 5c3-1 6-1 8 1 2-2 5-2 8-1v14c-3-1-6-1-8 1-2-2-5-2-8-1zM12 6v14',
  'telecharger': 'M12 3v12M7 10l5 5 5-5M4 20h16',
  'garde': 'M4 21h16M6 21V5h9v16M15 9h3v12M9 9h3M9 13h3',
  'forme-pdf': 'M5 3h10l4 4v14H5zM15 3v4h4M8 12h8M8 16h5',
  'forme-html': 'M3 5h18v14H3zM3 9h18M6 7h.1M9 7h.1',
  'forme-word': 'M5 3h14v18H5zM8 8h8M8 12h8M8 16h5',
  'forme-epub': 'M4 5c3-1 6-1 8 1 2-2 5-2 8-1v14c-3-1-6-1-8 1-2-2-5-2-8-1zM12 6v14',
  'forme-photo': 'M3 7h4l2-3h6l2 3h4v13H3zM12 17a4 4 0 1 0 0-8 4 4 0 0 0 0 8z',
  'forme-son': 'M12 14a3 3 0 0 0 3-3V6a3 3 0 0 0-6 0v5a3 3 0 0 0 3 3zM6 11a6 6 0 0 0 12 0M12 17v4M9 21h6',
  'forme-papier': 'M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3zM5 17a3 3 0 0 1 3-3h11',
  'echelle-plusieurs': GLOBE,
  'echelle-pays': 'M6 21V3M6 4h12l-3 4.5L18 13H6',
  'echelle-region': 'M3 18l6-10 4 6 2-3 6 7zM16 6h.1',
  'echelle-ville': 'M4 21V9l5-3v15M9 21V4l6 3v14M15 21V11h5v10M3 21h18',
  'vue-etageres': 'M3 9.5h18M3 20h18M5 9.5V3.5h3v6M10 9.5v-5h3v5M15.5 9.5l1.5-6 3 .8M5 20v-6h4v6M11 20v-7h3v7M16.5 20v-5h3v5',
  'vue-couvertures': 'M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z',
  'vue-carte': 'M9 4L3 6.5V20l6-2.5 6 2.5 6-2.5V4l-6 2.5zM9 4v13.5M15 6.500V20',
  'vue-frise': 'M2 12h20M6 12V6M12 12v6M18 12V7M6 6a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3zM12 21a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3zM18 7a1.5 1.5 0 1 0 0-3 1.5 1.5 0 0 0 0 3z',
  'vue-liste': 'M4 6h2M4 12h2M4 18h2M9 6h11M9 12h11M9 18h11',
  'pluie': 'M7 13a4 4 0 0 1 .5-8A5 5 0 0 1 17 6a3.5 3.5 0 0 1 0 7zM8 17l-1 3M12 17l-1 3M16 17l-1 3',
  'bus': 'M5 4h14v13H5zM5 11h14M8 17v3M16 17v3M8 14h.1M16 14h.1',
  'dechets': 'M4 7h16M9 7V4h6v3M6 7l1 14h10l1-14M10 11v6M14 11v6',
}

export const FORMES_LIBRAFRICA = ['pdf', 'html', 'word', 'epub', 'photo', 'son', 'papier'] as const
export const ECHELLES_LIBRAFRICA = ['plusieurs', 'pays', 'region', 'ville'] as const
export const VUES_LIBRAFRICA = ['etageres', 'couvertures', 'carte', 'frise', 'liste'] as const
export const RANGS_LIBRAFRICA = ['domaine', 'rayon', 'famille', 'pays', 'garde', 'forme'] as const
export const TRIS_LIBRAFRICA = ['pertinence', 'recents', 'anciens', 'auteur'] as const
export const DECORS_LIBRAFRICA = ['banco', 'bogolan', 'tissage', 'bois', 'indigo', 'creme'] as const
/** Sujets à essayer : clé du mot, icône. */
export const ESSAIS_LIBRAFRICA = [
  ['inondation', 'pluie'], ['terre', 'terre'], ['ecole', 'ecole'], ['bus', 'bus'], ['dechets', 'dechets'], ['sante', 'sante'], ['conte', 'forme-epub'],
] as const

/** Même règle que le serveur : minuscules, sans accents. */
export const platLibrafrica = (texte: string) =>
  texte.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase().replace(/[’']/g, ' ').trim()

/** Coupe un texte en morceaux, ceux qui répondent à la recherche marqués. */
export function surligner(texte: string, racines: readonly string[]): { texte: string, marque: boolean }[] {
  if (!racines.length) return [{ texte, marque: false }]
  return texte.split(/([\p{L}\p{N}]+)/u).filter(Boolean).map(m => ({
    texte: m,
    marque: m.length > 2 && racines.some(r => platLibrafrica(m).startsWith(r)),
  }))
}

/** « Y. S. David Zombré et deux co-auteurs » → « YZ ». */
export function initialesAuteur(nom: string): string {
  const mots = nom.replace(/( et |,).*/, '').split(/[\s-]+/).filter(m => /^\p{Lu}/u.test(m))
  return mots.length ? [...new Set([0, mots.length - 1])].map(i => mots[i]![0]).join('') : nom.slice(0, 1).toUpperCase()
}

/** Deux lignes au plus, coupées sur un mot ; le reste part en points de suspension. */
export function enDeuxLignes(texte: string, premiere: number, seconde: number): string[] {
  if (texte.length <= premiere) return [texte]
  const espace = texte.lastIndexOf(' ', premiere)
  const coupe = espace > 0 ? espace : premiere
  const reste = texte.slice(coupe).trim()
  return [texte.slice(0, coupe), reste.length > seconde ? `${reste.slice(0, seconde - 1)}…` : reste]
}
