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
  /** « moi » : le document n'est visible que de la personne qui l'a déposé. */
  acces: 'moi' | 'famille'
  rayon: 'photo' | 'histoire' | 'papier' | null
  /** Proposé par un invité, pas encore rangé par la famille. */
  en_attente: boolean
}

export interface EtatCode {
  code: boolean
  bloque_jusqua: string | null
  actif: boolean
  resume: Record<'photo' | 'histoire' | 'papier', number>
}

export interface AccesRecu {
  id: string
  nom: string
  droit: 'voir' | 'ajouter'
  expire_at: string | null
  coffre: string
  par: string | null
  pret: boolean
}

export interface AccesDonne {
  id: string
  nom: string
  droit: 'voir' | 'ajouter'
  expire_at: string | null
  le: string
  document: string | null
  personne: string | null
  ouvert_le: string | null
  compte: string | null
}

export interface EntreeJournal {
  id: number
  action: 'consultation' | 'depot' | 'modification' | 'suppression' | 'invitation' | 'role' | 'retrait' | 'depart' | 'restauration' | 'acces_cree' | 'acces_coupe' | 'acces_ouvert'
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
  suppression: 'a mis à la corbeille',
  invitation: 'a invité',
  role: 'a changé le rôle de',
  retrait: 'a retiré du coffre',
  depart: 'a quitté le coffre',
  restauration: 'a repris de la corbeille',
  acces_cree: 'a donné un accès à',
  acces_coupe: 'a coupé l’accès de',
  acces_ouvert: 'est entré avec le code de',
}

/** Un coffre fermé à clé répond ainsi tant que son code n'est pas entré. */
export const coffreFerme = (e: unknown) => ((e as { data?: { error?: string } })?.data?.error ?? '').includes('COFFRE_FERME')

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

  // Le jeton d'ouverture (30 minutes) reste en mémoire : recharger la page referme le coffre.
  const ouverture = useState<{ jeton: string, expire: number, membre: string } | null>('coffre-ouverture', () => null)
  const estOuvert = () => !!ouverture.value && ouverture.value.membre === userStore.user?.id && ouverture.value.expire * 1000 > Date.now()

  const entetes = (): Record<string, string> => ({
    ...(userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {}),
    ...(estOuvert() ? { 'x-coffre-ouverture': ouverture.value!.jeton } : {}),
  })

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

  const deposer = (coffreId: string, d: { fichier: File, titre: string, description: string, annee: string, personne_id: string, rayon?: string, acces?: string }) => {
    const fd = new FormData()
    fd.append('titre', d.titre.trim())
    if (d.description.trim()) fd.append('description', d.description.trim())
    if (d.annee.trim()) fd.append('annee', d.annee.trim())
    if (d.personne_id) fd.append('personne_id', d.personne_id)
    if (d.rayon) fd.append('rayon', d.rayon)
    if (d.acces) fd.append('acces', d.acces)
    fd.append('fichier', d.fichier)
    return appel<{ id: string }>(`/${coffreId}/documents`, { method: 'POST', body: fd })
  }

  /** Le fichier déchiffré, en objet local à libérer par `URL.revokeObjectURL`. */
  const ouvrirFichier = (doc: Pick<DocumentCoffre, 'id' | 'coffre_id'>) => fichierDe(`/${doc.coffre_id}/documents/${doc.id}/fichier`)
  const fichierDe = async (chemin: string): Promise<string> => {
    const blob = await avecJeton(() => $fetch<Blob>(`${apiBase}/api/coffres${chemin}`, {
      headers: entetes(),
      responseType: 'blob',
    }))
    return URL.createObjectURL(blob)
  }

  // ── Code du membre, accès donnés par un code (migration 103) ─────────────
  const garderOuverture = (o: { jeton: string, expire: number }) => { ouverture.value = { ...o, membre: userStore.user?.id ?? '' } }
  const poserCode = async (code: string, mot_de_passe?: string) =>
    garderOuverture(await appel('/code', { method: 'POST', body: { code, mot_de_passe } }))
  const ouvrir = async (code: string) => garderOuverture(await appel('/ouvrir', { method: 'POST', body: { code } }))
  const deposerInvite = (acces: string, fichier: File) => {
    const fd = new FormData()
    fd.append('titre', fichier.name.replace(/\.\w+$/, '').slice(0, 200) || 'Photo')
    fd.append('fichier', fichier)
    return appel<{ id: string }>(`/acces/${acces}/documents`, { method: 'POST', body: fd })
  }

  return {
    estOuvert,
    fermer: () => { ouverture.value = null },
    etatCode: () => appel<EtatCode>('/code'),
    poserCode,
    ouvrir,
    accesRecus: () => appel<AccesRecu[]>('/acces'),
    entrerAvecCode: (code: string) => appel<AccesRecu>('/acces/entrer', { method: 'POST', body: { code } }),
    documentsInvite: (acces: string) => appel<{ acces: AccesRecu, documents: DocumentCoffre[] }>(`/acces/${acces}/documents`),
    fichierInvite: (acces: string, doc: string) => fichierDe(`/acces/${acces}/documents/${doc}/fichier`),
    deposerInvite,
    accesDonnes: (id: string) => appel<AccesDonne[]>(`/${id}/acces`),
    donnerAcces: (id: string, d: { nom: string, ajouter: boolean, document_id: string | null, personne_id: string | null, heures: number | null }) =>
      appel<{ id: string, code: string, nom: string, expire_at: string | null }>(`/${id}/acces`, { method: 'POST', body: d }),
    couperAcces: (id: string, acces: string) => appel(`/${id}/acces/${acces}`, { method: 'DELETE' }),
    corbeille: (id: string) => appel<{ id: string, titre: string, supprime_le: string, efface_le: string }[]>(`/${id}/corbeille`),
    reprendre: (id: string, doc: string, quoi: 'restaurer' | 'accepter') => appel(`/${id}/documents/${doc}/${quoi}`, { method: 'POST', body: {} }),
    direJournal: (j: EntreeJournal) => [LIBELLES_JOURNAL[j.action], j.detail && `« ${j.detail} »`].filter(Boolean).join(' '),
    mesCoffres: () => appel<{ coffres: CoffreResume[], actif: boolean }>(''),
    creerCoffre: (nom: string, description: string) => appel<{ id: string }>('', { method: 'POST', body: { nom, description } }),
    obtenirCoffre: (id: string) => appel<CoffreDetail>(`/${id}`),
    modifierCoffre: (id: string, nom: string, description: string) => appel<{ id: string }>(`/${id}`, { method: 'PATCH', body: { nom, description } }),
    supprimerCoffre: (id: string) => appel<{ id: string }>(`/${id}`, { method: 'DELETE' }),
    documents: (id: string) => appel<DocumentCoffre[]>(`/${id}/documents`),
    deposer,
    modifierDocument: (coffreId: string, docId: string, d: { titre?: string, description?: string, annee?: number, personne_id?: string | null, detacher_personne?: boolean, acces?: string, rayon?: string }) =>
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
