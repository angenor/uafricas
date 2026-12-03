/**
 * Back-office de la « Bataille des alliances » (feature 017) : alliances entre
 * deux peuples, joutes en trois manches, modération des répliques et
 * versement des répliques gagnantes dans Codimoi.
 * Les interfaces reprennent les DTO de `models/jeu_alliance.rs`.
 * Les listes de ces routes sont de simples tableaux (aucune pagination).
 */
import type { ApiResponse } from '~/types/admin'

export type EtatJoute = 'brouillon' | 'publiee' | 'annulee'
export type EtatReplique = 'en_attente' | 'publiee' | 'rejetee' | 'suspendue'
/** `a` = peuple A de l'alliance, `b` = peuple B. */
export type CampJoute = 'a' | 'b'

/** Nombre de manches d'une joute (constante `NOMBRE_MANCHES` du serveur). */
export const NOMBRE_MANCHES_JOUTE = 3

export const LIBELLES_ETAT_JOUTE: Record<EtatJoute, string> = {
  brouillon: 'Brouillon',
  publiee: 'Publiée',
  annulee: 'Annulée',
}

export const CLASSES_ETAT_JOUTE: Record<EtatJoute, string> = {
  brouillon: 'badge-ghost',
  publiee: 'badge-success',
  annulee: 'badge-error',
}

export const LIBELLES_ETAT_REPLIQUE: Record<EtatReplique, string> = {
  en_attente: 'En attente',
  publiee: 'Publiée',
  rejetee: 'Rejetée',
  suspendue: 'Suspendue',
}

export const CLASSES_ETAT_REPLIQUE: Record<EtatReplique, string> = {
  en_attente: 'badge-warning',
  publiee: 'badge-success',
  rejetee: 'badge-error',
  suspendue: 'badge-neutral',
}

/** `AllianceRow`. */
export interface AllianceAPI {
  id: string
  peuple_a: string
  peuple_b: string
  description: string
  pays: string | null
  created_at: string
}

/** `AllianceRequest`. */
export interface AllianceForm {
  peuple_a: string
  peuple_b: string
  description: string
  pays: string | null
}

/** `JouteRow`. */
export interface JouteAPI {
  id: string
  alliance_id: string
  titre: string
  ouverture_at: string
  duree_manche_heures: number
  etat: EtatJoute
  vainqueur: CampJoute | null
  close_at: string | null
  created_at: string
}

/** `JouteAdmin` : une ligne de la liste. */
export interface JouteAdminAPI {
  id: string
  titre: string
  peuple_a: string
  peuple_b: string
  ouverture_at: string
  duree_manche_heures: number
  etat: EtatJoute
  vainqueur: CampJoute | null
  close_at: string | null
  en_attente: number
  publiees: number
}

/** `JouteAdminDetail`. */
export interface JouteAdminDetailAPI {
  joute: JouteAPI
  alliance: AllianceAPI
  defis: string[]
}

/** `JouteRequest` : `ouverture_at` en RFC 3339 UTC, exactement trois défis. */
export interface JouteForm {
  alliance_id: string
  titre: string
  ouverture_at: string
  duree_manche_heures: number | null
  defis: string[]
}

/** `RepliqueModeration`. */
export interface RepliqueModerationAPI {
  id: string
  joute_id: string
  joute: string
  numero: number
  camp: CampJoute
  peuple: string
  auteur: string
  texte: string
  audio_url: string | null
  etat: EtatReplique
  motif_rejet: string | null
  nombre_signalements: number
  voix: number
  gagnante: boolean
  codimoi_id: string | null
  created_at: string
}

/** Peuple d'un camp, ou libellé neutre. */
export const peupleDuCamp = (camp: string | null | undefined, peupleA: string, peupleB: string) =>
  camp === 'a' ? peupleA : camp === 'b' ? peupleB : null

/** Bornes d'une manche : la n-ième s'ouvre à `ouverture + (n-1) × durée`. */
export const calendrierManches = (ouvertureIso: string, dureeHeures: number) => {
  const debut = new Date(ouvertureIso).getTime()
  const pas = dureeHeures * 3600 * 1000
  return Array.from({ length: NOMBRE_MANCHES_JOUTE }, (_, i) => ({
    numero: i + 1,
    ouverture: new Date(debut + i * pas),
    cloture: new Date(debut + (i + 1) * pas),
  }))
}

/** Valeur d'un champ `datetime-local` (heure locale) → ISO UTC, et retour. */
export const localVersIsoUtc = (local: string) => (local ? new Date(local).toISOString() : '')
export const isoVersLocal = (iso: string | null | undefined) => {
  if (!iso) return ''
  const d = new Date(iso)
  const p = (n: number) => String(n).padStart(2, '0')
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}T${p(d.getHours())}:${p(d.getMinutes())}`
}

export const useAdminAlliances = () => {
  const { adminFetch } = useAdmin()
  const base = '/api/admin/jeu'

  // ── Alliances ─────────────────────────────────────────
  const listerAlliances = async () =>
    (await adminFetch<ApiResponse<AllianceAPI[]>>(`${base}/alliances`)).data ?? []

  const creerAlliance = async (form: AllianceForm) =>
    (await adminFetch<ApiResponse<AllianceAPI>>(`${base}/alliances`, { method: 'POST', body: form })).data

  const modifierAlliance = async (id: string, form: AllianceForm) =>
    (await adminFetch<ApiResponse<AllianceAPI>>(`${base}/alliances/${id}`, { method: 'PUT', body: form })).data

  /** Refusé (409) tant qu'une joute publiée porte l'alliance. */
  const supprimerAlliance = async (id: string) =>
    adminFetch<ApiResponse<{ id: string }>>(`${base}/alliances/${id}`, { method: 'DELETE' })

  // ── Joutes ────────────────────────────────────────────
  const listerJoutes = async () =>
    (await adminFetch<ApiResponse<JouteAdminAPI[]>>(`${base}/joutes`)).data ?? []

  const obtenirJoute = async (id: string) =>
    (await adminFetch<ApiResponse<JouteAdminDetailAPI>>(`${base}/joutes/${id}`)).data

  const creerJoute = async (form: JouteForm) =>
    (await adminFetch<ApiResponse<JouteAdminDetailAPI>>(`${base}/joutes`, { method: 'POST', body: form })).data

  /** Refusé (409) dès qu'une joute publiée s'est ouverte. */
  const modifierJoute = async (id: string, form: JouteForm) =>
    (await adminFetch<ApiResponse<JouteAdminDetailAPI>>(`${base}/joutes/${id}`, { method: 'PUT', body: form })).data

  const publierJoute = async (id: string) =>
    (await adminFetch<ApiResponse<JouteAdminDetailAPI>>(`${base}/joutes/${id}/publier`, { method: 'POST' })).data

  const annulerJoute = async (id: string) =>
    (await adminFetch<ApiResponse<JouteAdminDetailAPI>>(`${base}/joutes/${id}/annuler`, { method: 'POST' })).data

  // ── Répliques ─────────────────────────────────────────
  const listerRepliques = async (filtres: { etat?: EtatReplique | '', joute_id?: string } = {}) => {
    const params: Record<string, string> = {}
    if (filtres.etat) params.etat = filtres.etat
    if (filtres.joute_id) params.joute_id = filtres.joute_id
    return (await adminFetch<ApiResponse<RepliqueModerationAPI[]>>(`${base}/repliques`, { params })).data ?? []
  }

  const accepterReplique = async (id: string) =>
    (await adminFetch<ApiResponse<{ id: string, etat: EtatReplique }>>(`${base}/repliques/${id}/accepter`, { method: 'POST' })).data

  const rejeterReplique = async (id: string, motif: string) =>
    (await adminFetch<ApiResponse<{ id: string, etat: EtatReplique }>>(`${base}/repliques/${id}/rejeter`, { method: 'POST', body: { motif } })).data

  const retablirReplique = async (id: string) =>
    (await adminFetch<ApiResponse<{ id: string, etat: EtatReplique }>>(`${base}/repliques/${id}/retablir`, { method: 'POST' })).data

  /** Seule une réplique gagnante d'une manche, et une seule fois (409 sinon). */
  const verserCodimoi = async (id: string) =>
    (await adminFetch<ApiResponse<{ codimoi_id: string }>>(`${base}/repliques/${id}/verser-codimoi`, { method: 'POST' })).data

  return {
    listerAlliances, creerAlliance, modifierAlliance, supprimerAlliance,
    listerJoutes, obtenirJoute, creerJoute, modifierJoute, publierJoute, annulerJoute,
    listerRepliques, accepterReplique, rejeterReplique, retablirReplique, verserCodimoi,
  }
}

/** Message d'erreur lisible depuis une réponse d'API d'administration. */
export const messageErreurAlliance = (e: unknown, defaut = 'L\'opération a échoué.') => {
  const err = e as { data?: { error?: string } }
  const brut = err?.data?.error
  if (!brut) return defaut
  return brut.replace(/^(Validation|Conflit|Non trouvé|Non trouve|NonTrouve|Accès interdit) ?: ?/, '')
}
