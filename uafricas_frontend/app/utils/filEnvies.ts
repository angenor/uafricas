/**
 * Le fil d'actualité, version 2 (note du 21/12/2026, parties 4 et 6) : les
 * envies, les raisons, les filtres par application. Les textes sont des clés
 * de traduction ; la règle d'ordre vit sur le serveur (`services/fil.rs`).
 */

/** « Tout » est l'absence d'envie côté serveur. */
export type EnvieFil = 'tout' | 'voir' | 'savoir' | 'ecouter' | 'relier' | 'agir' | 'jouer'

export interface DefinitionEnvie {
  id: EnvieFil
  /** Nom de l'envie. */
  cle: string
  /** Ce qu'elle montre, en quelques mots. */
  aide: string
  /** Phrase affichée en tête du fil quand elle est choisie. */
  phrase: string
}

export const ENVIES_FIL: DefinitionEnvie[] = (['tout', 'voir', 'savoir', 'ecouter', 'relier', 'agir', 'jouer'] as const)
  .map(id => ({
    id,
    cle: `accueil.envies.${id}.nom`,
    aide: `accueil.envies.${id}.aide`,
    phrase: `accueil.envies.${id}.phrase`,
  }))

export const estEnvie = (v: unknown): v is EnvieFil =>
  typeof v === 'string' && ENVIES_FIL.some(e => e.id === v)

/**
 * Tirage d'une envie : une photo imprimée à l'encre de la charte (duotone),
 * une encre par envie. « Tout » est une mosaïque, « Jouer » un plateau d'awalé.
 * Cadrage et grossissement repris de la maquette v2.
 */
export interface Tirage {
  photo: string
  position: string
  echelle: number
  /** Contraste (pente, ordonnée) puis encre sombre → encre claire, en RVB 0–1. */
  pente: number
  ordonnee: number
  sombre: [number, number, number]
  clair: [number, number, number]
}

const CLAIR: [number, number, number] = [0.945, 0.918, 0.863]

export const TIRAGES: Partial<Record<EnvieFil, Tirage>> = {
  voir: { photo: '/fil/envies/thieb.webp', position: '50% 50%', echelle: 1.15, pente: 1.9, ordonnee: -0.62, sombre: [0.110, 0.549, 0.110], clair: CLAIR },
  savoir: { photo: '/fil/envies/manuscrit.webp', position: '24% 45%', echelle: 2.1, pente: 2.4, ordonnee: -1.05, sombre: [0.169, 0.176, 0.431], clair: CLAIR },
  ecouter: { photo: '/fil/envies/balafon.webp', position: '20% 62%', echelle: 1.8, pente: 1.5, ordonnee: -0.22, sombre: [0.655, 0.286, 0.086], clair: CLAIR },
  relier: { photo: '/fil/envies/marche.webp', position: '42% 64%', echelle: 2, pente: 1.7, ordonnee: -0.35, sombre: [0.557, 0.184, 0.102], clair: CLAIR },
  agir: { photo: '/fil/envies/crepissage.webp', position: '48% 32%', echelle: 2, pente: 1.5, ordonnee: -0.22, sombre: [0.165, 0.145, 0.118], clair: [1, 0.761, 0.294] },
}

/** Les quatre photos de la mosaïque « Tout ». */
export const MOSAIQUE_TOUT = ['/fil/envies/djenne.webp', '/fil/envies/kente.webp', '/fil/envies/indigo.webp', '/fil/envies/metier.webp']

/**
 * « Filtrer le fil » (partie 6) : une entrée par application du menu, dans
 * l'ordre de la maquette. Le nom vient du menu (`menu.apps.<id>.label`,
 * décision 14) ; `activites` est la page des jeux.
 */
export const FILTRES_FIL = [
  'codimoi', 'factcheck', 'ideaforces', 'goodways', 'afripulse', 'librafrica', 'africans_international', 'humantech', 'vidafrica',
  'tele', 'radio', 'africonnect', 'afrozmarket', 'sabbafrica', 'diapertise', 'afrolang', 'afroculture',
  'africalive', 'muniversa', 'dix_projets', 'activites',
] as const

/** Entrées montrées avant « Voir les N autres applications ». */
export const FILTRES_VISIBLES = 7

/** Clé de raison servie par le serveur → clé du libellé court et de la phrase. */
export const RAISONS_FIL = ['recent', 'ici', 'region', 'pays', 'langue', 'direct', 'finit', 'ami', 'ailleurs'] as const
export type RaisonFil = typeof RAISONS_FIL[number]
