// Composable pour les appels API du Marche Africain
import { useUserStore } from '~/stores/user'

// ── Interfaces correspondant aux DTOs backend ─────────────────

/** Auteur d'une annonce */
export interface AnnonceAuteurAPI {
  uid: string
  nom: string
  prenom: string
  email: string
  /** Numero de telephone verifie par OTP */
  telephone_verifie?: boolean
  /** Piece d'identite verifiee */
  documents_verifie?: boolean
  /** Compte valide/actif par l'administration */
  compte_valide?: boolean
}

/** Media d'une annonce */
export interface AnnonceMediaAPI {
  id: string
  media_url: string
  type_mime: string | null
  est_principale: boolean
  ordre: number
}

export type SensAnnonce = 'offre' | 'demande'

/** Filière servie avec une annonce. */
export interface FiliereAnnonceAPI {
  id: string
  slug: string
  nom: string
}

/** Annonce dans la liste */
export interface AnnonceAPI {
  /** « offre » = Je vends, « demande » = Je cherche (migration 63). */
  sens?: SensAnnonce
  /** Filière de la ZLECAf de l'annonce. */
  filiere?: FiliereAnnonceAPI | null
  /** L'auteur tient une fiche publiée de l'annuaire AfroZMarket. */
  vendeur_verifie?: boolean
  id: string
  titre: string
  slug: string | null
  description: string
  type_echange: string
  categorie: string
  /** Secteur d'activité résolu (référentiel ou libellé libre), si renseigné */
  secteur?: string | null
  condition_article: string
  prix: number
  devise: string
  prix_negociable: boolean
  pays: string
  /** Code ISO2 du premier pays ciblé. */
  pays_iso?: string | null
  ville: string | null
  tel: string | null
  photo_url: string | null
  quantite: number | null
  nombre_vues: number
  user: AnnonceAuteurAPI
  created_at: string
  updated_at: string
}

/** Annonce detail (enrichie) */
export interface AnnonceDetailAPI {
  /** « offre » = Je vends, « demande » = Je cherche (migration 63). */
  sens?: SensAnnonce
  /** Filière de la ZLECAf de l'annonce. */
  filiere?: FiliereAnnonceAPI | null
  /** L'auteur tient une fiche publiée de l'annuaire AfroZMarket. */
  vendeur_verifie?: boolean
  id: string
  titre: string
  slug: string | null
  description: string
  type_echange: string
  categorie: string
  /** Secteur d'activité résolu (référentiel ou libellé libre), si renseigné */
  secteur?: string | null
  /** Identifiant du secteur de référence (null si « Autre ») */
  secteur_id?: string | null
  /** Libellé libre saisi quand l'auteur a choisi « Autre » */
  secteur_autre?: string | null
  condition_article: string
  prix: number
  devise: string
  prix_negociable: boolean
  pays: string[]
  ville: string | null
  adresse: string | null
  longitude: number | null
  latitude: number | null
  type_contact: string
  contact_info: string | null
  type_annonceur: string
  nom_entreprise: string | null
  contact_telephone: string | null
  contact_email: string | null
  contact_adresse: string | null
  site_web_url: string | null
  quantite: number | null
  nombre_vues: number
  medias: AnnonceMediaAPI[]
  photo_url: string | null
  user: AnnonceAuteurAPI
  created_at: string
  updated_at: string
}

/** Reponse paginee */
export interface AnnonceListeAPI {
  annonces: AnnonceAPI[]
  total: number
  page: number
  par_page: number
  total_pages: number
}

/** Item « Mes annonces » (annonce + etat propriétaire) */
export interface MesAnnonceItemAPI {
  /** « offre » = Je vends, « demande » = Je cherche (migration 63). */
  sens?: SensAnnonce
  /** Filière de la ZLECAf de l'annonce. */
  filiere?: FiliereAnnonceAPI | null
  /** L'auteur tient une fiche publiée de l'annuaire AfroZMarket. */
  vendeur_verifie?: boolean
  id: string
  titre: string
  slug: string | null
  description: string
  type_echange: string
  categorie: string
  condition_article: string
  prix: number
  devise: string
  prix_negociable: boolean
  pays: string
  /** Code ISO2 du premier pays ciblé. */
  pays_iso?: string | null
  ville: string | null
  photo_url: string | null
  quantite: number | null
  nombre_vues: number
  nombre_medias: number
  etat: string
  user: AnnonceAuteurAPI
  created_at: string
  updated_at: string
}

/** Reponse paginee « Mes annonces » */
export interface MesAnnoncesListeAPI {
  annonces: MesAnnonceItemAPI[]
  total: number
  page: number
  par_page: number
  total_pages: number
}

/** Catégorie du marché (contexte 'annonce') */
export interface CategorieAnnonceAPI {
  id: string
  nom: string
  slug: string
  icone: string | null
}

/** Secteur d'activité (référentiel shared.domaine_secteur) */
export interface SecteurAnnonceAPI {
  id: string
  nom: string
  slug: string
  icone: string | null
}

/** Territoire (pays) pour le sélecteur */
export interface PaysAPI {
  id: string
  nom: string
  code_iso2?: string | null
  code_iso3?: string | null
  continent?: string | null
}

/** Résultat d'un contact d'annonce */
export interface ContactResultAPI {
  conversation_id: string
  ami_id: string
  message: {
    id: string
    expediteur_id: string
    contenu: string | null
    supprime: boolean
    created_at: string
    lu_at: string | null
  }
}

/** Données du formulaire de publication / édition d'annonce */
export interface CreerAnnonceForm {
  titre: string
  description: string
  typeEchange: TypeEchange
  categorieId: string
  /** UUID du secteur de référence, ou 'autre' pour saisir un libellé libre, ou '' si aucun */
  secteurId?: string
  /** Libellé libre du secteur lorsque secteurId === 'autre' */
  secteurAutre?: string
  conditionArticle?: string
  prix?: number | null
  devise?: Devise
  prixNegociable?: boolean
  ville?: string
  adresse?: string
  longitude?: number | null
  latitude?: number | null
  quantite?: number
  paysIds: string[]
  photos: File[]
  typeAnnonceur?: 'particulier' | 'entreprise'
  nomEntreprise?: string
  contactTelephone?: string
  contactEmail?: string
  contactAdresse?: string
  siteWebUrl?: string
  sens?: SensAnnonce
  /** Identifiant de la filière, '' pour aucune. */
  filiereId?: string
}

/** Reponse API standardisee */
interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

/** Parametres de filtre pour le listing */
export interface AnnonceFiltres {
  recherche?: string
  type_operation?: string
  categorie?: string
  prix_min?: number
  prix_max?: number
  /** Code ISO2 du pays. */
  pays?: string
  ville?: string
  /** Slug de la filière. */
  filiere?: string
  sens?: SensAnnonce
  tri?: string
  page?: number
  par_page?: number
}

// ── Types frontend ────────────────────────────────────────────

export type TypeEchange = 'Vente' | 'Troc' | 'Don' | "Opportunité d'investissement"

/**
 * Habillage de la pastille de type d'échange. UNE SEULE définition : la carte
 * de la liste et la page de détail l'affichaient chacune avec ses propres
 * couleurs, et rien ne les tenait accordées.
 *
 * Les quatre types restent visuellement distincts sur la seule palette de la
 * refonte. Deux teintes seulement y sont disponibles pour un badge — `af-live`
 * est réservé à la pastille de direct —, la quatrième lecture vient donc du
 * remplissage : plein pour ce qui engage de l'argent, contour pour le reste.
 *
 * Aucun n'est blanc sans contour : posée sur le repli d'image, lui-même
 * `af-fond` (#F5F5F5), l'ancienne pastille « Vente » en blanc sur gris très
 * clair était illisible.
 */
export function classeTypeEchange(type: string): string {
  switch (type as TypeEchange) {
    case 'Vente':
      return 'bg-af-chocolat text-white'
    case "Opportunité d'investissement":
      return 'border border-af-chocolat bg-af-surface text-af-chocolat'
    case 'Troc':
      return 'bg-af-vert text-white'
    case 'Don':
      return 'border border-af-vert bg-af-surface text-af-vert'
    default:
      return 'border border-af-bordure bg-af-surface text-af-corps'
  }
}
/**
 * SLUGS du référentiel `shared.categorie`, contexte 'annonce' (03b), et non
 * les noms affichés. Le backend accepte `c.nom = $2 OR c.slug = $2` : passer
 * par le slug rend le filtre insensible aux accents et à la casse — la clé
 * « Electronique » ne pouvait matcher ni « Électronique » ni « electronique »,
 * et ce filtre-là ne renvoyait jamais rien.
 */
export type Categorie =
  | 'annonce-agriculture'
  | 'annonce-informatique'
  | 'annonce-immobilier'
  | 'annonce-voitures'
  | 'annonce-electronique'
  | 'annonce-formation'
export type Devise = 'XOF' | 'EUR' | 'NGN' | 'USD'

/** Interface des filtres cote UI (reprend le format du mock) */
export interface FiltresAnnonce {
  categorie: Categorie | 'Tout'
  typesEchange: TypeEchange[]
  prixMin: number | null
  prixMax: number | null
  recherche: string
  tri: 'recent' | 'price-asc' | 'price-desc'
}

// ── Constantes ────────────────────────────────────────────────

// `label` porte une CLÉ i18n (jamais de t() au niveau module) : la traduire à
// l'affichage avec `t(cat.label)`.
export const CATEGORIES: { key: Categorie | 'Tout'; label: string }[] = [
  { key: 'Tout', label: 'marche.categories.tout' },
  { key: 'annonce-agriculture', label: 'marche.categories.agriculture' },
  { key: 'annonce-informatique', label: 'marche.categories.informatique' },
  { key: 'annonce-immobilier', label: 'marche.categories.immobilier' },
  { key: 'annonce-voitures', label: 'marche.categories.voitures' },
  { key: 'annonce-electronique', label: 'marche.categories.electronique' },
  { key: 'annonce-formation', label: 'marche.categories.formation' },
]

export const TYPES_ECHANGE: { value: TypeEchange; label: string; color: string }[] = [
  { value: 'Vente', label: 'marche.types.vente', color: 'bg-white/90 text-af-corps' },
  { value: 'Troc', label: 'marche.types.troc', color: 'bg-af-indigo/90 text-af-indigo' },
  { value: 'Don', label: 'marche.types.don', color: 'bg-af-indigo/90 text-af-indigo' },
  { value: "Opportunité d'investissement", label: 'marche.types.opportunite_investissement', color: 'bg-af-or/90 text-af-chocolat' },
]

export const DEVISES: { value: Devise; label: string; symbol: string }[] = [
  { value: 'XOF', label: 'marche.devises.xof', symbol: 'FCFA' },
  { value: 'EUR', label: 'marche.devises.eur', symbol: '€' },
  { value: 'NGN', label: 'marche.devises.ngn', symbol: '₦' },
  { value: 'USD', label: 'marche.devises.usd', symbol: '$' },
]

/**
 * Libellés renvoyés par l'API (`mapper_type_operation`, `mapper_condition`,
 * models/annonce.rs) → clé i18n. Une valeur inconnue s'affiche telle quelle.
 */
const CLES_TYPE_ECHANGE: Record<string, string> = {
  Vente: 'marche.types.vente',
  Troc: 'marche.types.troc',
  Don: 'marche.types.don',
  Association: 'marche.types.association',
  'Opportunité': 'marche.types.opportunite',
  "Opportunité d'investissement": 'marche.types.opportunite_investissement',
}

const CLES_CONDITION: Record<string, string> = {
  Neuf: 'marche.conditions.neuf',
  Occasion: 'marche.conditions.occasion',
  'Reconditionné': 'marche.conditions.reconditionne',
  'Non applicable': 'marche.conditions.non_applicable',
}

/**
 * Libellés traduits du marché, à appeler dans `setup`.
 */
export function useLibellesMarche() {
  const { t } = useI18n()
  const { localeIntl } = useFormatLocale()
  const libelleTypeEchange = (type: string): string => {
    const cle = CLES_TYPE_ECHANGE[type]
    return cle ? t(cle) : type
  }
  const libelleCondition = (condition: string): string => {
    const cle = CLES_CONDITION[condition]
    return cle ? t(cle) : condition
  }
  const prixLocal = (prix: number, devise: string): string =>
    formatPrix(prix, devise, localeIntl.value, t('marche.prix.gratuit'))
  return { libelleTypeEchange, libelleCondition, prixLocal }
}

// ── Utilitaires de formatage ──────────────────────────────────

/** Formater le prix avec devise (la devise d'origine est gardée, seule la mise en forme suit la locale) */
export function formatPrix(prix: number, devise: string, locale = 'fr-FR', gratuit = 'Gratuit'): string {
  if (prix === 0) return gratuit

  const deviseInfo = DEVISES.find(d => d.value === devise)
  const symbol = deviseInfo?.symbol || devise

  if (devise === 'XOF' || devise === 'NGN') {
    return `${prix.toLocaleString(locale)} ${symbol}`
  }
  return `${symbol}${prix.toLocaleString(locale)}`
}

/** Obtenir la couleur CSS du type d'echange */
export function getTypeEchangeColor(type: string): string {
  const info = TYPES_ECHANGE.find(t => t.value === type)
  return info?.color || 'bg-af-fond text-af-corps'
}

/** Compter les annonces par type d'echange */
export function getCountByType(type: TypeEchange, annonces: AnnonceAPI[]): number {
  return annonces.filter(a => a.type_echange === type).length
}

/** Mapper type_echange frontend vers valeur(s) DB pour les filtres */
export function mapperTypesVersDb(types: TypeEchange[]): string {
  return types.map(t => MAPPING_TYPE_DB[t] || t.toLowerCase()).join(',')
}

/** Mapper un type d'echange unique vers sa valeur DB (snake_case) */
export function mapperTypeVersDb(type: TypeEchange): string {
  return MAPPING_TYPE_DB[type] || type.toLowerCase()
}

/** Correspondance label frontend → valeur enum DB (marketplace.type_operation) */
const MAPPING_TYPE_DB: Record<TypeEchange, string> = {
  Vente: 'vente',
  Troc: 'troc',
  Don: 'don',
  "Opportunité d'investissement": 'opportunite_investissement',
}

// ── Composable ────────────────────────────────────────────────

export const useMarcheAfricain = () => {
  const config = useRuntimeConfig()
  const apiBase = config.public.apiBaseUrl as string
  const userStore = useUserStore()
  const { t } = useI18n()

  const chargement = ref(false)
  const erreur = ref<string | null>(null)

  /** En-têtes d'authentification (JWT Bearer) si connecté. */
  const authHeaders = (): Record<string, string> =>
    userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {}

  /** Construit le FormData multipart à partir du formulaire d'annonce. */
  const construireFormData = (form: Partial<CreerAnnonceForm>): FormData => {
    const fd = new FormData()
    if (form.titre != null) fd.set('titre', form.titre)
    if (form.description != null) fd.set('description', form.description)
    if (form.typeEchange != null) fd.set('type_operation', mapperTypeVersDb(form.typeEchange))
    if (form.categorieId) fd.set('categorie_id', form.categorieId)
    // Secteur : on envoie toujours les deux champs (même vides) pour permettre
    // le vidage en édition. 'autre' => libellé libre ; UUID => référentiel.
    if (form.secteurId !== undefined || form.secteurAutre !== undefined) {
      const estAutre = form.secteurId === 'autre'
      fd.set('secteur_id', estAutre || !form.secteurId ? '' : form.secteurId)
      fd.set('secteur_autre', estAutre ? (form.secteurAutre ?? '') : '')
    }
    if (form.conditionArticle) fd.set('condition_article', form.conditionArticle)
    if (form.prix != null) fd.set('prix', String(form.prix))
    if (form.devise) fd.set('devise', form.devise)
    if (form.prixNegociable != null) fd.set('prix_negociable', String(form.prixNegociable))
    if (form.ville) fd.set('ville', form.ville)
    if (form.adresse) fd.set('adresse', form.adresse)
    if (form.longitude != null) fd.set('longitude', String(form.longitude))
    if (form.latitude != null) fd.set('latitude', String(form.latitude))
    if (form.quantite != null) fd.set('quantite', String(form.quantite))
    if (form.paysIds && form.paysIds.length > 0) fd.set('pays_ids', form.paysIds.join(','))
    if (form.typeAnnonceur) fd.set('type_annonceur', form.typeAnnonceur)
    if (form.nomEntreprise) fd.set('nom_entreprise', form.nomEntreprise)
    if (form.contactTelephone) fd.set('contact_telephone', form.contactTelephone)
    if (form.contactEmail) fd.set('contact_email', form.contactEmail)
    if (form.contactAdresse) fd.set('contact_adresse', form.contactAdresse)
    if (form.siteWebUrl) fd.set('site_web_url', form.siteWebUrl)
    if (form.sens) fd.set('sens', form.sens)
    // Toujours envoyée quand le formulaire la porte : '' vide la filière en édition.
    if (form.filiereId !== undefined) fd.set('filiere_id', form.filiereId)
    if (form.photos) {
      for (const photo of form.photos) fd.append('photos', photo)
    }
    return fd
  }

  /** Extrait un message d'erreur exploitable. */
  const messageErreur = (e: any, defaut: string): string =>
    e?.data?.error || e?.message || defaut

  /** Recuperer la liste paginee des annonces */
  const listerAnnonces = async (filtres: AnnonceFiltres = {}): Promise<AnnonceListeAPI | null> => {
    chargement.value = true
    erreur.value = null
    try {
      const params = new URLSearchParams()
      if (filtres.recherche) params.set('recherche', filtres.recherche)
      if (filtres.type_operation) params.set('type_operation', filtres.type_operation)
      if (filtres.categorie) params.set('categorie', filtres.categorie)
      if (filtres.prix_min != null) params.set('prix_min', String(filtres.prix_min))
      if (filtres.prix_max != null) params.set('prix_max', String(filtres.prix_max))
      if (filtres.pays) params.set('pays', filtres.pays)
      if (filtres.ville) params.set('ville', filtres.ville)
      if (filtres.filiere) params.set('filiere', filtres.filiere)
      if (filtres.sens) params.set('sens', filtres.sens)
      if (filtres.tri) params.set('tri', filtres.tri)
      if (filtres.page) params.set('page', String(filtres.page))
      if (filtres.par_page) params.set('par_page', String(filtres.par_page))

      const queryString = params.toString()
      const url = `${apiBase}/api/annonces${queryString ? `?${queryString}` : ''}`

      const reponse = await $fetch<ApiResponse<AnnonceListeAPI>>(url)

      if (!reponse.success || !reponse.data) {
        throw new Error(reponse.error || t('marche.erreurs.chargement_annonces'))
      }

      // Mapper les URLs relatives des medias en absolues
      reponse.data.annonces = reponse.data.annonces.map(a => ({
        ...a,
        photo_url: a.photo_url ? mapperUrl(a.photo_url, apiBase) : null,
      }))

      return reponse.data
    } catch (e: any) {
      const message = e?.data?.error || e?.message || t('marche.erreurs.reseau')
      erreur.value = message
      console.error('Erreur listerAnnonces:', e)
      return null
    } finally {
      chargement.value = false
    }
  }

  /** Recuperer le detail d'une annonce */
  const obtenirAnnonce = async (id: string): Promise<AnnonceDetailAPI | null> => {
    chargement.value = true
    erreur.value = null
    try {
      const reponse = await $fetch<ApiResponse<AnnonceDetailAPI>>(
        `${apiBase}/api/annonces/${id}`,
      )

      if (!reponse.success || !reponse.data) {
        throw new Error(reponse.error || t('marche.erreurs.annonce_introuvable'))
      }

      const data = reponse.data
      // Mapper les URLs relatives en absolues
      data.photo_url = data.photo_url ? mapperUrl(data.photo_url, apiBase) : null
      data.medias = data.medias.map(m => ({
        ...m,
        media_url: mapperUrl(m.media_url, apiBase),
      }))

      return data
    } catch (e: any) {
      const message = e?.data?.error || e?.message || t('marche.erreurs.reseau')
      erreur.value = message
      console.error('Erreur obtenirAnnonce:', e)
      return null
    } finally {
      chargement.value = false
    }
  }

  // ── Référentiels (catégories, territoires) ─────────────────────

  /** Lister les catégories du marché (contexte 'annonce'). */
  const listerCategories = async (): Promise<CategorieAnnonceAPI[]> => {
    try {
      const r = await $fetch<ApiResponse<CategorieAnnonceAPI[]>>(
        `${apiBase}/api/annonces/categories`,
      )
      return r.success && r.data ? r.data : []
    } catch (e) {
      console.error('Erreur listerCategories:', e)
      return []
    }
  }

  /** Lister les secteurs d'activité (référentiel partagé). */
  const listerSecteurs = async (): Promise<SecteurAnnonceAPI[]> => {
    try {
      const r = await $fetch<ApiResponse<SecteurAnnonceAPI[]>>(
        `${apiBase}/api/annonces/secteurs`,
      )
      return r.success && r.data ? r.data : []
    } catch (e) {
      console.error('Erreur listerSecteurs:', e)
      return []
    }
  }

  /** Lister les territoires (pays) actifs. */
  const listerTerritoires = async (): Promise<PaysAPI[]> => {
    try {
      const r = await $fetch<ApiResponse<PaysAPI[]>>(`${apiBase}/api/pays`)
      return r.success && r.data ? r.data : []
    } catch (e) {
      console.error('Erreur listerTerritoires:', e)
      return []
    }
  }

  // ── US1 : Publier une annonce ──────────────────────────────────

  /** Créer une annonce (multipart). Retourne le détail créé ou null. */
  const creerAnnonce = async (form: CreerAnnonceForm): Promise<AnnonceDetailAPI | null> => {
    chargement.value = true
    erreur.value = null
    try {
      const r = await $fetch<ApiResponse<AnnonceDetailAPI>>(`${apiBase}/api/annonces`, {
        method: 'POST',
        headers: authHeaders(),
        body: construireFormData(form),
      })
      if (!r.success || !r.data) throw new Error(r.error || t('marche.erreurs.creation_impossible'))
      return r.data
    } catch (e: any) {
      erreur.value = messageErreur(e, t('marche.erreurs.publication'))
      return null
    } finally {
      chargement.value = false
    }
  }

  // ── US2 : Contacter l'auteur via la messagerie ─────────────────

  /** Contacter l'auteur d'une annonce (ouvre/réutilise une conversation). */
  const contacterAuteur = async (
    annonceId: string,
    message: string,
  ): Promise<ContactResultAPI | null> => {
    chargement.value = true
    erreur.value = null
    try {
      const r = await $fetch<ApiResponse<ContactResultAPI>>(
        `${apiBase}/api/annonces/${annonceId}/contacter`,
        {
          method: 'POST',
          headers: { 'Content-Type': 'application/json', ...authHeaders() },
          body: { message },
        },
      )
      if (!r.success || !r.data) throw new Error(r.error || t('marche.erreurs.envoi_impossible'))
      return r.data
    } catch (e: any) {
      erreur.value = messageErreur(e, t('marche.erreurs.contact_auteur'))
      return null
    } finally {
      chargement.value = false
    }
  }

  // ── US3 : Gérer ses annonces ───────────────────────────────────

  /** Lister mes annonces (tous états, paginé). */
  const mesAnnonces = async (
    params: { page?: number, par_page?: number, etat?: string } = {},
  ): Promise<MesAnnoncesListeAPI | null> => {
    chargement.value = true
    erreur.value = null
    try {
      const qs = new URLSearchParams()
      if (params.page) qs.set('page', String(params.page))
      if (params.par_page) qs.set('par_page', String(params.par_page))
      if (params.etat) qs.set('etat', params.etat)
      const url = `${apiBase}/api/annonces/mes-annonces${qs.toString() ? `?${qs}` : ''}`
      const r = await $fetch<ApiResponse<MesAnnoncesListeAPI>>(url, { headers: authHeaders() })
      if (!r.success || !r.data) throw new Error(r.error || t('marche.erreurs.chargement_impossible'))
      r.data.annonces = r.data.annonces.map(a => ({
        ...a,
        photo_url: a.photo_url ? mapperUrl(a.photo_url, apiBase) : null,
      }))
      return r.data
    } catch (e: any) {
      erreur.value = messageErreur(e, t('marche.erreurs.chargement_mes_annonces'))
      return null
    } finally {
      chargement.value = false
    }
  }

  /** Modifier une annonce (champs partiels + photos éventuelles). */
  const modifierAnnonce = async (
    id: string,
    form: Partial<CreerAnnonceForm>,
  ): Promise<AnnonceDetailAPI | null> => {
    chargement.value = true
    erreur.value = null
    try {
      const r = await $fetch<ApiResponse<AnnonceDetailAPI>>(`${apiBase}/api/annonces/${id}`, {
        method: 'PUT',
        headers: authHeaders(),
        body: construireFormData(form),
      })
      if (!r.success || !r.data) throw new Error(r.error || t('marche.erreurs.modification_impossible'))
      return r.data
    } catch (e: any) {
      erreur.value = messageErreur(e, t('marche.erreurs.modification'))
      return null
    } finally {
      chargement.value = false
    }
  }

  /** Marquer une annonce comme conclue. */
  const conclureAnnonce = async (id: string): Promise<boolean> => {
    erreur.value = null
    try {
      const r = await $fetch<ApiResponse<unknown>>(`${apiBase}/api/annonces/${id}/conclure`, {
        method: 'PATCH',
        headers: authHeaders(),
      })
      if (!r.success) throw new Error(r.error || t('marche.erreurs.action_impossible'))
      return true
    } catch (e: any) {
      erreur.value = messageErreur(e, t('marche.erreurs.conclure'))
      return false
    }
  }

  /** Supprimer une annonce (soft delete). */
  const supprimerAnnonce = async (id: string): Promise<boolean> => {
    erreur.value = null
    try {
      const r = await $fetch<ApiResponse<unknown>>(`${apiBase}/api/annonces/${id}`, {
        method: 'DELETE',
        headers: authHeaders(),
      })
      if (!r.success) throw new Error(r.error || t('marche.erreurs.suppression_impossible'))
      return true
    } catch (e: any) {
      erreur.value = messageErreur(e, t('marche.erreurs.supprimer'))
      return false
    }
  }

  /** Retirer une photo d'une annonce. */
  const supprimerMedia = async (id: string, mediaId: string): Promise<boolean> => {
    erreur.value = null
    try {
      const r = await $fetch<ApiResponse<unknown>>(
        `${apiBase}/api/annonces/${id}/medias/${mediaId}`,
        { method: 'DELETE', headers: authHeaders() },
      )
      if (!r.success) throw new Error(r.error || t('marche.erreurs.suppression_impossible'))
      return true
    } catch (e: any) {
      erreur.value = messageErreur(e, t('marche.erreurs.retirer_photo'))
      return false
    }
  }

  // ── US4 : Favoris ──────────────────────────────────────────────

  /** Ajouter une annonce aux favoris. */
  const ajouterFavori = async (id: string): Promise<boolean> => {
    erreur.value = null
    try {
      const r = await $fetch<ApiResponse<unknown>>(`${apiBase}/api/annonces/${id}/favori`, {
        method: 'POST',
        headers: authHeaders(),
      })
      return !!r.success
    } catch (e: any) {
      erreur.value = messageErreur(e, t('marche.erreurs.ajouter_favori'))
      return false
    }
  }

  /** Retirer une annonce des favoris. */
  const retirerFavori = async (id: string): Promise<boolean> => {
    erreur.value = null
    try {
      const r = await $fetch<ApiResponse<unknown>>(`${apiBase}/api/annonces/${id}/favori`, {
        method: 'DELETE',
        headers: authHeaders(),
      })
      return !!r.success
    } catch (e: any) {
      erreur.value = messageErreur(e, t('marche.erreurs.retirer_favori'))
      return false
    }
  }

  /** Lister mes favoris (annonces encore publiées, paginé). */
  const listerFavoris = async (
    params: { page?: number, par_page?: number } = {},
  ): Promise<AnnonceListeAPI | null> => {
    chargement.value = true
    erreur.value = null
    try {
      const qs = new URLSearchParams()
      if (params.page) qs.set('page', String(params.page))
      if (params.par_page) qs.set('par_page', String(params.par_page))
      const url = `${apiBase}/api/annonces/favoris${qs.toString() ? `?${qs}` : ''}`
      const r = await $fetch<ApiResponse<AnnonceListeAPI>>(url, { headers: authHeaders() })
      if (!r.success || !r.data) throw new Error(r.error || t('marche.erreurs.chargement_impossible'))
      r.data.annonces = r.data.annonces.map(a => ({
        ...a,
        photo_url: a.photo_url ? mapperUrl(a.photo_url, apiBase) : null,
      }))
      return r.data
    } catch (e: any) {
      erreur.value = messageErreur(e, t('marche.erreurs.chargement_favoris'))
      return null
    } finally {
      chargement.value = false
    }
  }

  return {
    chargement: readonly(chargement),
    erreur: readonly(erreur),
    listerAnnonces,
    obtenirAnnonce,
    listerCategories,
    listerSecteurs,
    listerTerritoires,
    creerAnnonce,
    contacterAuteur,
    mesAnnonces,
    modifierAnnonce,
    conclureAnnonce,
    supprimerAnnonce,
    supprimerMedia,
    ajouterFavori,
    retirerFavori,
    listerFavoris,
  }
}

// ── Utilitaire interne ────────────────────────────────────────

/** Mapper une URL relative en absolue si necessaire */
function mapperUrl(url: string, apiBase: string): string {
  if (url.startsWith('http')) return url
  return `${apiBase}${url}`
}
