import { mapperContribution, type ApiContribution } from '~/composables/useGouvernance'
import { prefixerFichiers } from '~/composables/usePartenariat'
import type { EnvieFil, RaisonFil } from '~/utils/filEnvies'
import type { CibleReaction, ResumeReactions, Sobre } from '~/utils/reactionsFil'
import { preparerPublication, type Publication } from '~/composables/usePublications'

/**
 * Le fil d'actualité composé par le serveur (`GET /api/fil`, fil v2 étape 1).
 *
 * Le serveur choisit les cartes, leur ordre et la raison de chacune ; l'écran
 * les monte. Les données d'une carte sont celles que servait déjà la route du
 * module : on leur applique ici la même mise en forme que le composable du
 * module (adresses des fichiers, contribution citoyenne).
 */

export interface RaisonCarteFil {
  cle: RaisonFil
  /** Pays (ISO2 en minuscules), région, code de langue ou prénom de l'ami. */
  valeur?: string
  /** Nom de la langue, quand `valeur` est un code. */
  nom?: string
}

export interface CarteFil {
  cle: string
  /**
   * Composant à monter : codimoi, gouvernance, territoire_partage,
   * element_partage, profil_partage, contribution_partage, video_partage,
   * media_partage, afrolang_direct, avis_recherche, annonce, sabbatique,
   * expert, evenement, mot, jeu, decouvrir, partenaire, application,
   * bienvenue, profil, engager, question, publication.
   */
  genre: string
  sorte: string
  application?: string
  raison?: RaisonCarteFil
  /** Contenu que montre la carte, pour les réactions (un partage vise le contenu partagé). */
  cible?: CibleReaction | null
  /** Ronde sobre : lieu de mémoire ou avis de recherche. */
  sobre?: Sobre | null
  /** Réactions lues à l'instant ; `mien` n'est servi qu'au lecteur. */
  reactions?: ResumeReactions
  donnee?: any
  /** Pays de la carte voisine, pour l'annonce d'un partenaire. */
  voisin?: string | null
}

export interface PageFil {
  cartes: CarteFil[]
  suivant: string | null
  total: number
  par_application?: Record<string, number>
}

export interface ChoixFil {
  envie: EnvieFil
  application: string | null
  q: string | null
}

export const useFil = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()
  const { t } = useI18n()

  const absolue = (url: string | null | undefined) =>
    url && !url.startsWith('http') ? `${apiBase}${url}` : url ?? null

  /** Même mise en forme que le composable de chaque module. */
  const preparer = (c: CarteFil): CarteFil => {
    const d = c.donnee
    if (!d) return c
    switch (c.genre) {
      case 'gouvernance':
        return { ...c, donnee: mapperContribution(d as ApiContribution, apiBase, t) }
      case 'afrolang_direct':
        return { ...c, donnee: { ...d, image_couverture_url: absolue(d.image_couverture_url) } }
      case 'annonce':
        return { ...c, donnee: { ...d, photo_url: absolue(d.photo_url) } }
      case 'sabbatique':
        return { ...c, donnee: { ...d, couverture_url: absolue(d.couverture_url), user: d.user && { ...d.user, photo_url: absolue(d.user.photo_url) } } }
      case 'evenement':
        return { ...c, donnee: { ...d, couverture_url: absolue(d.couverture_url) } }
      case 'partenaire':
        return { ...c, donnee: prefixerFichiers(d, apiBase) }
      case 'publication':
        return { ...c, donnee: preparerPublication(d as Publication, apiBase) }
      case 'decouvrir':
        // Photos des fiches servies par l'API, schémas des Découvertes par le site.
        return { ...c, donnee: { ...d, image_url: d.image_url?.startsWith('/uploads/') ? `${apiBase}${d.image_url}` : d.image_url } }
      default:
        return c
    }
  }

  const lire = async (choix: ChoixFil, apres?: string | null, limite?: number): Promise<PageFil> => {
    const query: Record<string, string | number> = {}
    if (choix.envie !== 'tout') query.envie = choix.envie
    if (choix.application) query.application = choix.application
    if (choix.q) query.q = choix.q
    if (apres) query.apres = apres
    if (limite) query.limite = limite
    const lancer = () => $fetch<{ data: PageFil | null, error?: string }>(`${apiBase}/api/fil`, {
      query,
      headers: userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {},
    })
    let r
    try {
      r = await lancer()
    }
    catch (e) {
      const statut = (e as { status?: number })?.status ?? (e as { statusCode?: number })?.statusCode
      if (statut === 401 && userStore.accessToken && await refreshAccessToken()) r = await lancer()
      else throw e
    }
    const page = r.data ?? { cartes: [], suivant: null, total: 0 }
    return { ...page, cartes: page.cartes.map(preparer) }
  }

  return { lire }
}
