// Composable pour les appels API Africantives (initiatives africaines)
import { useUserStore } from '~/stores/user'

// ──────────────────────────────────────────────────────────────
// Types et interfaces
// ──────────────────────────────────────────────────────────────

export interface AfricantiveAuteur {
  uid: string
  nom: string
  prenom: string
  email: string
}

export interface AfricantiveAuteurDetail extends AfricantiveAuteur {
  photo_url: string | null
}

/** DTO correspondant a AfricantiveResponse du backend */
export interface AfricantiveAPI {
  id: string
  titre: string
  slug: string | null
  description: string
  image_couverture_url: string | null
  domaine: string | null
  pays: string | null
  ville: string | null
  user: AfricantiveAuteur
  created_at: string
  updated_at: string
}

/** DTO pour le detail */
export interface AfricantiveDetailAPI {
  id: string
  titre: string
  slug: string | null
  description: string
  image_couverture_url: string | null
  domaine: string | null
  domaine_slug: string | null
  pays: string | null
  ville: string | null
  site_web_url: string | null
  lien_reseau_social: string | null
  contact1_courriel: string | null
  contact1_telephone: string | null
  contact1_adresse: string | null
  contact2_courriel: string | null
  contact2_telephone: string | null
  contact2_adresse: string | null
  user: AfricantiveAuteurDetail
  created_at: string
  updated_at: string
}

/** Reponse paginee */
export interface AfricantiveListeAPI {
  africantives: AfricantiveAPI[]
  total: number
  page: number
  par_page: number
  total_pages: number
}

/** Reponse API standardisee */
interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

/** Parametres de filtre pour le listing */
export interface AfricantiveFiltres {
  recherche?: string
  domaine?: string
  pays?: string
  tri?: string
  page?: number
  par_page?: number
}

// ──────────────────────────────────────────────────────────────
// Constantes
// ──────────────────────────────────────────────────────────────

/** `label` : libellé français historique ; `cle` : clé i18n à traduire à l'affichage. */
export const DOMAINES_AFRICANTIVES: { value: string; label: string; cle: string }[] = [
  { value: '', label: 'Tous les domaines', cle: 'africantives.domaines.tous' },
  { value: 'Agriculture', label: 'Agriculture', cle: 'africantives.domaines.agriculture' },
  { value: 'Technologie', label: 'Technologie', cle: 'africantives.domaines.technologie' },
  { value: 'Éducation', label: 'Éducation', cle: 'africantives.domaines.education' },
  { value: 'Santé', label: 'Santé', cle: 'africantives.domaines.sante' },
  { value: 'Énergie', label: 'Énergie', cle: 'africantives.domaines.energie' },
  { value: 'Environnement', label: 'Environnement', cle: 'africantives.domaines.environnement' },
  { value: 'Finance', label: 'Finance', cle: 'africantives.domaines.finance' },
  { value: 'Culture', label: 'Culture', cle: 'africantives.domaines.culture' },
  { value: 'Transport', label: 'Transport', cle: 'africantives.domaines.transport' },
  { value: 'Commerce', label: 'Commerce', cle: 'africantives.domaines.commerce' },
  { value: 'Associations de diaspora', label: 'Associations de diaspora', cle: 'africantives.domaines.diaspora' },
  { value: 'Transfert d\'argent', label: 'Transfert d\'argent', cle: 'africantives.domaines.transfert_argent' },
  { value: 'Investissements en Afrique', label: 'Investissements en Afrique', cle: 'africantives.domaines.investissements' },
  { value: 'Réseautage professionnel', label: 'Réseautage professionnel', cle: 'africantives.domaines.reseautage' },
  { value: 'Intégration dans les pays d\'accueil', label: 'Intégration dans les territoires d\'accueil', cle: 'africantives.domaines.integration' },
  { value: 'Associations de solidarité et de développement en Afrique', label: 'Associations de solidarité et de développement en Afrique', cle: 'africantives.domaines.solidarite' },
  { value: 'Innovations', label: 'Innovations', cle: 'africantives.domaines.innovations' },
  { value: 'Entrepreneuriat', label: 'Entrepreneuriat', cle: 'africantives.domaines.entrepreneuriat' },
  { value: 'Union des africains', label: 'Union des africains', cle: 'africantives.domaines.union' },
  { value: 'Autre', label: 'Autre', cle: 'africantives.domaines.autre' },
]

export const PAYS_AFRICAINS = [
  'Afrique du Sud',
  'Algérie',
  'Bénin',
  'Burkina Faso',
  'Cameroun',
  'Cap-Vert',
  'Comores',
  'Côte d\'Ivoire',
  'Égypte',
  'Éthiopie',
  'Gabon',
  'Gambie',
  'Ghana',
  'Guinée',
  'Kenya',
  'Madagascar',
  'Mali',
  'Maroc',
  'Maurice',
  'Mauritanie',
  'Namibie',
  'Niger',
  'Nigeria',
  'RDC',
  'Rwanda',
  'Sénégal',
  'Tanzanie',
  'Togo',
  'Tunisie',
]

// ──────────────────────────────────────────────────────────────
// Fonctions utilitaires
// ──────────────────────────────────────────────────────────────

/** Tronquer une description pour l'affichage en carte */
export const tronquerDescription = (text: string, maxLength: number = 120): string => {
  if (text.length <= maxLength) return text
  return text.substring(0, maxLength).trim() + '...'
}

// ──────────────────────────────────────────────────────────────
// Composable
// ──────────────────────────────────────────────────────────────

export const useAfricantives = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const { t } = useI18n()

  const chargement = ref(false)
  const erreur = ref<string | null>(null)

  const authHeaders = (): Record<string, string> => {
    if (userStore.accessToken) {
      return { Authorization: `Bearer ${userStore.accessToken}` }
    }
    return {}
  }

  /** Prefixer les URLs relatives d'images avec l'URL du backend */
  const resoudreUrl = (url: string | null): string | null => {
    if (!url) return null
    if (url.startsWith('http')) return url
    return `${apiBase}${url}`
  }

  /**
   * Lister les africantives avec filtres et pagination
   */
  const listerAfricantives = async (filtres: AfricantiveFiltres = {}): Promise<AfricantiveListeAPI | null> => {
    chargement.value = true
    erreur.value = null

    try {
      const params = new URLSearchParams()
      if (filtres.recherche) params.set('recherche', filtres.recherche)
      if (filtres.domaine) params.set('domaine', filtres.domaine)
      if (filtres.pays) params.set('pays', filtres.pays)
      if (filtres.tri) params.set('tri', filtres.tri)
      if (filtres.page) params.set('page', String(filtres.page))
      if (filtres.par_page) params.set('par_page', String(filtres.par_page))

      const queryString = params.toString()
      const url = `${apiBase}/api/africantives${queryString ? `?${queryString}` : ''}`

      const reponse = await $fetch<ApiResponse<AfricantiveListeAPI>>(url)

      if (!reponse.success || !reponse.data) {
        throw new Error(reponse.error || t('africantives.erreurs.chargement'))
      }

      // Resoudre les URLs d'images
      reponse.data.africantives = reponse.data.africantives.map(a => ({
        ...a,
        image_couverture_url: resoudreUrl(a.image_couverture_url),
      }))

      return reponse.data
    }
    catch (e: any) {
      const message = e?.data?.error || e?.message || t('africantives.erreurs.reseau')
      erreur.value = message
      console.error('Erreur listerAfricantives:', e)
      return null
    }
    finally {
      chargement.value = false
    }
  }

  /**
   * Obtenir une africantive par son ID
   */
  const obtenirAfricantive = async (id: string): Promise<AfricantiveDetailAPI | null> => {
    chargement.value = true
    erreur.value = null

    try {
      const reponse = await $fetch<ApiResponse<AfricantiveDetailAPI>>(
        `${apiBase}/api/africantives/${id}`,
      )

      if (!reponse.success || !reponse.data) {
        throw new Error(reponse.error || t('africantives.erreurs.introuvable'))
      }

      // Resoudre les URLs d'images
      reponse.data.image_couverture_url = resoudreUrl(reponse.data.image_couverture_url)
      if (reponse.data.user.photo_url) {
        reponse.data.user.photo_url = resoudreUrl(reponse.data.user.photo_url)
      }

      return reponse.data
    }
    catch (e: any) {
      const message = e?.data?.error || e?.message || t('africantives.erreurs.reseau')
      erreur.value = message
      console.error('Erreur obtenirAfricantive:', e)
      return null
    }
    finally {
      chargement.value = false
    }
  }

  /**
   * Creer une africantive (multipart pour l'image de couverture)
   */
  const creerAfricantive = async (
    formData: {
      titre: string
      description: string
      domaine?: string
      domaine_autre?: string
      pays?: string
      ville?: string
      site_web_url?: string
      lien_reseau_social?: string
      contact1_courriel?: string
      contact1_telephone?: string
      contact1_adresse?: string
      contact2_courriel?: string
      contact2_telephone?: string
      contact2_adresse?: string
    },
    couvertureFile: File | null,
  ): Promise<AfricantiveDetailAPI | null> => {
    chargement.value = true
    erreur.value = null

    try {
      const data = new FormData()
      data.append('titre', formData.titre)
      data.append('description', formData.description)
      if (formData.domaine) data.append('domaine', formData.domaine)
      if (formData.domaine_autre) data.append('domaine_autre', formData.domaine_autre)
      if (formData.pays) data.append('pays', formData.pays)
      if (formData.ville) data.append('ville', formData.ville)
      if (formData.site_web_url) data.append('site_web_url', formData.site_web_url)
      if (formData.lien_reseau_social) data.append('lien_reseau_social', formData.lien_reseau_social)
      if (formData.contact1_courriel) data.append('contact1_courriel', formData.contact1_courriel)
      if (formData.contact1_telephone) data.append('contact1_telephone', formData.contact1_telephone)
      if (formData.contact1_adresse) data.append('contact1_adresse', formData.contact1_adresse)
      if (formData.contact2_courriel) data.append('contact2_courriel', formData.contact2_courriel)
      if (formData.contact2_telephone) data.append('contact2_telephone', formData.contact2_telephone)
      if (formData.contact2_adresse) data.append('contact2_adresse', formData.contact2_adresse)
      if (couvertureFile) data.append('couverture', couvertureFile)

      const reponse = await $fetch<ApiResponse<AfricantiveDetailAPI>>(
        `${apiBase}/api/africantives`,
        {
          method: 'POST',
          headers: authHeaders(),
          body: data,
        },
      )

      if (!reponse.success || !reponse.data) {
        throw new Error(reponse.error || t('africantives.erreurs.creation'))
      }

      // Resoudre les URLs d'images
      reponse.data.image_couverture_url = resoudreUrl(reponse.data.image_couverture_url)
      if (reponse.data.user.photo_url) {
        reponse.data.user.photo_url = resoudreUrl(reponse.data.user.photo_url)
      }

      return reponse.data
    }
    catch (e: any) {
      const message = e?.data?.error || e?.message || t('africantives.erreurs.reseau')
      erreur.value = message
      console.error('Erreur creerAfricantive:', e)
      return null
    }
    finally {
      chargement.value = false
    }
  }

  /**
   * Lister les domaines disponibles
   */
  const listerDomaines = async (): Promise<string[]> => {
    try {
      const reponse = await $fetch<ApiResponse<string[]>>(
        `${apiBase}/api/africantives/domaines`,
      )
      return reponse.success && reponse.data ? reponse.data : []
    }
    catch {
      return []
    }
  }

  /**
   * Lister les pays avec des africantives
   */
  const listerPays = async (): Promise<string[]> => {
    try {
      const reponse = await $fetch<ApiResponse<string[]>>(
        `${apiBase}/api/africantives/pays`,
      )
      return reponse.success && reponse.data ? reponse.data : []
    }
    catch {
      return []
    }
  }

  return {
    chargement: readonly(chargement),
    erreur: readonly(erreur),
    listerAfricantives,
    obtenirAfricantive,
    creerAfricantive,
    listerDomaines,
    listerPays,
  }
}
