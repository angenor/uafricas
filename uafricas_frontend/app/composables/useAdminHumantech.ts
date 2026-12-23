// Modération de Humantech (migration 96, `handlers/admin/humantech.rs`) :
// vérification d'identité d'une fiche, récits à écouter, demandes signalées.
// Réservée aux administrateurs et à `bibliotheque_humaine.modifier`
// (rôle « Modérateur Humantech ») ; lire suffit de `bibliotheque_humaine.voir`.

/** Ce que la page Humantech a demandé à l'inscription, et la vérification. */
export interface FicheHumantech {
  nomAffiche: string
  inscritPour: 'moi' | 'proche'
  nomPersonne: string | null
  profil: string | null
  situation: 'afrique' | 'diaspora' | 'afrodescendant' | null
  pays: string | null
  sujets: string[]
  /** Sujets absents des spécialités : créés quand la fiche est validée. */
  sujetsNouveaux: string[]
  langues: string[]
  durees: string[]
  formats: string[]
  photo: string | null
  photoDuCompte: boolean
  consentementLe: string | null
  verifiee: boolean
  verifieeLe: string | null
  verifieePar: string | null
  accordAineEntendu: boolean | null
}

export interface RecitHumantech {
  id: string
  titre: string
  sujet: string | null
  langue: string | null
  type: 'audio' | 'video'
  duree: number
  mime: string
  poids: number
  statut: 'en_attente' | 'valide' | 'refuse'
  motif: string | null
  date: string
  decideLe: string | null
  auteurId: string
  auteur: string
  fiche: string | null
  /** Adresse signée pour ce modérateur (12 h), relative à l'API. */
  adresse: string | null
}

export interface DemandeSignalee {
  id: string
  categorie: string
  sujet: string
  question: string
  etat: 'publiee' | 'suspendue' | 'retiree'
  auteurId: string
  auteur: string
  date: string
  nombre: number
  premier: string
  motifs: Record<string, number>
}

export const SITUATIONS_HUMANTECH: Record<string, string> = {
  afrique: 'En Afrique',
  diaspora: 'Diaspora',
  afrodescendant: 'Afrodescendant',
}

interface Reponse<T> { success: boolean, data: T }

export function useAdminHumantech() {
  const { adminFetch } = useAdmin()
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string

  const verifier = async (demande: string, accordAineEntendu: boolean) =>
    (await adminFetch<Reponse<FicheHumantech>>(`/api/admin/bibliotheques-humaines/${demande}/verification`, {
      method: 'PUT',
      body: { accord_aine_entendu: accordAineEntendu },
    })).data

  const retirerVerification = async (demande: string) =>
    (await adminFetch<Reponse<FicheHumantech>>(`/api/admin/bibliotheques-humaines/${demande}/verification`, {
      method: 'DELETE',
    })).data

  const listerRecits = async (statut: RecitHumantech['statut']) =>
    ((await adminFetch<Reponse<RecitHumantech[]>>('/api/admin/humantech/recits', { params: { statut } })).data || [])
      .map(r => ({ ...r, adresse: r.adresse ? apiBase + r.adresse : null }))

  const validerRecit = (id: string) => adminFetch(`/api/admin/humantech/recits/${id}/valider`, { method: 'POST', body: {} })
  const refuserRecit = (id: string, motif: string) =>
    adminFetch(`/api/admin/humantech/recits/${id}/refuser`, { method: 'POST', body: { motif } })

  const listerSignalements = async () =>
    (await adminFetch<Reponse<DemandeSignalee[]>>('/api/admin/humantech/signalements')).data || []
  const garderDemande = (id: string) => adminFetch(`/api/admin/humantech/demandes/${id}/garder`, { method: 'POST', body: {} })
  const retirerDemande = (id: string, motif: string) =>
    adminFetch(`/api/admin/humantech/demandes/${id}/retirer`, { method: 'POST', body: { motif } })

  return { verifier, retirerVerification, listerRecits, validerRecit, refuserRecit, listerSignalements, garderDemande, retirerDemande }
}

/** « 1:05:12 » ou « 12:04 ». */
export function dureeRecit(secondes: number): string {
  const s = Math.max(0, Math.round(secondes))
  const h = Math.floor(s / 3600)
  const mm = String(Math.floor(s / 60) % 60).padStart(h ? 2 : 1, '0')
  const ss = String(s % 60).padStart(2, '0')
  return h ? `${h}:${mm}:${ss}` : `${mm}:${ss}`
}
