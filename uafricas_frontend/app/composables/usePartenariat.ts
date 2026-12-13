/**
 * Partenaires et bailleurs (migration 57) : demande de partenariat, page
 * publique des partenaires, espace du partenaire et publicités du fil.
 *
 * Routes : `POST /api/partenariats` (multipart), `GET /api/partenaires`,
 * `GET /api/partenariats/miens`, `POST /api/publicites` (multipart),
 * `DELETE /api/publicites/{id}`, `GET /api/publicites/fil`,
 * `POST /api/publicites/{id}/clic`.
 */

interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

export type StatutPartenariat = 'en_attente' | 'actif' | 'refuse' | 'termine'
export type EtatPublicite = 'en_attente' | 'approuvee' | 'refusee' | 'suspendue' | 'retiree'

export const TYPES_PARTENARIAT: Array<{ value: string, label: string, description: string }> = [
  { value: 'Bailleur', label: 'Bailleur de fonds', description: 'Financement de programmes, de bourses ou d’activités de la plateforme.' },
  { value: 'Sponsor', label: 'Sponsor', description: 'Soutien d’un événement, d’un concours ou d’une rubrique, avec visibilité.' },
  { value: 'Contributeur', label: 'Contributeur', description: 'Apport de ressources, de compétences ou de contenus.' },
  { value: 'Associé', label: 'Associé', description: 'Collaboration stratégique sur des projets communs.' },
]

export const TYPES_ORGANISATION = [
  'Institution publique', 'Organisation internationale', 'Fondation', 'ONG', 'Association',
  'Entreprise', 'Coopérative', 'Université ou école', 'Média',
]

export const LIBELLES_STATUT: Record<StatutPartenariat, string> = {
  en_attente: 'En examen',
  actif: 'Partenaire',
  refuse: 'Refusée',
  termine: 'Terminé',
}

export const LIBELLES_ETAT_PUBLICITE: Record<EtatPublicite, string> = {
  en_attente: 'En relecture',
  approuvee: 'Approuvée',
  refusee: 'Refusée',
  suspendue: 'Suspendue',
  retiree: 'Retirée',
}

export interface PartenairePublic {
  id: string
  denomination: string
  type_organisation: string | null
  type_partenariat: string | null
  description: string | null
  logo_url: string | null
  site_web: string | null
  ville: string | null
  pays: string | null
  depuis: string | null
}

export interface PubliciteAPI {
  id: string
  partenariat_id: string
  titre: string
  texte: string
  image_url: string | null
  lien_url: string
  libelle_bouton: string
  date_debut: string
  date_fin: string
  toute_afrique: boolean
  etat: EtatPublicite
  motif_refus: string | null
  nb_affichages: number
  nb_clics: number
  pays: string[]
  organisation: string
  created_at: string
}

export interface MonPartenariat {
  id: string
  statut: StatutPartenariat
  motif_refus: string | null
  type_partenariat: string | null
  denomination: string
  logo_url: string | null
  created_at: string
  publicites: PubliciteAPI[]
}

export interface PubliciteFil {
  id: string
  titre: string
  texte: string
  image_url: string | null
  lien_url: string
  libelle_bouton: string
  organisation: string
  logo_url: string | null
}

export interface DemandePartenariat {
  type_partenariat: string
  description_partenariat: string
  denomination: string
  type_organisation: string
  description_organisation: string
  numero_registre: string
  pays: string
  ville: string
  adresse: string
  email: string
  telephone: string
  site_web: string
}

export interface NouvellePublicite {
  partenariat_id: string
  titre: string
  texte: string
  lien_url: string
  libelle_bouton: string
  date_debut: string
  date_fin: string
  toute_afrique: boolean
  pays: string[]
}

/** Message lisible d'une erreur d'API (`Validation: …` → `…`). */
export const messageErreurPartenariat = (e: unknown): string => {
  const brut = (e as { data?: { error?: string } })?.data?.error
  return brut ? brut.replace(/^[A-Za-zé ]+:\s*/, '') : 'Une erreur est survenue. Réessayez.'
}

const CLES_FICHIER = new Set(['logo_url', 'image_url', 'document_legal_url'])

/**
 * Les fichiers sont servis par l'API (`/uploads/…`) et non par Nuxt : préfixe
 * les chemins relatifs de toute réponse, objets et tableaux imbriqués compris.
 */
export const prefixerFichiers = <T>(valeur: T, apiBase: string): T => {
  if (Array.isArray(valeur)) return valeur.map(v => prefixerFichiers(v, apiBase)) as T
  if (valeur && typeof valeur === 'object') {
    return Object.fromEntries(Object.entries(valeur).map(([cle, v]) => [
      cle,
      CLES_FICHIER.has(cle) && typeof v === 'string' && v.startsWith('/') ? `${apiBase}${v}` : prefixerFichiers(v, apiBase),
    ])) as T
  }
  return valeur
}

export const usePartenariat = () => {
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const entetes = (): Record<string, string> =>
    userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {}

  const appel = async <T>(
    chemin: string,
    options: { method?: 'GET' | 'POST' | 'DELETE', body?: FormData | Record<string, unknown> } = {},
  ): Promise<T | null> => {
    const lancer = () => $fetch<ApiResponse<T>>(`${apiBase}/api${chemin}`, {
      method: options.method ?? 'GET',
      body: options.body,
      headers: entetes(),
    })
    try {
      return prefixerFichiers((await lancer()).data, apiBase)
    }
    catch (e) {
      const statut = (e as { status?: number })?.status ?? (e as { statusCode?: number })?.statusCode
      if (statut === 401 && userStore.accessToken && await refreshAccessToken()) return prefixerFichiers((await lancer()).data, apiBase)
      throw e
    }
  }

  const demanderPartenariat = (d: DemandePartenariat, logo: File | null, document: File | null) => {
    const fd = new FormData()
    for (const [cle, valeur] of Object.entries(d)) {
      if (valeur.trim()) fd.append(cle, valeur.trim())
    }
    if (logo) fd.append('logo', logo)
    if (document) fd.append('document_legal', document)
    return appel<{ id: string, statut: StatutPartenariat }>('/partenariats', { method: 'POST', body: fd })
  }

  const deposerPublicite = (p: NouvellePublicite, image: File | null) => {
    const fd = new FormData()
    fd.append('partenariat_id', p.partenariat_id)
    fd.append('titre', p.titre.trim())
    fd.append('texte', p.texte.trim())
    fd.append('lien_url', p.lien_url.trim())
    if (p.libelle_bouton.trim()) fd.append('libelle_bouton', p.libelle_bouton.trim())
    fd.append('date_debut', p.date_debut)
    fd.append('date_fin', p.date_fin)
    fd.append('toute_afrique', String(p.toute_afrique))
    if (!p.toute_afrique) for (const id of p.pays) fd.append('pays', id)
    if (image) fd.append('image', image)
    return appel<{ id: string }>('/publicites', { method: 'POST', body: fd })
  }

  return {
    listerPartenaires: () => appel<PartenairePublic[]>('/partenaires'),
    mesPartenariats: () => appel<MonPartenariat[]>('/partenariats/miens'),
    demanderPartenariat,
    deposerPublicite,
    retirerPublicite: (id: string) => appel<{ id: string }>(`/publicites/${id}`, { method: 'DELETE' }),
    publicitesDuFil: () => appel<PubliciteFil[]>('/publicites/fil'),
    /** Compte le clic sans retarder l'ouverture du lien. */
    noterClic: (id: string) => {
      const url = `${apiBase}/api/publicites/${id}/clic`
      if (typeof navigator !== 'undefined' && navigator.sendBeacon) navigator.sendBeacon(url)
      else $fetch(url, { method: 'POST' }).catch(() => {})
    },
  }
}
