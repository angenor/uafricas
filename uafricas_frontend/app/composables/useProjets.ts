// Composable pour les appels API Projets (financer un projet)
import { useUserStore } from '~/stores/user'

// ──────────────────────────────────────────────────────────────
// Types et interfaces
// ──────────────────────────────────────────────────────────────

export type StatutProjet = 'valide' | 'en_cours' | 'termine' | 'soumis' | 'brouillon' | 'rejete'
export type DeviseProjet = 'XOF' | 'XAF' | 'EUR' | 'USD'

export interface ProjetAuteurAPI {
  uid: string
  nom: string
  prenom: string
  photo_url: string | null
}

export interface ProjetDocumentAPI {
  id: string
  nom: string
  url: string
  type_mime: string | null
}

/** DTO pour un projet dans la liste */
export interface ProjetAPI {
  id: string
  titre: string
  description: string
  organisation: string | null
  pays: string | null
  ville: string | null
  cout_total: number | null
  devise: string
  duree: string
  date_debut_souhaitee: string | null
  statut: StatutProjet
  image_couverture: string | null
  user: ProjetAuteurAPI
  created_at: string
  updated_at: string
}

/** DTO pour le detail d'un projet */
export interface ProjetDetailAPI extends ProjetAPI {
  slug: string | null
  description_organisation: string | null
  site_web: string | null
  contact_email: string | null
  contact_telephone: string | null
  objectifs: string[]
  resultats_attendus: string | null
  activites_programmees: string | null
  echeanciers: string | null
  contribution_autonomisation: string | null
  difficultes_risques: string | null
  documents: ProjetDocumentAPI[]
}

/** Reponse paginee */
export interface ProjetListeAPI {
  projets: ProjetAPI[]
  total: number
  page: number
  par_page: number
  total_pages: number
}

/** Statistiques des projets */
export interface ProjetStatistiquesAPI {
  total: number
  valides: number
  en_cours: number
  termines: number
}

/** Reponse API standardisee */
interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

/** Parametres de filtre pour le listing */
export interface ProjetFiltres {
  recherche?: string
  pays?: string
  budget_max?: number
  duree?: string
  tri?: string
  page?: number
  par_page?: number
}

/** Interface pour les filtres de la page (compatible avec les composants existants) */
export interface FiltresProjetPage {
  pays: string
  budgetMax: string
  duree: string
  recherche: string
  sortBy: string
}

// ──────────────────────────────────────────────────────────────
// Constantes
// ──────────────────────────────────────────────────────────────

// Libellés : les noms de territoire restent ceux de la base (valeur envoyée
// à l'API) ; seules les options génériques portent une clé i18n (`cle`),
// traduite à l'affichage par le composant (jamais de t() au niveau module).
export const PAYS_PROJETS: { value: string; label: string; cle?: string }[] = [
  { value: '', label: 'Tous les territoires', cle: 'projets.filtres.tous_territoires' },
  { value: 'Afrique du Sud', label: 'Afrique du Sud' },
  { value: 'Algérie', label: 'Algérie' },
  { value: 'Bénin', label: 'Bénin' },
  { value: 'Burkina Faso', label: 'Burkina Faso' },
  { value: 'Cameroun', label: 'Cameroun' },
  { value: 'Cap-Vert', label: 'Cap-Vert' },
  { value: 'Comores', label: 'Comores' },
  { value: 'Côte d\'Ivoire', label: 'Côte d\'Ivoire' },
  { value: 'Égypte', label: 'Égypte' },
  { value: 'Éthiopie', label: 'Éthiopie' },
  { value: 'Gabon', label: 'Gabon' },
  { value: 'Gambie', label: 'Gambie' },
  { value: 'Ghana', label: 'Ghana' },
  { value: 'Guinée', label: 'Guinée' },
  { value: 'Kenya', label: 'Kenya' },
  { value: 'Madagascar', label: 'Madagascar' },
  { value: 'Mali', label: 'Mali' },
  { value: 'Maroc', label: 'Maroc' },
  { value: 'Maurice', label: 'Maurice' },
  { value: 'Mauritanie', label: 'Mauritanie' },
  { value: 'Namibie', label: 'Namibie' },
  { value: 'Niger', label: 'Niger' },
  { value: 'Nigeria', label: 'Nigeria' },
  { value: 'RDC', label: 'RDC' },
  { value: 'Rwanda', label: 'Rwanda' },
  { value: 'Sénégal', label: 'Sénégal' },
  { value: 'Tanzanie', label: 'Tanzanie' },
  { value: 'Togo', label: 'Togo' },
  { value: 'Tunisie', label: 'Tunisie' },
]

export const BUDGETS: { value: string; cle: string }[] = [
  { value: '', cle: 'projets.filtres.budgets.tous' },
  { value: '1000000', cle: 'projets.filtres.budgets.moins_1m' },
  { value: '5000000', cle: 'projets.filtres.budgets.moins_5m' },
  { value: '10000000', cle: 'projets.filtres.budgets.moins_10m' },
  { value: '50000000', cle: 'projets.filtres.budgets.moins_50m' },
  { value: '100000000', cle: 'projets.filtres.budgets.moins_100m' },
]

export const DUREES: { value: string; cle: string }[] = [
  { value: '', cle: 'projets.filtres.durees.toutes' },
  { value: 'court', cle: 'projets.filtres.durees.court' },
  { value: 'moyen', cle: 'projets.filtres.durees.moyen' },
  { value: 'long', cle: 'projets.filtres.durees.long' },
]

export const OPTIONS_TRI: { value: string; cle: string }[] = [
  { value: 'recent', cle: 'projets.filtres.tri.recent' },
  { value: 'titre', cle: 'projets.filtres.tri.titre' },
  { value: 'cout_asc', cle: 'projets.filtres.tri.cout_asc' },
  { value: 'cout_desc', cle: 'projets.filtres.tri.cout_desc' },
]

// `cle` : clé i18n du libellé, traduite à l'affichage.
export const STATUTS_LABELS: Record<StatutProjet, { cle: string; color: string }> = {
  valide: { cle: 'projets.statuts.valide', color: 'bg-af-vert/10 text-af-vert' },
  en_cours: { cle: 'projets.statuts.en_cours', color: 'bg-af-indigo/10 text-af-indigo' },
  termine: { cle: 'projets.statuts.termine', color: 'bg-af-fond text-af-encre' },
  soumis: { cle: 'projets.statuts.soumis', color: 'bg-af-or/15 text-af-chocolat' },
  brouillon: { cle: 'projets.statuts.brouillon', color: 'bg-af-chocolat/10 text-af-chocolat' },
  rejete: { cle: 'projets.statuts.rejete', color: 'bg-af-faux/10 text-af-faux' },
}

export const DEVISES_LABELS: Record<DeviseProjet, string> = {
  XOF: 'XOF (FCFA)',
  XAF: 'XAF (FCFA)',
  EUR: 'EUR (€)',
  USD: 'USD ($)',
}

export const DEVISES_FORM: { value: string; cle: string }[] = [
  { value: 'XOF', cle: 'projets.devises.xof' },
  { value: 'XAF', cle: 'projets.devises.xaf' },
  { value: 'EUR', cle: 'projets.devises.eur' },
  { value: 'USD', cle: 'projets.devises.usd' },
]

// Libellé : `t('projets.soumettre.duree_mois', value)` (60 → variante « 5 ans »).
export const DUREES_MOIS_FORM: { value: number; cle: string }[] = [
  { value: 1, cle: 'projets.soumettre.duree_mois' },
  { value: 3, cle: 'projets.soumettre.duree_mois' },
  { value: 6, cle: 'projets.soumettre.duree_mois' },
  { value: 12, cle: 'projets.soumettre.duree_mois' },
  { value: 18, cle: 'projets.soumettre.duree_mois' },
  { value: 24, cle: 'projets.soumettre.duree_mois' },
  { value: 36, cle: 'projets.soumettre.duree_mois' },
  { value: 48, cle: 'projets.soumettre.duree_mois' },
  { value: 60, cle: 'projets.soumettre.duree_mois_5ans' },
]

// ──────────────────────────────────────────────────────────────
// Fonctions utilitaires
// ──────────────────────────────────────────────────────────────

/**
 * Formater un montant avec sa devise (la devise d'origine est conservée,
 * seule la mise en forme suit la locale). `locale` et `nonSpecifie` sont
 * fournis par le composant (`localeIntl`, `t(...)`) ; défauts français.
 */
export const formatCurrency = (
  amount: number | null,
  devise: string = 'XOF',
  locale: string = 'fr-FR',
  nonSpecifie: string = 'Non spécifié',
): string => {
  if (amount === null || amount === undefined) return nonSpecifie
  const symbols: Record<string, string> = { XOF: 'FCFA', XAF: 'FCFA', EUR: '€', USD: '$' }
  return new Intl.NumberFormat(locale, { minimumFractionDigits: 0, maximumFractionDigits: 0 })
    .format(amount) + ' ' + (symbols[devise] || devise)
}

/** Formater une date ISO (`locale` fournie par le composant, défaut français) */
export const formatDate = (dateStr: string, locale: string = 'fr-FR'): string => {
  const date = new Date(dateStr)
  return date.toLocaleDateString(locale, {
    day: 'numeric',
    month: 'long',
    year: 'numeric',
  })
}

/** Obtenir les infos d'un statut (label + couleur) */
export const getStatutInfo = (statut: StatutProjet) => {
  return STATUTS_LABELS[statut] || { cle: '', color: 'bg-af-fond text-af-encre' }
}

/** Obtenir les initiales d'un nom et prenom */
export const getInitiales = (nom?: string, prenom?: string): string => {
  return (prenom?.charAt(0).toUpperCase() || '') + (nom?.charAt(0).toUpperCase() || '')
}

/** Convertir les filtres de la page vers les filtres API */
export const convertirFiltresPageVersAPI = (filtres: FiltresProjetPage): ProjetFiltres => {
  const result: ProjetFiltres = {}
  if (filtres.recherche) result.recherche = filtres.recherche
  if (filtres.pays) result.pays = filtres.pays
  if (filtres.budgetMax) result.budget_max = Number(filtres.budgetMax)
  if (filtres.duree) result.duree = filtres.duree
  // Mapper les noms de tri du mock vers l'API
  const triMap: Record<string, string> = {
    dateCreation: 'recent',
    titre: 'titre',
    coutTotal: 'cout_asc',
    'coutTotal-desc': 'cout_desc',
  }
  if (filtres.sortBy) result.tri = triMap[filtres.sortBy] || 'recent'
  return result
}

// ──────────────────────────────────────────────────────────────
// Composable
// ──────────────────────────────────────────────────────────────

export const useProjets = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()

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
   * Lister les projets avec filtres et pagination
   */
  const listerProjets = async (filtres: ProjetFiltres = {}): Promise<ProjetListeAPI | null> => {
    chargement.value = true
    erreur.value = null

    try {
      const params = new URLSearchParams()
      if (filtres.recherche) params.set('recherche', filtres.recherche)
      if (filtres.pays) params.set('pays', filtres.pays)
      if (filtres.budget_max) params.set('budget_max', String(filtres.budget_max))
      if (filtres.duree) params.set('duree', filtres.duree)
      if (filtres.tri) params.set('tri', filtres.tri)
      if (filtres.page) params.set('page', String(filtres.page))
      if (filtres.par_page) params.set('par_page', String(filtres.par_page))

      const queryString = params.toString()
      const url = `${apiBase}/api/projets${queryString ? `?${queryString}` : ''}`

      const reponse = await $fetch<ApiResponse<ProjetListeAPI>>(url)

      if (!reponse.success || !reponse.data) {
        throw new Error(reponse.error || 'Erreur lors du chargement des projets')
      }

      // Resoudre les URLs d'images
      reponse.data.projets = reponse.data.projets.map(p => ({
        ...p,
        image_couverture: resoudreUrl(p.image_couverture),
        user: {
          ...p.user,
          photo_url: resoudreUrl(p.user.photo_url),
        },
      }))

      return reponse.data
    }
    catch (e: any) {
      const message = e?.data?.error || e?.message || 'Erreur réseau'
      erreur.value = message
      console.error('Erreur listerProjets:', e)
      return null
    }
    finally {
      chargement.value = false
    }
  }

  /**
   * Obtenir un projet par son ID
   */
  const obtenirProjet = async (id: string): Promise<ProjetDetailAPI | null> => {
    chargement.value = true
    erreur.value = null

    try {
      const reponse = await $fetch<ApiResponse<ProjetDetailAPI>>(
        `${apiBase}/api/projets/${id}`,
      )

      if (!reponse.success || !reponse.data) {
        throw new Error(reponse.error || 'Projet non trouvé')
      }

      // Resoudre les URLs
      reponse.data.image_couverture = resoudreUrl(reponse.data.image_couverture)
      if (reponse.data.user.photo_url) {
        reponse.data.user.photo_url = resoudreUrl(reponse.data.user.photo_url)
      }
      if (reponse.data.documents) {
        reponse.data.documents = reponse.data.documents.map(d => ({
          ...d,
          url: resoudreUrl(d.url) || d.url,
        }))
      }

      return reponse.data
    }
    catch (e: any) {
      const message = e?.data?.error || e?.message || 'Erreur réseau'
      erreur.value = message
      console.error('Erreur obtenirProjet:', e)
      return null
    }
    finally {
      chargement.value = false
    }
  }

  /**
   * Creer un projet (multipart pour l'image de couverture)
   */
  const creerProjet = async (
    formData: {
      titre: string
      description: string
      objectifs: string
      nom_organisation?: string
      description_organisation?: string
      site_web?: string
      pays?: string
      ville?: string
      contact_email?: string
      contact_telephone?: string
      cout_total?: number
      devise?: string
      duree_mois?: number
      date_commencement_souhaitee?: string
      resultats_attendus?: string
      activites_programmees?: string
      echeanciers?: string
      contribution_autonomisation?: string
      difficultes_risques?: string
    },
    couvertureFile: File | null,
  ): Promise<ProjetDetailAPI | null> => {
    chargement.value = true
    erreur.value = null

    try {
      const data = new FormData()
      data.append('titre', formData.titre)
      data.append('description', formData.description)
      data.append('objectifs', formData.objectifs)
      if (formData.nom_organisation) data.append('nom_organisation', formData.nom_organisation)
      if (formData.description_organisation) data.append('description_organisation', formData.description_organisation)
      if (formData.site_web) data.append('site_web', formData.site_web)
      if (formData.pays) data.append('pays', formData.pays)
      if (formData.ville) data.append('ville', formData.ville)
      if (formData.contact_email) data.append('contact_email', formData.contact_email)
      if (formData.contact_telephone) data.append('contact_telephone', formData.contact_telephone)
      if (formData.cout_total !== undefined) data.append('cout_total', String(formData.cout_total))
      if (formData.devise) data.append('devise', formData.devise)
      if (formData.duree_mois !== undefined) data.append('duree_mois', String(formData.duree_mois))
      if (formData.date_commencement_souhaitee) data.append('date_commencement_souhaitee', formData.date_commencement_souhaitee)
      if (formData.resultats_attendus) data.append('resultats_attendus', formData.resultats_attendus)
      if (formData.activites_programmees) data.append('activites_programmees', formData.activites_programmees)
      if (formData.echeanciers) data.append('echeanciers', formData.echeanciers)
      if (formData.contribution_autonomisation) data.append('contribution_autonomisation', formData.contribution_autonomisation)
      if (formData.difficultes_risques) data.append('difficultes_risques', formData.difficultes_risques)
      if (couvertureFile) data.append('couverture', couvertureFile)

      const reponse = await $fetch<ApiResponse<ProjetDetailAPI>>(
        `${apiBase}/api/projets`,
        {
          method: 'POST',
          headers: authHeaders(),
          body: data,
        },
      )

      if (!reponse.success || !reponse.data) {
        throw new Error(reponse.error || 'Erreur lors de la création du projet')
      }

      // Resoudre les URLs
      reponse.data.image_couverture = resoudreUrl(reponse.data.image_couverture)
      if (reponse.data.user.photo_url) {
        reponse.data.user.photo_url = resoudreUrl(reponse.data.user.photo_url)
      }

      return reponse.data
    }
    catch (e: any) {
      const message = e?.data?.error || e?.message || 'Erreur réseau'
      erreur.value = message
      console.error('Erreur creerProjet:', e)
      return null
    }
    finally {
      chargement.value = false
    }
  }

  /**
   * Obtenir les statistiques des projets
   */
  const obtenirStatistiques = async (): Promise<ProjetStatistiquesAPI | null> => {
    try {
      const reponse = await $fetch<ApiResponse<ProjetStatistiquesAPI>>(
        `${apiBase}/api/projets/statistiques`,
      )
      if (reponse.success && reponse.data) {
        return reponse.data
      }
      return null
    }
    catch (e: any) {
      console.error('Erreur obtenirStatistiques:', e)
      return null
    }
  }

  return {
    chargement: readonly(chargement),
    erreur: readonly(erreur),
    listerProjets,
    obtenirProjet,
    creerProjet,
    obtenirStatistiques,
  }
}
