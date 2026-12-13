/**
 * Coffre-fort familial (migration 59) : coffres, documents, membres, journal.
 *
 * Un document n'a jamais d'adresse publique : son fichier est demandé avec le
 * jeton du membre, puis affiché depuis un objet local (`URL.createObjectURL`)
 * qu'on libère en fermant la visionneuse.
 */
import { useUserStore } from '~/stores/user'

interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

export type RoleCoffre = 'proprietaire' | 'contributeur' | 'lecteur'

export interface CoffreResume {
  id: string
  nom: string
  description: string | null
  role: RoleCoffre
  proprietaire_nom: string
  nombre_documents: number
  octets_utilises: number
  nombre_membres: number
  created_at: string
}

export interface MembreCoffre {
  utilisateur_id: string
  prenom: string | null
  nom: string | null
  photo_url: string | null
  role: RoleCoffre
  created_at: string
}

export interface CoffreDetail extends CoffreResume {
  quota_octets: number
  membres: MembreCoffre[]
}

export interface DocumentCoffre {
  id: string
  coffre_id: string
  titre: string
  description: string | null
  annee: number | null
  nom_original: string | null
  type_mime: 'application/pdf' | 'image/jpeg' | 'image/png' | 'image/webp'
  taille: number
  personne_id: string | null
  personne_nom: string | null
  depose_par: string
  depose_par_nom: string | null
  created_at: string
}

export interface EntreeJournal {
  id: number
  action: 'consultation' | 'depot' | 'modification' | 'suppression' | 'invitation' | 'role' | 'retrait' | 'depart'
  detail: string | null
  utilisateur_id: string
  utilisateur_nom: string | null
  created_at: string
}

export interface PersonneRattachable {
  id: string
  nom: string
  prenoms: string | null
  naissance_annee: number | null
}

export interface AmiInvitable {
  utilisateur_id: string
  prenom: string | null
  nom: string | null
  photo_url: string | null
}

export const LIBELLES_ROLE: Record<RoleCoffre, string> = {
  proprietaire: 'Propriétaire',
  contributeur: 'Contributeur',
  lecteur: 'Lecteur',
}

export const LIBELLES_JOURNAL: Record<EntreeJournal['action'], string> = {
  consultation: 'a ouvert',
  depot: 'a déposé',
  modification: 'a modifié',
  suppression: 'a retiré',
  invitation: 'a invité',
  role: 'a changé le rôle de',
  retrait: 'a retiré du coffre',
  depart: 'a quitté le coffre',
}

/** Taille lisible : 1,2 Mo, 340 Ko. */
export const tailleLisible = (octets: number): string => {
  if (octets >= 1024 * 1024) return `${(octets / 1024 / 1024).toLocaleString('fr-FR', { maximumFractionDigits: 1 })} Mo`
  return `${Math.max(1, Math.round(octets / 1024))} Ko`
}

export const nomPersonne = (p: { prenoms: string | null, nom: string }) => [p.prenoms, p.nom].filter(Boolean).join(' ')

export const messageErreurCoffre = (e: unknown): string => {
  const brut = (e as { data?: { error?: string } })?.data?.error
  return brut ? brut.replace(/^[A-Za-zé ]+:\s*/, '') : 'Une erreur est survenue. Réessayez.'
}

export const useCoffre = () => {
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const entetes = (): Record<string, string> =>
    userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {}

  /** Appel authentifié, rejoué une fois après renouvellement du jeton. */
  const avecJeton = async <T>(lancer: () => Promise<T>): Promise<T> => {
    try {
      return await lancer()
    }
    catch (e) {
      const statut = (e as { status?: number })?.status ?? (e as { statusCode?: number })?.statusCode
      if (statut === 401 && userStore.accessToken && await refreshAccessToken()) return lancer()
      throw e
    }
  }

  const appel = async <T>(
    chemin: string,
    options: { method?: 'GET' | 'POST' | 'PATCH' | 'DELETE', body?: FormData | Record<string, unknown> } = {},
  ): Promise<T> => {
    const r = await avecJeton(() => $fetch<ApiResponse<T>>(`${apiBase}/api/coffres${chemin}`, {
      method: options.method ?? 'GET',
      body: options.body,
      headers: entetes(),
    }))
    return r.data as T
  }

  const deposer = (coffreId: string, d: { fichier: File, titre: string, description: string, annee: string, personne_id: string }) => {
    const fd = new FormData()
    fd.append('titre', d.titre.trim())
    if (d.description.trim()) fd.append('description', d.description.trim())
    if (d.annee.trim()) fd.append('annee', d.annee.trim())
    if (d.personne_id) fd.append('personne_id', d.personne_id)
    fd.append('fichier', d.fichier)
    return appel<{ id: string }>(`/${coffreId}/documents`, { method: 'POST', body: fd })
  }

  /** Le fichier déchiffré, en objet local à libérer par `URL.revokeObjectURL`. */
  const ouvrirFichier = async (doc: Pick<DocumentCoffre, 'id' | 'coffre_id'>): Promise<string> => {
    const blob = await avecJeton(() => $fetch<Blob>(`${apiBase}/api/coffres/${doc.coffre_id}/documents/${doc.id}/fichier`, {
      headers: entetes(),
      responseType: 'blob',
    }))
    return URL.createObjectURL(blob)
  }

  return {
    mesCoffres: () => appel<{ coffres: CoffreResume[], actif: boolean }>(''),
    creerCoffre: (nom: string, description: string) => appel<{ id: string }>('', { method: 'POST', body: { nom, description } }),
    obtenirCoffre: (id: string) => appel<CoffreDetail>(`/${id}`),
    modifierCoffre: (id: string, nom: string, description: string) => appel<{ id: string }>(`/${id}`, { method: 'PATCH', body: { nom, description } }),
    supprimerCoffre: (id: string) => appel<{ id: string }>(`/${id}`, { method: 'DELETE' }),
    documents: (id: string) => appel<DocumentCoffre[]>(`/${id}/documents`),
    deposer,
    modifierDocument: (coffreId: string, docId: string, d: { titre?: string, description?: string, annee?: number, personne_id?: string, detacher_personne?: boolean }) =>
      appel<{ id: string }>(`/${coffreId}/documents/${docId}`, { method: 'PATCH', body: d }),
    supprimerDocument: (coffreId: string, docId: string) => appel<{ id: string }>(`/${coffreId}/documents/${docId}`, { method: 'DELETE' }),
    ouvrirFichier,
    personnesRattachables: () => appel<PersonneRattachable[]>('/personnes'),
    documentsDePersonne: (personneId: string) => appel<DocumentCoffre[]>(`/personnes/${personneId}/documents`),
    amisInvitables: (id: string) => appel<AmiInvitable[]>(`/${id}/amis`),
    inviter: (id: string, utilisateur_id: string, role: 'lecteur' | 'contributeur') => appel(`/${id}/membres`, { method: 'POST', body: { utilisateur_id, role } }),
    changerRole: (id: string, uid: string, role: 'lecteur' | 'contributeur') => appel(`/${id}/membres/${uid}`, { method: 'PATCH', body: { role } }),
    retirerMembre: (id: string, uid: string) => appel(`/${id}/membres/${uid}`, { method: 'DELETE' }),
    journal: (id: string) => appel<EntreeJournal[]>(`/${id}/journal`),
  }
}
