import { ICONES_LIBRAFRICA } from './librafricaIcones'

const LOUPE = 'M10.5 17a6.5 6.5 0 1 0 0-13 6.5 6.5 0 0 0 0 13zM15.5 15.5L21 21'
const GLOBE = 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c3 3 3.5 6 3.5 9s-.5 6-3.5 9c-3-3-3.5-6-3.5-9S9 6 12 3z'

/** Icônes de la maquette, celles des formes, des territoires, des vues et des gestes comprises. */
export const TRAITS_LIBRAFRICA: Record<string, string> = {
  inscription: 'M5 3h14v18H5zM9 8h6M9 12h6M9 16h3',
  direct: 'M12 14a2 2 0 1 0 0-4 2 2 0 0 0 0 4zM7.5 7.5a6.5 6.5 0 0 0 0 9M16.5 7.5a6.5 6.5 0 0 1 0 9M4.5 4.5a10.5 10.5 0 0 0 0 15M19.5 4.5a10.5 10.5 0 0 1 0 15',
  questions: 'M4 5h16v11H10l-5 4v-4H4zM8 9h8M8 12h5',
  rediffusion: 'M4 12a8 8 0 1 0 2.5-5.8M6 2v5h5M10.5 9v6l4.5-3z',
  'mode-ligne': 'M3 5h18v12H3zM8 21h8M12 17v4M10 8.5v5l4.5-2.5z',
  'mode-place': 'M12 21c5-5 7-8 7-11a7 7 0 0 0-14 0c0 3 2 6 7 11zM12 12.5a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5z',
  'mode-deux': 'M3 21v-1c0-3 2-5 4.5-5S12 17 12 20v1M7.5 12a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5zM12 3h9v8h-6M16 14h1M20 14h1M18 11v3',
  feuille: 'M5 4h14v16H5zM9 9h6M9 13h6',
  cahier: 'M5 3h10l4 4v14H5zM15 3v4h4M9 13h6M12 10v6',
  livre: 'M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3zM5 17a3 3 0 0 1 3-3h11',
  habitant: 'M4 21V10l8-6 8 6v11M9 21v-6h6v6',
  auteur: 'M4 20l1-5L16 4l4 4L9 19zM14 6l4 4',
  ...ICONES_LIBRAFRICA,
  'loupe': LOUPE,
  'globe': GLOBE,
  'retour': 'M20 12H5M11 6l-6 6 6 6',
  'aller': 'M4 12h15M13 6l6 6-6 6',
  'chevron': 'M6 9l6 6 6-6',
  'fermer': 'M6 6l12 12M18 6L6 18',
  'coche': 'M5 12l5 5 9-11',
  'langue': 'M12 14a3 3 0 0 0 3-3V6a3 3 0 0 0-6 0v5a3 3 0 0 0 3 3zM6 11a6 6 0 0 0 12 0M12 17v4M9 21h6',
  'imprimer': 'M7 8V3h10v5M5 8h14v9H5zM8 14h8v7H8z',
  'cloche': 'M6 16V11a6 6 0 0 1 12 0v5l2 2H4zM10 21h4',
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
  'seul': 'M12 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4 21c0-4 3-7 8-7s8 3 8 7',
  'ensemble': 'M8 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM16 11a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM2 20c0-4 3-6 6-6s6 2 6 6M15 14c4 0 7 2 7 6',
  'courrier': 'M3 6h18v12H3zM3 7l9 7 9-7',
  'deposer': 'M12 16V4M7 9l5-5 5 5M4 16v4h16v-4',
  'lien': 'M10 14a4 4 0 0 0 6 0l3-3a4 4 0 0 0-6-6l-1 1M14 10a4 4 0 0 0-6 0l-3 3a4 4 0 0 0 6 6l1-1',
  'cadenas': 'M6 11h12v10H6zM8.5 11V7.5a3.5 3.5 0 0 1 7 0V11',
  'epingle': 'M12 21c-4-5-7-8-7-12a7 7 0 0 1 14 0c0 4-3 7-7 12zM9.5 9l2 2 3.5-3.5',
  'signer': 'M4 20l1-5L16 4l4 4L9 19zM14 6l4 4',
  'acces-lire': 'M4 5c3-1 6-1 8 1 2-2 5-2 8-1v14c-3-1-6-1-8 1-2-2-5-2-8-1zM12 6v14',
  'acces-demande': 'M4 5h16v11H10l-5 4v-4H4zM9 10l2 2 4-4',
  'acces-fiche': 'M5 3h10l4 4v14H5zM15 3v4h4M8 13h8',
  'acces-membres': 'M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4 21c0-4 3-6 8-6s8 2 8 6',
  'acces-date': 'M4 6h16v15H4zM4 10h16M8 3v4M16 3v4',
  'acces-personnes': 'M3 6h18v12H3zM3 7l9 7 9-7',
  'tele-non': 'M6 6l12 12M18 6L6 18',
  'tele-demande': 'M4 5h16v11H10l-5 4v-4H4zM9 10l2 2 4-4',
  'tele-protegee': 'M6 11h12v10H6zM8.5 11V7.5a3.5 3.5 0 0 1 7 0V11',
  'tele-fichier': 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7.5v8M8.5 12l3.5 3.5 3.5-3.5',
  'pluie': 'M7 13a4 4 0 0 1 .5-8A5 5 0 0 1 17 6a3.5 3.5 0 0 1 0 7zM8 17l-1 3M12 17l-1 3M16 17l-1 3',
  'bus': 'M5 4h14v13H5zM5 11h14M8 17v3M16 17v3M8 14h.1M16 14h.1',
  'dechets': 'M4 7h16M9 7V4h6v3M6 7l1 14h10l1-14M10 11v6M14 11v6',
}

/** Les projets d'un territoire, dans l'ordre de la page. */
export const PROJETS_LIBRAFRICA = ['loi', 'route', 'bus', 'pluie', 'eau', 'dechets', 'marche', 'plan', 'energie', 'bati', 'agri', 'autre'] as const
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

export const ACCES_LIBRAFRICA = ['lire', 'demande', 'fiche'] as const
export const AUTRES_ACCES_LIBRAFRICA = ['membres', 'date', 'personnes'] as const
export const TELECHARGEMENTS_LIBRAFRICA = ['non', 'demande', 'protegee', 'fichier'] as const
export const QUALITES_DROITS = ['auteur', 'coauteur', 'editeur', 'commanditaire', 'cite'] as const
export const USAGES_DEMANDABLES = ['trad', 'cours', 'impr'] as const
export const USAGES_LIBRAFRICA = ['impr', 'cours', 'trad', 'audio', 'ia'] as const

/** Styles communs au dépôt : champ, intitulé, bloc, boutons. */
export const CHAMP_LIBRAFRICA = 'font-af mt-2 block min-h-14 w-full rounded-lg border border-af-atone-2 bg-af-surface px-[18px] py-3 text-[18px] text-af-encre placeholder:text-af-atone hover:border-af-chocolat focus:border-af-chocolat focus:outline-3 focus:outline-af-or'
export const INTITULE_LIBRAFRICA = 'block font-(family-name:--font-af-titre) text-[21px] leading-tight text-af-chocolat-fonce'
export const BLOC_LIBRAFRICA = 'mb-5 min-w-0 rounded-lg border border-af-bordure bg-af-surface px-4 pt-[22px] pb-6 md:px-[30px] md:pt-7 md:pb-[30px] [&>h2]:mb-[18px] [&>h2]:font-(family-name:--font-af-titre) [&>h2]:text-[25px] [&>h2]:leading-tight [&>h2]:text-af-chocolat-fonce md:[&>h2]:text-[28px]'
export const PASTILLE_LIBRAFRICA = 'min-h-11 rounded-full border border-af-bordure bg-af-surface px-4 py-2 text-[17px] font-semibold hover:border-af-chocolat aria-pressed:border-af-chocolat aria-pressed:bg-af-chocolat aria-pressed:text-af-surface'
export const BOUTON_LIBRAFRICA = 'inline-flex min-h-[46px] items-center justify-center gap-2 rounded border border-af-atone-2 bg-af-surface px-[18px] font-semibold hover:border-af-chocolat hover:text-af-chocolat-fonce disabled:opacity-60'
export const BOUTON_PLEIN_LIBRAFRICA = 'inline-flex min-h-[46px] items-center justify-center gap-2 rounded bg-af-chocolat px-[18px] font-semibold text-af-surface hover:bg-af-chocolat-fonce disabled:opacity-60'

const EXTENSIONS: Record<string, string> = { pdf: 'pdf', epub: 'epub', doc: 'word', docx: 'word', odt: 'word', rtf: 'word', jpg: 'photo', jpeg: 'photo', png: 'photo', webp: 'photo', mp3: 'son', m4a: 'son', wav: 'son', ogg: 'son' }
/** La forme se devine au nom du fichier ; le serveur, lui, lit son contenu. */
export const formeDuFichier = (nom: string) => EXTENSIONS[nom.split('.').pop()?.toLowerCase() ?? '']

/** Un texte se lit-il facilement ? Phrases de plus de 20 mots et mots savants. */
export function clarteLibrafrica(texte: string, savants: Record<string, string>) {
  const mots = texte.toLowerCase().match(/[\p{L}]+(?:-[\p{L}]+)*/gu) ?? []
  const longues = texte.split(/[.!?]+/).filter(p => p.trim().split(/\s+/).length > 20).length
  const trouves = [...new Set(mots.filter(m => Object.hasOwn(savants, m)))]
  return { score: mots.length < 8 ? 0 : Math.max(8, 100 - 18 * longues - 12 * trouves.length), longues, savants: trouves }
}
