import type { Animal } from '~/utils/reactionsFil'
import type { ReseauVideo } from '~/utils/liensVideo'

/**
 * Publication libre du fil (`/api/fil/publications`, fil v2 étape 3).
 *
 * Le serveur fixe l'auteur, l'état (relecture des 3 premières), la date et les
 * lecteurs ; il refuse ce qu'on ne peut pas lire par un 404. Le navigateur ne
 * fait que proposer : l'audience choisie et le dernier choix gardé sur l'appareil.
 */

export type Audience = 'public' | 'amis' | 'moi' | 'choix'

export interface ChoixAudience {
  genre: Audience
  cercles: string[]
  personnes: string[]
}

export interface Ami {
  id: string
  prenom: string | null
  nom: string | null
  photo_url: string | null
}

export interface Cercle {
  id: string
  nom: string
  membres: Ami[]
}

export type MediaPublication =
  | { sorte: 'photo', url: string, alt: string | null, largeur: number | null, hauteur: number | null }
  | { sorte: 'video', prete: boolean, duree_ms: number | null, url: string | null, affiche: string | null }
  | { sorte: 'lien', url: string, reseau: ReseauVideo, id: string | null, vertical: boolean }

export interface Publication {
  id: string
  texte: string
  humeur: Animal | null
  pays: { iso2: string, nom: string } | null
  audience: Audience
  etat: 'relecture' | 'publiee' | 'refusee' | 'suspendue'
  created_at: string
  auteur: Ami
  medias: MediaPublication[]
  mentions: { jeton: string, membre: string | null, application: string | null }[]
  tags: { tag: string, libelle: string }[]
  mienne: boolean
}

/** Ce que la fenêtre envoie. `mentions` : celles choisies dans la liste. */
export interface Brouillon {
  texte: string
  humeur: Animal | ''
  pays: string
  audience: ChoixAudience
  photos: { fichier: File, alt: string }[]
  video: File | null
  lien: string
  mentions: { jeton: string, membre?: string, application?: string }[]
}

const CLE_AUDIENCE = 'uafricas_fil_audience'
const AUDIENCE_PAR_DEFAUT: ChoixAudience = { genre: 'public', cercles: [], personnes: [] }

/** Dernier choix d'audience, gardé sur l'appareil (note, partie 5). */
export function audienceGardee(): ChoixAudience {
  if (import.meta.server) return { ...AUDIENCE_PAR_DEFAUT }
  try {
    const a = JSON.parse(localStorage.getItem(CLE_AUDIENCE) || 'null') as ChoixAudience | null
    if (a && ['public', 'amis', 'moi', 'choix'].includes(a.genre)) return { genre: a.genre, cercles: a.cercles ?? [], personnes: a.personnes ?? [] }
  }
  catch { /* valeur illisible : le défaut */ }
  return { ...AUDIENCE_PAR_DEFAUT }
}

export function garderAudience(a: ChoixAudience) {
  if (import.meta.client) localStorage.setItem(CLE_AUDIENCE, JSON.stringify(a))
}

/** Adresses des fichiers rendues absolues (servies par l'API). */
export function preparerPublication(p: Publication, apiBase: string): Publication {
  const absolue = (u: string | null) => (u && u.startsWith('/') ? `${apiBase}${u}` : u)
  return {
    ...p,
    auteur: { ...p.auteur, photo_url: absolue(p.auteur.photo_url) },
    medias: p.medias.map((m) =>
      m.sorte === 'photo' ? { ...m, url: absolue(m.url)! }
        : m.sorte === 'video' ? { ...m, url: absolue(m.url), affiche: absolue(m.affiche) }
          : m),
  }
}

export const usePublications = () => {
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()
  const { t } = useI18n()

  const entetes = (): Record<string, string> =>
    userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {}

  /** Message du serveur sans son préfixe technique (« Validation: … »). */
  const message = (e: unknown, repli: string) => {
    const brut = (e as { data?: { error?: string } })?.data?.error ?? ''
    return brut.replace(/^[^:]{1,30}:\s*/, '') || repli
  }

  const appel = async <T>(methode: 'GET' | 'POST' | 'PUT' | 'DELETE', chemin: string, corps?: object, query?: Record<string, string>): Promise<T> => {
    const lancer = () => $fetch<{ data: T }>(`${apiBase}/api${chemin}`, {
      method: methode,
      query,
      // Nginx de production refuse un envoi sans corps : `{}` à défaut.
      body: methode === 'GET' ? undefined : corps ?? {},
      headers: entetes(),
    })
    try {
      return (await lancer()).data
    }
    catch (e) {
      const statut = (e as { status?: number })?.status ?? (e as { statusCode?: number })?.statusCode
      if (statut === 401 && await refreshAccessToken()) return (await lancer()).data
      throw new Error(message(e, t('accueil.publier.erreurs.envoi')))
    }
  }

  /**
   * Publie. `XMLHttpRequest` et non `$fetch` : une vidéo de 200 Mo sur un réseau
   * mobile demande une progression, que `fetch` ne donne pas.
   */
  const publier = async (b: Brouillon, surProgression: (pourcent: number) => void): Promise<Publication> => {
    // Le jeton vit 15 minutes : le renouveler avant un envoi qui peut durer.
    if (b.video || b.photos.length) await refreshAccessToken()
    const corps = new FormData()
    corps.append('texte', b.texte)
    if (b.humeur) corps.append('humeur', b.humeur)
    if (b.pays) corps.append('pays', b.pays)
    corps.append('audience', b.audience.genre)
    if (b.audience.genre === 'choix') {
      corps.append('cercles', b.audience.cercles.join(','))
      corps.append('personnes', b.audience.personnes.join(','))
    }
    if (b.mentions.length) corps.append('mentions', JSON.stringify(b.mentions))
    if (b.lien) corps.append('lien', b.lien)
    b.photos.forEach((p, i) => { if (p.alt.trim()) corps.append(`alt_${i}`, p.alt.trim()) })
    for (const p of b.photos) corps.append('photo', p.fichier)
    if (b.video) corps.append('video', b.video)

    const publication = await new Promise<Publication>((resolve, reject) => {
      const xhr = new XMLHttpRequest()
      xhr.open('POST', `${apiBase}/api/fil/publications`)
      for (const [cle, valeur] of Object.entries(entetes())) xhr.setRequestHeader(cle, valeur)
      xhr.upload.onprogress = (e) => {
        if (e.lengthComputable) surProgression(Math.floor((e.loaded / e.total) * 100))
      }
      xhr.onerror = () => reject(new Error(t('accueil.publier.erreurs.envoi')))
      xhr.onload = () => {
        let r: { data?: Publication, error?: string } = {}
        try { r = JSON.parse(xhr.responseText) }
        catch { /* réponse du serveur web (413…), sans JSON */ }
        if (xhr.status >= 200 && xhr.status < 300 && r.data) return resolve(r.data)
        if (xhr.status === 413) return reject(new Error(t('accueil.publier.erreurs.trop_lourd')))
        reject(new Error((r.error ?? '').replace(/^[^:]{1,30}:\s*/, '') || t('accueil.publier.erreurs.envoi')))
      }
      xhr.send(corps)
    })
    garderAudience(b.audience)
    return preparerPublication(publication, apiBase)
  }

  return {
    publier,
    retirer: (id: string) => appel<object>('DELETE', `/fil/publications/${id}`),
    signaler: (id: string, motif: string) => appel<{ message: string }>('POST', `/fil/publications/${id}/signaler`, { motif }),
    amis: (q: string) => appel<Ami[]>('GET', '/fil/suggestions', undefined, { sorte: 'amis', q }),
    motsCles: (q: string) => appel<{ tag: string, libelle: string }[]>('GET', '/fil/suggestions', undefined, { sorte: 'tags', q }),
    cercles: () => appel<Cercle[]>('GET', '/moi/cercles'),
    creerCercle: (nom: string, membres: string[]) => appel<{ id: string }>('POST', '/moi/cercles', { nom, membres }),
    modifierCercle: (id: string, nom: string, membres: string[]) => appel<{ id: string }>('PUT', `/moi/cercles/${id}`, { nom, membres }),
    supprimerCercle: (id: string) => appel<object>('DELETE', `/moi/cercles/${id}`),
  }
}
