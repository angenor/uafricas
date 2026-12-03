/**
 * Back-office des événements (feature 019) : Journées d'un pays et Fresques
 * d'Afrique, plus les champs que la feature ajoute aux concours (format vidéo,
 * collection « Mémoire des familles », récit obligatoire).
 *
 * Les interfaces reprennent `JourneeRow`, `FresqueAdmin` et `FresqueComplete`
 * de `models/jeu_evenement.rs`. Les listes de ces routes sont de simples tableaux.
 */
import World from '@svg-maps/world'
import type { ApiResponse } from '~/types/admin'
import type { ConcoursAdminAPI, ConcoursForm, ParticipationModerationAPI } from '~/composables/useAdminConcours'
import { PAYS_AFRICAINS_ISO2 } from '~/constants/afripulsePaysAutorises'
import { AFRICA_VIEWBOX, PETITES_ILES } from '~/utils/carteAfrique'

export type EtatEvenement = 'brouillon' | 'publiee' | 'annulee'

export const LIBELLES_ETAT_EVENEMENT: Record<EtatEvenement, string> = {
  brouillon: 'Brouillon',
  publiee: 'Publiée',
  annulee: 'Annulée',
}

export const CLASSES_ETAT_EVENEMENT: Record<EtatEvenement, string> = {
  brouillon: 'badge-ghost',
  publiee: 'badge-success',
  annulee: 'badge-error',
}

// ── Journées d'un pays ──────────────────────────────────

/** `JourneeRow`. `jour` est une date `AAAA-MM-JJ` (jour UTC côté serveur). */
export interface JourneeAdminAPI {
  id: string
  pays_id: string
  pays: string
  code_iso2: string | null
  jour: string
  titre: string
  accroche: string
  multiplicateur: number
  concours_id: string | null
  etat: EtatEvenement
}

/** `JourneeRequest`. */
export interface JourneeForm {
  pays_id: string
  jour: string
  titre: string
  accroche: string
  multiplicateur: 2 | 3
  concours_id: string | null
}

export const journeeFormVide = (): JourneeForm => ({
  pays_id: '',
  jour: '',
  titre: '',
  accroche: '',
  multiplicateur: 2,
  concours_id: null,
})

export const formDepuisJournee = (j: JourneeAdminAPI): JourneeForm => ({
  pays_id: j.pays_id,
  jour: j.jour,
  titre: j.titre,
  accroche: j.accroche,
  multiplicateur: j.multiplicateur === 3 ? 3 : 2,
  concours_id: j.concours_id,
})

/** Le jour d'aujourd'hui tel que le serveur le compte (UTC). */
export const aujourdhuiUtc = () => new Date().toISOString().slice(0, 10)

/** Phase d'une journée, calculée comme le serveur (`services/jeu_journee.rs`). */
export const phaseJournee = (j: Pick<JourneeAdminAPI, 'jour'>): 'a_venir' | 'aujourdhui' | 'passee' => {
  const ajd = aujourdhuiUtc()
  return j.jour > ajd ? 'a_venir' : j.jour === ajd ? 'aujourdhui' : 'passee'
}

export const LIBELLES_PHASE_JOURNEE = {
  a_venir: 'À venir',
  aujourdhui: 'Aujourd\'hui',
  passee: 'Passée',
} as const

/** Contrôles de surface ; le serveur reste l'arbitre. */
export const verifierJourneeForm = (f: JourneeForm): string | null => {
  if (!f.pays_id) return 'Choisissez le pays.'
  if (!f.jour) return 'Indiquez le jour.'
  if (f.jour < aujourdhuiUtc()) return 'La date ne peut pas être passée.'
  if (!f.titre.trim()) return 'Le titre est obligatoire.'
  if (f.titre.trim().length > 120) return 'Le titre : 120 caractères au plus.'
  if (!f.accroche.trim()) return 'L\'accroche est obligatoire.'
  if (f.accroche.trim().length > 300) return 'L\'accroche : 300 caractères au plus.'
  return null
}

export const nettoyerJourneeForm = (f: JourneeForm): JourneeForm => ({
  ...f,
  titre: f.titre.trim(),
  accroche: f.accroche.trim(),
  concours_id: f.concours_id || null,
})

/** Date `AAAA-MM-JJ` lisible (sans décalage de fuseau). */
export const jourLisible = (jour: string) =>
  jour ? new Date(`${jour}T12:00:00Z`).toLocaleDateString('fr-FR', { weekday: 'long', day: 'numeric', month: 'long', year: 'numeric', timeZone: 'UTC' }) : '—'

// ── Fresques d'Afrique ──────────────────────────────────

/** `FresqueAdmin`. */
export interface FresqueAdminAPI {
  id: string
  titre: string
  debut_at: string
  duree_heures: number
  delai_pose_s: number
  largeur: number
  hauteur: number
  etat: EtatEvenement
  close_at: string | null
  poses: number
  participants: number
}

/** `FresqueRequest` : `debut_at` en RFC 3339 UTC, `masque` en `0`/`1`. */
export interface FresqueForm {
  titre: string
  debut_at: string
  duree_heures: number
  delai_pose_s: number
  largeur: number
  hauteur: number
  masque: string
}

/** `FresqueComplete` (route publique), réduite à ce que l'aperçu lit. */
export interface FresquePubliqueAPI {
  fresque: { id: string, largeur: number, hauteur: number, etat: EtatEvenement }
  phase: 'a_venir' | 'ouverte' | 'terminee' | 'annulee'
  fin_at: string
  /** Une lettre par case : `0`–`f` index de `PALETTE_FRESQUE`, `.` vide. */
  image: string
  /** Une lettre par case : `1` dans la silhouette. */
  masque: string
  participants: number
}

export const BORNES_FRESQUE = {
  duree: { min: 1, max: 168, defaut: 72 },
  delai: { min: 10, max: 600, defaut: 60 },
  cote: { min: 50, max: 300 },
} as const

export const LIBELLES_PHASE_FRESQUE = {
  a_venir: 'À venir',
  ouverte: 'Ouverte',
  terminee: 'Terminée',
  annulee: 'Annulée',
} as const

const [, , VB_LARGEUR, VB_HAUTEUR] = AFRICA_VIEWBOX.split(/\s+/).map(Number) as [number, number, number, number]

const borner = (v: number, min: number, max: number) => Math.min(max, Math.max(min, Math.round(v)))

/** Hauteur qui garde le ratio de la carte pour une largeur donnée (bornée 50–300). */
export const hauteurPourLargeur = (largeur: number) =>
  borner(largeur * VB_HAUTEUR / VB_LARGEUR, BORNES_FRESQUE.cote.min, BORNES_FRESQUE.cote.max)

export const LARGEUR_FRESQUE_DEFAUT = 160

/** Fin de la fresque : début + durée. */
export const finDeFresque = (f: Pick<FresqueAdminAPI, 'debut_at' | 'duree_heures'>) =>
  new Date(new Date(f.debut_at).getTime() + f.duree_heures * 3_600_000)

/** Saisie du formulaire : début en heure locale (`datetime-local`). */
export interface FresqueSaisie {
  titre: string
  debut: string
  duree_heures: number
  delai_pose_s: number
  largeur: number
  hauteur: number
  /** Recalculée dans le navigateur à chaque changement de dimensions. */
  masque: string
}

const isoVersLocal = (iso: string | null | undefined) => {
  if (!iso) return ''
  const d = new Date(iso)
  const p = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}T${p(d.getHours())}:${p(d.getMinutes())}`
}

export const fresqueSaisieVide = (): FresqueSaisie => ({
  titre: '',
  debut: '',
  duree_heures: BORNES_FRESQUE.duree.defaut,
  delai_pose_s: BORNES_FRESQUE.delai.defaut,
  largeur: LARGEUR_FRESQUE_DEFAUT,
  hauteur: hauteurPourLargeur(LARGEUR_FRESQUE_DEFAUT),
  masque: '',
})

export const saisieDepuisFresque = (f: FresqueAdminAPI): FresqueSaisie => ({
  titre: f.titre,
  debut: isoVersLocal(f.debut_at),
  duree_heures: f.duree_heures,
  delai_pose_s: f.delai_pose_s,
  largeur: f.largeur,
  hauteur: f.hauteur,
  masque: '',
})

/** Contrôles de surface ; le serveur reste l'arbitre. */
export const verifierFresqueSaisie = (s: FresqueSaisie): string | null => {
  if (!s.titre.trim()) return 'Le titre est obligatoire.'
  if (!s.debut) return 'Indiquez la date d\'ouverture.'
  if (new Date(s.debut).getTime() <= Date.now()) return 'L\'ouverture doit être dans le futur.'
  const { duree, delai, cote } = BORNES_FRESQUE
  if (!(s.duree_heures >= duree.min && s.duree_heures <= duree.max)) return `La durée va de ${duree.min} à ${duree.max} heures.`
  if (!(s.delai_pose_s >= delai.min && s.delai_pose_s <= delai.max)) return `Le délai va de ${delai.min} à ${delai.max} secondes.`
  if (![s.largeur, s.hauteur].every(v => Number.isInteger(v) && v >= cote.min && v <= cote.max)) return `Les dimensions vont de ${cote.min} à ${cote.max} cases.`
  if (s.masque.length !== s.largeur * s.hauteur || !s.masque.includes('1')) return 'La silhouette n\'est pas prête.'
  return null
}

export const formDepuisFresqueSaisie = (s: FresqueSaisie): FresqueForm => ({
  titre: s.titre.trim(),
  debut_at: s.debut ? new Date(s.debut).toISOString() : '',
  duree_heures: s.duree_heures,
  delai_pose_s: s.delai_pose_s,
  largeur: s.largeur,
  hauteur: s.hauteur,
  masque: s.masque,
})

interface LieuCarte { id: string, path: string }

/**
 * Rasterise la silhouette de l'Afrique (mêmes tracés que `CarteAfriqueValeurs` :
 * `@svg-maps/world` filtré sur `PAYS_AFRICAINS_ISO2`, petites îles agrandies)
 * sur une grille de `largeur × hauteur` cases. Rend une chaîne de `0`/`1`,
 * ligne après ligne, `1` = case dans la silhouette (alpha > 0).
 *
 * Le viewBox est ajusté en gardant son ratio (centré) dans la grille. Navigateur
 * seulement : il faut un `<canvas>` et `getBBox` pour le centre des îles.
 */
export const rasteriserAfrique = (largeur: number, hauteur: number): string => {
  if (!import.meta.client) return ''
  const [vx, vy, vw, vh] = AFRICA_VIEWBOX.split(/\s+/).map(Number) as [number, number, number, number]
  const africains = new Set<string>(PAYS_AFRICAINS_ISO2)
  const lieux = (World.locations as LieuCarte[]).filter(l => africains.has(l.id.toLowerCase()))

  // Centre des petites îles : `Path2D` n'a pas de boîte englobante, un SVG
  // détaché du flux la calcule.
  const centres: Record<string, [number, number]> = {}
  const ns = 'http://www.w3.org/2000/svg'
  const svg = document.createElementNS(ns, 'svg')
  svg.setAttribute('style', 'position:absolute;width:0;height:0;overflow:hidden;visibility:hidden')
  document.body.appendChild(svg)
  try {
    for (const id of Object.keys(PETITES_ILES)) {
      const lieu = lieux.find(l => l.id === id)
      if (!lieu) continue
      const p = document.createElementNS(ns, 'path')
      p.setAttribute('d', lieu.path)
      svg.appendChild(p)
      const b = p.getBBox()
      centres[id] = [b.x + b.width / 2, b.y + b.height / 2]
    }
  }
  finally {
    svg.remove()
  }

  const canvas = document.createElement('canvas')
  canvas.width = largeur
  canvas.height = hauteur
  const ctx = canvas.getContext('2d', { willReadFrequently: true })
  if (!ctx) return ''
  const echelle = Math.min(largeur / vw, hauteur / vh)
  const dx = (largeur - vw * echelle) / 2
  const dy = (hauteur - vh * echelle) / 2
  ctx.setTransform(echelle, 0, 0, echelle, dx - vx * echelle, dy - vy * echelle)
  ctx.fillStyle = '#000'
  for (const lieu of lieux) {
    const chemin = new Path2D(lieu.path)
    const facteur = PETITES_ILES[lieu.id]
    const centre = centres[lieu.id]
    if (facteur && centre) {
      ctx.save()
      ctx.translate(centre[0], centre[1])
      ctx.scale(facteur, facteur)
      ctx.translate(-centre[0], -centre[1])
      ctx.fill(chemin)
      ctx.restore()
    }
    else {
      ctx.fill(chemin)
    }
  }
  const pixels = ctx.getImageData(0, 0, largeur, hauteur).data
  let masque = ''
  for (let i = 3; i < pixels.length; i += 4) masque += pixels[i]! > 0 ? '1' : '0'
  return masque
}

/** Dessine une grille de cases (une lettre par case) sur un canvas, à `taille` px par case. */
export const dessinerGrille = (
  canvas: HTMLCanvasElement,
  largeur: number,
  hauteur: number,
  taille: number,
  couleurCase: (i: number) => string | null,
) => {
  canvas.width = largeur * taille
  canvas.height = hauteur * taille
  const ctx = canvas.getContext('2d')
  if (!ctx) return
  ctx.clearRect(0, 0, canvas.width, canvas.height)
  for (let y = 0; y < hauteur; y++) {
    for (let x = 0; x < largeur; x++) {
      const c = couleurCase(y * largeur + x)
      if (!c) continue
      ctx.fillStyle = c
      ctx.fillRect(x * taille, y * taille, taille, taille)
    }
  }
}

// ── Concours : champs de la feature 019 ─────────────────

export type FormatConcours = 'photo' | 'video'
export type CollectionConcours = 'memoire_familles'

export const LIBELLES_FORMAT_CONCOURS: Record<FormatConcours, string> = {
  photo: 'Photo',
  video: 'Vidéo (60 s)',
}

export const LIBELLES_COLLECTION: Record<CollectionConcours, string> = {
  memoire_familles: 'Mémoire des familles',
}

/** Champs que la feature 019 ajoute au concours (requête comme réponse). */
export interface ChampsConcoursEvenement {
  format: FormatConcours
  collection: CollectionConcours | null
  recit_requis: boolean
}

export type ConcoursFormEvenement = Omit<ConcoursForm, 'format'> & ChampsConcoursEvenement
export type ConcoursAdminEvenement = Omit<ConcoursAdminAPI, 'format'> & ChampsConcoursEvenement

/** Participation en modération avec ses médias vidéo et son récit (feature 019). */
export type ParticipationModerationEvenement = Omit<ParticipationModerationAPI, 'media_type'> & {
  media_type: 'image' | 'video'
  vignette_url: string | null
  duree_ms: number | null
  recit: string | null
  annee: number | null
}

/** `1 min 05 s`, `42 s`. */
export const dureeLisible = (ms: number | null | undefined) => {
  if (ms == null) return ''
  const s = Math.round(ms / 1000)
  return s >= 60 ? `${Math.floor(s / 60)} min ${String(s % 60).padStart(2, '0')} s` : `${s} s`
}

// ── Appels ──────────────────────────────────────────────

export const useAdminJeuEvenements = () => {
  const { adminFetch } = useAdmin()
  const { listerPays } = useAdminDirect()
  const base = '/api/admin/jeu'

  /** Concours existants pour le « concours éclair » d'une journée (toutes pages). */
  const listerConcours = async () => {
    const tous: ConcoursAdminAPI[] = []
    for (let page = 1; page <= 10; page++) {
      const res = (await adminFetch<ApiResponse<{ data: ConcoursAdminAPI[], total: number }>>(
        `${base}/concours`, { params: { page, par_page: 100 } },
      )).data
      tous.push(...(res?.data ?? []))
      if (!res || tous.length >= res.total || !res.data.length) break
    }
    return tous
  }

  // ── Journées ──
  const listerJournees = async () =>
    (await adminFetch<ApiResponse<JourneeAdminAPI[]>>(`${base}/journees`)).data ?? []

  const obtenirJournee = async (id: string) =>
    (await adminFetch<ApiResponse<JourneeAdminAPI>>(`${base}/journees/${id}`)).data

  const creerJournee = async (form: JourneeForm) =>
    (await adminFetch<ApiResponse<JourneeAdminAPI>>(`${base}/journees`, { method: 'POST', body: form })).data

  /** Refusé (409) dès que le jour a commencé. */
  const modifierJournee = async (id: string, form: JourneeForm) =>
    (await adminFetch<ApiResponse<JourneeAdminAPI>>(`${base}/journees/${id}`, { method: 'PUT', body: form })).data

  /** 409 « Une journée est déjà publiée à cette date ». */
  const publierJournee = async (id: string) =>
    (await adminFetch<ApiResponse<JourneeAdminAPI>>(`${base}/journees/${id}/publier`, { method: 'POST' })).data

  const annulerJournee = async (id: string) =>
    (await adminFetch<ApiResponse<JourneeAdminAPI>>(`${base}/journees/${id}/annuler`, { method: 'POST' })).data

  // ── Fresques ──
  const listerFresques = async () =>
    (await adminFetch<ApiResponse<FresqueAdminAPI[]>>(`${base}/fresques`)).data ?? []

  const obtenirFresque = async (id: string) =>
    (await adminFetch<ApiResponse<FresqueAdminAPI>>(`${base}/fresques/${id}`)).data

  const creerFresque = async (form: FresqueForm) =>
    (await adminFetch<ApiResponse<FresqueAdminAPI>>(`${base}/fresques`, { method: 'POST', body: form })).data

  /** Avant l'ouverture seulement ; la silhouette est renvoyée à chaque fois. */
  const modifierFresque = async (id: string, form: FresqueForm) =>
    (await adminFetch<ApiResponse<FresqueAdminAPI>>(`${base}/fresques/${id}`, { method: 'PUT', body: form })).data

  const publierFresque = async (id: string) =>
    (await adminFetch<ApiResponse<FresqueAdminAPI>>(`${base}/fresques/${id}/publier`, { method: 'POST' })).data

  const annulerFresque = async (id: string) =>
    (await adminFetch<ApiResponse<FresqueAdminAPI>>(`${base}/fresques/${id}/annuler`, { method: 'POST' })).data

  /** Efface les cases `[x, x+largeur[ × [y, y+hauteur[`. */
  const effacerZone = async (id: string, zone: { x: number, y: number, largeur: number, hauteur: number }) =>
    (await adminFetch<ApiResponse<{ cases_effacees: number }>>(`${base}/fresques/${id}/effacer`, { method: 'POST', body: zone })).data

  /** Image courante (route publique : brouillons exclus, 404). */
  const imageFresque = async (id: string) =>
    (await adminFetch<ApiResponse<FresquePubliqueAPI>>(`/api/jeu/fresques/${id}`)).data

  return {
    listerPays, listerConcours,
    listerJournees, obtenirJournee, creerJournee, modifierJournee, publierJournee, annulerJournee,
    listerFresques, obtenirFresque, creerFresque, modifierFresque, publierFresque, annulerFresque, effacerZone, imageFresque,
  }
}
