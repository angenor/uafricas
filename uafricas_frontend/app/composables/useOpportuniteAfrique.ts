// Composable pour les appels API Fiches Pays (Opportunites en Afrique)

import { useUserStore } from '~/stores/user'

// ──────────────────────────────────────────────────────────────
// Types et interfaces
// ──────────────────────────────────────────────────────────────

export type Region =
  | 'Afrique Centrale'
  | 'Afrique de l\'Ouest'
  | 'Afrique de l\'Est'
  | 'Afrique du Nord'
  | 'Afrique Australe'

/** DTO correspondant a FichePaysResponse du backend */
export interface FichePaysAPI {
  id: string
  pays_id: string
  code: string | null
  nom: string
  capitale: string | null
  image_couverture: string | null
  slogan: string | null
  superficie: string | null
  population: string | null
  monnaie: string | null
  drapeau_url: string | null
  region: string
  nombre_contributions: number
  updated_at: string
}

/** DTO correspondant a FichePaysDetailResponse du backend */
export interface FichePaysDetailAPI extends FichePaysAPI {
  embleme_url: string | null
  devise: string | null
  hymne_national: string | null
  // Symboles nationaux enrichis (migration 11l). Tous facultatifs.
  drapeau_description: string | null
  embleme_description: string | null
  hymne_description: string | null
  fleur_nationale: string | null
  fleur_description: string | null
  animal_national: string | null
  animal_description: string | null
  oiseau_national: string | null
  oiseau_description: string | null
  langue_officielle: string | null
  langues: string[]
  ethnies: string[]
  biographie: string | null
  contexte: string | null
  fuseau_horaire: string | null
  // Bloc « À savoir avant de voyager » (infos pratiques uniques par territoire)
  voyage_langue_internationale: string | null
  voyage_langue_locale: string | null
  voyage_infos_visa: string | null
  voyage_infos_sanitaires: string | null
  voyage_meteo: string | null
  voyage_prises_electriques: string | null
  voyage_contacts_tourisme: string | null
  voyage_recommandations_securite: string | null
  // Réactions / modération communautaire
  nombre_likes: number
  nombre_dislikes: number
  nombre_signalements: number
  bloquee: boolean
  /** Réaction du membre courant : 'like' | 'dislike' | null */
  ma_reaction: 'like' | 'dislike' | null
  /** Le membre courant a-t-il déjà signalé cette fiche ? */
  a_signale: boolean
}

/** État renvoyé après un like/dislike */
export interface ReactionFicheEtat {
  nombre_likes: number
  nombre_dislikes: number
  ma_reaction: 'like' | 'dislike' | null
}

/** État renvoyé après un signalement */
export interface SignalementFicheEtat {
  nombre_signalements: number
  bloquee: boolean
  a_signale: boolean
}

/** État renvoyé après le signalement d'une contribution individuelle */
export interface SignalementContributionEtat {
  nombre_signalements: number
  suspendu: boolean
  deja_signale: boolean
}

/** Auteur d'un partage communautaire */
export interface PartageAuteurAPI {
  id: string
  nom: string
  prenom: string
  photo_url: string | null
}

/** Aperçu de la fiche pays partagée */
export interface PartageApercuAPI {
  id: string
  nom: string
  capitale: string | null
  slogan: string | null
  image_couverture: string | null
  drapeau_url: string | null
  region: string
}

/** Partage d'une fiche pays dans le mur communautaire */
export interface PartageFicheAPI {
  id: string
  legende: string | null
  created_at: string
  fiche: PartageApercuAPI
  auteur: PartageAuteurAPI
}

/** Réponse paginée des partages */
export interface PartageFicheListeAPI {
  partages: PartageFicheAPI[]
  total: number
  page: number
  par_page: number
  total_pages: number
}

/** Type de sous-objet afripulse partageable / réactionnable */
export type TypeObjetElement =
  | 'secteur_developpement'
  | 'recette_culinaire'
  | 'site_touristique'
  | 'personnalite_connue'

/** Aperçu d'un sous-objet partagé (carte du mur communautaire) */
export interface PartageElementApercuAPI {
  type_objet: TypeObjetElement
  objet_id: string
  fiche_pays_id: string
  territoire_nom: string
  titre: string
  image_url: string | null
}

/** Partage d'un sous-objet afripulse dans le mur communautaire */
export interface PartageElementAPI {
  id: string
  legende: string | null
  created_at: string
  element: PartageElementApercuAPI
  auteur: PartageAuteurAPI
}

/** Réponse paginée des partages de sous-objets */
export interface PartageElementListeAPI {
  partages: PartageElementAPI[]
  total: number
  page: number
  par_page: number
  total_pages: number
}

/** Reponse paginee */
export interface FichePaysListeAPI {
  fiches: FichePaysAPI[]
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
export interface FichePaysFiltres {
  recherche?: string
  region?: string
  page?: number
  par_page?: number
}

// ── Contributions ──────────────────────────────────────────────

/** Auteur d'une contribution */
export interface ContributionAuteurAPI {
  id: string
  nom: string
  prenom: string
  photo_url: string | null
}

/** DTO d'une contribution */
export interface ContributionFicheAPI {
  id: string
  fiche_pays_id: string
  section: string
  type_contribution: string
  ancienne_valeur: string | null
  nouvelle_valeur: string
  justification: string | null
  etat: string
  auteur: ContributionAuteurAPI
  traite_par: string | null
  note_moderation: string | null
  traite_at: string | null
  created_at: string
}

/** Reponse paginee des contributions */
export interface ContributionListeAPI {
  contributions: ContributionFicheAPI[]
  total: number
  page: number
  par_page: number
  total_pages: number
}

/** DTO d'un contributeur (US5/T067)
 * - `utilisateur_id: null` signifie auteur anonymisé (utilisateur supprimé)
 * - `date_derniere_contribution` retournée par l'agrégation MAX(traite_at)
 */
export interface ContributeurAPI {
  utilisateur_id: string | null
  nom: string
  prenom: string
  photo_url: string | null
  nombre_contributions: number
  date_derniere_contribution: string | null
}

/** Filtres pour lister les contributions */
export interface ContributionFiltres {
  etat?: string
  section?: string
  page?: number
  par_page?: number
}

// ── Afripulse : Types partagés (alignés sur country_profile.* §III SQL SoT) ──

/** Type d'objet ciblé par une contribution Afripulse */
export type TypeObjetContribution =
  | 'fiche_pays'
  | 'site_touristique'
  | 'secteur_developpement'
  | 'personnalite_connue'
  | 'savoir_pratique'
  | 'recommandation_visiteur'
  | 'photo_visiteur'
  | 'recette_culinaire'

/** Section UI Afripulse de rattachement d'une contribution */
export type SectionAfripulse =
  | 'sites_emblematiques'
  | 'sites_prives'
  | 'secteurs_opportunites'
  | 'personnalites'
  | 'savoir_avant_voyager'
  | 'recommandations'
  | 'galerie_photos'
  | 'recettes_culinaires'

/** Catégorie d'un site touristique */
export type CategorieSiteTouristique = 'emblematique' | 'prive'

/** Sous-type d'un site touristique (précise la famille `categorie`), 20 valeurs */
export type SousTypeSite =
  // Emblématiques
  | 'plage'
  | 'monument'
  | 'relief_naturel'
  | 'parc_naturel'
  | 'mosquee'
  | 'eglise'
  | 'pont'
  | 'route'
  | 'service_public'
  | 'immeuble_edifice'
  | 'mer_riviere'
  | 'site_naturel'
  // Privés
  | 'hotel'
  | 'plage_privee'
  | 'espace_jeux'
  | 'agriculture_touristique'
  | 'residence_touristique'
  | 'restaurant'
  | 'discotheque'
  | 'bar_maquis'

/** Catégorie d'un savoir pratique */
export type CategorieSavoir =
  | 'langue_argot'
  | 'coutumes'
  | 'etiquette'
  | 'securite'
  | 'sante'
  | 'transports'
  | 'autre'

/** Domaine d'une personnalité connue */
export type DomainePersonnalite =
  | 'politique'
  | 'artiste_musicien'
  | 'artiste_autre'
  | 'sportif'
  | 'entrepreneur'
  | 'scientifique'
  | 'militaire_historique'
  | 'autre'

/** Utilisateur public (auteur d'un contenu), anonymisable */
export interface UtilisateurPublicAPI {
  id: string | null
  nom: string
  prenom: string
  photo_url: string | null
}

/** Personnalité connue */
export interface PersonnaliteConnueAPI {
  /** Auteur et licence de la photo de tête (migration 49). */
  credit_photo?: string | null
  source_photo_url?: string | null
  id: string
  fiche_pays_id: string
  nom_complet: string
  domaine: DomainePersonnalite
  biographie_courte: string
  annee_naissance: number | null
  annee_deces: number | null
  portrait_url: string | null
  lien_reference: string | null
  cree_par: string
  nombre_signalements: number
  suspendu: boolean
  a_signale: boolean
  nombre_likes: number
  nombre_dislikes: number
  ma_reaction: 'like' | 'dislike' | null
  created_at: string
}

/** Savoir pratique à connaître avant de voyager */
export interface SavoirPratiqueAPI {
  id: string
  fiche_pays_id: string
  titre: string
  categorie: CategorieSavoir
  explication: string
  exemple: string | null
  cree_par: string
  nombre_signalements: number
  suspendu: boolean
  a_signale: boolean
  created_at: string
}

/** Recommandation d'un visiteur (note + commentaire) */
export interface RecommandationVisiteurAPI {
  id: string
  fiche_pays_id: string
  utilisateur: UtilisateurPublicAPI
  note: number
  commentaire: string
  created_at: string
}

/** Photo visiteur (galerie Afripulse) */
export interface PhotoVisiteurAPI {
  id: string
  fiche_pays_id: string
  utilisateur: UtilisateurPublicAPI
  url: string
  legende: string
  largeur_px: number
  hauteur_px: number
  created_at: string
}

/** Site touristique (emblématique ou privé), enrichi (feature 001-sites-touristiques-enrichis) */
export interface SiteTouristiqueAPI {
  /** Auteur et licence de la photo de tête (migration 49). */
  credit_photo?: string | null
  source_photo_url?: string | null
  id: string
  fiche_pays_id: string
  nom: string
  categorie: CategorieSiteTouristique
  sous_type: SousTypeSite | null
  description: string | null
  info_pertinente: string | null
  image_url: string | null
  images: string[]
  gestionnaire: string | null
  ville: string | null
  village: string | null
  latitude: number | null
  longitude: number | null
  // Contacts (publics : CL résolue) ; renseignés surtout pour les sites privés
  contact_telephone: string | null
  contact_courriel: string | null
  contact_adresse: string | null
  // Constitution légale (facultatif)
  constitution_statut_juridique: string | null
  constitution_numero: string | null
  constitution_document_url: string | null
  // Lien officiel du site (facultatif, http/https)
  site_web_url: string | null
  // Fiabilité
  verifie: boolean
  // Agrégats avis
  note_moyenne: number | null
  nombre_avis: number
  // Signalement communautaire
  nombre_signalements: number
  suspendu: boolean
  a_signale: boolean
  nombre_likes: number
  nombre_dislikes: number
  ma_reaction: 'like' | 'dislike' | null
  created_at: string
}

/** Avis d'un visiteur sur un site (note 1–5) */
export interface AvisSiteAPI {
  id: string
  utilisateur: UtilisateurPublicAPI
  note: number
  commentaire: string
  created_at: string
}

/** Liste paginée d'avis d'un site + agrégats */
export interface AvisSiteListe {
  note_moyenne: number | null
  nombre_total: number
  avis: AvisSiteAPI[]
}

/** Secteur d'opportunité (agriculture, mines, etc.) */
export interface SecteurOpportuniteAPI {
  id: string
  fiche_pays_id: string
  nom: string
  description: string | null
  localite: string | null
  contact_telephone: string | null
  contact_courriel: string | null
  contact_adresse: string | null
  references_utiles: string | null
  site_web_url: string | null
  image_url: string | null
  pictogramme: string | null
  nombre_signalements: number
  suspendu: boolean
  a_signale: boolean
  nombre_likes: number
  nombre_dislikes: number
  ma_reaction: 'like' | 'dislike' | null
  created_at: string
}

/** Recette culinaire populaire (objet Afripulse contribué/modéré) */
export interface RecetteCulinaireAPI {
  /** Auteur et licence de la photo de tête (migration 49). */
  credit_photo?: string | null
  source_photo_url?: string | null
  id: string
  fiche_pays_id: string
  titre: string
  territoires_consommation: string | null
  histoire: string | null
  ingredients: string[]
  etapes_preparation: string[]
  images: string[]
  nombre_signalements: number
  suspendu: boolean
  a_signale: boolean
  nombre_likes: number
  nombre_dislikes: number
  ma_reaction: 'like' | 'dislike' | null
  created_at: string
}

/** Erreur typée retournée en HTTP 429 lors du rate-limit */
export interface ErreurLimiteAtteinte {
  seuil_depasse: 'textes_jour' | 'photos_jour' | 'attente_par_pays'
  compteur: number
  limite: number
  prochain_creneau: string | null
  message: string
}

// ──────────────────────────────────────────────────────────────
// Constantes
// ──────────────────────────────────────────────────────────────

/** Sections modifiables d'une fiche pays (`label` : français, compat ; `cle` : i18n, à traduire par `t()`). */
export const SECTIONS_FICHE_PAYS = [
  { value: 'population', label: 'Population', cle: 'opportunite.sections.population' },
  { value: 'superficie_km2', label: 'Superficie', cle: 'opportunite.sections.superficie_km2' },
  { value: 'biographie', label: 'Biographie', cle: 'opportunite.sections.biographie' },
  { value: 'contexte', label: 'Contexte general', cle: 'opportunite.sections.contexte' },
  { value: 'contexte_historique', label: 'Contexte historique', cle: 'opportunite.sections.contexte_historique' },
  { value: 'slogan', label: 'Slogan', cle: 'opportunite.sections.slogan' },
  { value: 'hymne_national', label: 'Hymne national', cle: 'opportunite.sections.hymne_national' },
  { value: 'langue_officielle', label: 'Langue officielle', cle: 'opportunite.sections.langue_officielle' },
  { value: 'langues_populaires', label: 'Langues populaires', cle: 'opportunite.sections.langues_populaires' },
  { value: 'monnaie', label: 'Monnaie', cle: 'opportunite.sections.monnaie' },
  { value: 'fuseau_horaire', label: 'Fuseau horaire', cle: 'opportunite.sections.fuseau_horaire' },
  { value: 'voyage_langue_internationale', label: 'Langue internationale', cle: 'opportunite.sections.voyage_langue_internationale' },
  { value: 'voyage_langue_locale', label: 'Langue locale la plus utilisée', cle: 'opportunite.sections.voyage_langue_locale' },
  { value: 'voyage_infos_visa', label: 'Informations visa', cle: 'opportunite.sections.voyage_infos_visa' },
  { value: 'voyage_infos_sanitaires', label: 'Informations sanitaires', cle: 'opportunite.sections.voyage_infos_sanitaires' },
  { value: 'voyage_meteo', label: 'Météo', cle: 'opportunite.sections.voyage_meteo' },
  { value: 'voyage_prises_electriques', label: 'Prises électriques', cle: 'opportunite.sections.voyage_prises_electriques' },
  { value: 'voyage_contacts_tourisme', label: 'Contacts officiels du tourisme', cle: 'opportunite.sections.voyage_contacts_tourisme' },
  { value: 'voyage_recommandations_securite', label: 'Recommandations sécurité', cle: 'opportunite.sections.voyage_recommandations_securite' },
  { value: 'groupe_ethnique', label: 'Groupe ethnique', cle: 'opportunite.sections.groupe_ethnique' },
  { value: 'site_touristique', label: 'Site touristique', cle: 'opportunite.sections.site_touristique' },
  { value: 'secteur_developpement', label: 'Secteur de developpement', cle: 'opportunite.sections.secteur_developpement' },
] as const

/** Libellés français des sous-types de site (affichage UI) */
export const LIBELLES_SOUS_TYPE: Record<SousTypeSite, string> = {
  // Emblématiques
  plage: 'Plage',
  monument: 'Monument',
  relief_naturel: 'Relief naturel',
  parc_naturel: 'Parc naturel',
  mosquee: 'Mosquée',
  eglise: 'Église',
  pont: 'Pont',
  route: 'Route',
  service_public: 'Service public',
  immeuble_edifice: 'Immeuble / Édifice',
  mer_riviere: 'Mer / Rivière',
  site_naturel: 'Site naturel',
  // Privés
  hotel: 'Hôtel',
  plage_privee: 'Plage privée',
  espace_jeux: 'Espace de jeux',
  agriculture_touristique: 'Agriculture touristique',
  residence_touristique: 'Résidence touristique',
  restaurant: 'Restaurant',
  discotheque: 'Discothèque',
  bar_maquis: 'Bar / Maquis',
}

/** Clé i18n du libellé d'un sous-type de site : `t(cleSousType(st))`. */
export const cleSousType = (sousType: SousTypeSite | string): string => `opportunite.sous_types.${sousType}`

/** Sous-types autorisés par famille (cohérence famille↔sous-type, FR-003) */
export const SOUS_TYPES_PAR_CATEGORIE: Record<CategorieSiteTouristique, SousTypeSite[]> = {
  emblematique: [
    'plage',
    'monument',
    'relief_naturel',
    'parc_naturel',
    'mosquee',
    'eglise',
    'pont',
    'route',
    'service_public',
    'immeuble_edifice',
    'mer_riviere',
    'site_naturel',
  ],
  prive: [
    'hotel',
    'plage_privee',
    'espace_jeux',
    'agriculture_touristique',
    'residence_touristique',
    'restaurant',
    'discotheque',
    'bar_maquis',
  ],
}

// ──────────────────────────────────────────────────────────────
// Fonctions utilitaires
// ──────────────────────────────────────────────────────────────

// ── Préparation d'image côté client (alignée limites backend) ──────────────

export const IMAGE_TAILLE_MAX = 2 * 1024 * 1024 // 2 Mo
export const IMAGE_DIMENSION_MAX = 2048 // px

const chargerImageElement = (fichier: File): Promise<HTMLImageElement> =>
  new Promise((resolve, reject) => {
    const url = URL.createObjectURL(fichier)
    const img = new Image()
    img.onload = () => { URL.revokeObjectURL(url); resolve(img) }
    img.onerror = (e) => { URL.revokeObjectURL(url); reject(e) }
    img.src = url
  })

/**
 * Redimensionne/recompresse une image (canvas) pour respecter les limites
 * backend (≤ 2048 px par côté, ≤ 2 Mo). Retourne le fichier d'origine s'il est
 * déjà conforme. JPEG : qualité abaissée jusqu'à passer sous 2 Mo.
 */
export const preparerImageContribution = async (fichier: File): Promise<File> => {
  if (fichier.size <= IMAGE_TAILLE_MAX) {
    const dims = await chargerImageElement(fichier).catch(() => null)
    if (dims && dims.width <= IMAGE_DIMENSION_MAX && dims.height <= IMAGE_DIMENSION_MAX) {
      return fichier
    }
  }
  const img = await chargerImageElement(fichier)
  const ratio = Math.min(IMAGE_DIMENSION_MAX / img.width, IMAGE_DIMENSION_MAX / img.height, 1)
  const largeur = Math.max(1, Math.round(img.width * ratio))
  const hauteur = Math.max(1, Math.round(img.height * ratio))

  const canvas = document.createElement('canvas')
  canvas.width = largeur
  canvas.height = hauteur
  const ctx = canvas.getContext('2d')
  if (!ctx) return fichier
  ctx.drawImage(img, 0, 0, largeur, hauteur)

  const estPng = fichier.type === 'image/png'
  const mime = estPng ? 'image/png' : 'image/jpeg'
  const exporter = (q: number): Promise<Blob> =>
    new Promise((res, rej) =>
      canvas.toBlob(b => (b ? res(b) : rej(new Error('toBlob null'))), mime, q),
    )

  let blob = await exporter(estPng ? 1 : 0.9)
  if (!estPng) {
    let q = 0.9
    while (blob.size > IMAGE_TAILLE_MAX && q > 0.4) {
      q -= 0.15
      blob = await exporter(q)
    }
  }
  const ext = estPng ? 'png' : 'jpg'
  const nom = fichier.name.replace(/\.[^.]+$/, '') + '.' + ext
  return new File([blob], nom, { type: mime })
}

// ──────────────────────────────────────────────────────────────
// Composable
// ──────────────────────────────────────────────────────────────

export const useOpportuniteAfrique = () => {
  const { t } = useI18n()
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

  /**
   * Lister les fiches pays avec filtres et pagination
   */
  const listerFiches = async (filtres: FichePaysFiltres = {}): Promise<FichePaysListeAPI | null> => {
    chargement.value = true
    erreur.value = null

    try {
      const params = new URLSearchParams()
      if (filtres.recherche) params.set('recherche', filtres.recherche)
      if (filtres.region) params.set('region', filtres.region)
      if (filtres.page) params.set('page', String(filtres.page))
      if (filtres.par_page) params.set('par_page', String(filtres.par_page))

      const queryString = params.toString()
      const url = `${apiBase}/api/fiches-pays${queryString ? `?${queryString}` : ''}`

      const reponse = await $fetch<ApiResponse<FichePaysListeAPI>>(url)

      if (!reponse.success || !reponse.data) {
        throw new Error(reponse.error || t('opportunite.erreurs.chargement_fiches'))
      }

      return reponse.data
    }
    catch (e: any) {
      const message = e?.data?.error || e?.message || t('opportunite.erreurs.reseau')
      erreur.value = message
      console.error('Erreur listerFiches:', e)
      return null
    }
    finally {
      chargement.value = false
    }
  }

  /**
   * Obtenir une fiche pays par son ID (UUID, code ISO ou nom)
   */
  const obtenirFiche = async (id: string): Promise<FichePaysDetailAPI | null> => {
    chargement.value = true
    erreur.value = null

    try {
      const reponse = await $fetch<ApiResponse<FichePaysDetailAPI>>(
        `${apiBase}/api/fiches-pays/${encodeURIComponent(id)}`,
      )

      if (!reponse.success || !reponse.data) {
        throw new Error(reponse.error || t('opportunite.erreurs.fiche_introuvable'))
      }

      return reponse.data
    }
    catch (e: any) {
      const message = e?.data?.error || e?.message || t('opportunite.erreurs.reseau')
      erreur.value = message
      console.error('Erreur obtenirFiche:', e)
      return null
    }
    finally {
      chargement.value = false
    }
  }

  /**
   * Lister les regions disponibles
   */
  const listerRegions = async (): Promise<string[] | null> => {
    try {
      const reponse = await $fetch<ApiResponse<string[]>>(
        `${apiBase}/api/fiches-pays/regions`,
      )

      if (!reponse.success || !reponse.data) {
        return null
      }

      return reponse.data
    }
    catch (e: any) {
      console.error('Erreur listerRegions:', e)
      return null
    }
  }

  // ── Methodes Contributions ─────────────────────────────────

  /** Soumettre une contribution pour une fiche pays */
  const soumettreContribution = async (
    ficheId: string,
    body: {
      section: string
      type_contribution?: string
      nouvelle_valeur: string
      justification?: string
    },
  ): Promise<ContributionFicheAPI | null> => {
    chargement.value = true
    erreur.value = null

    try {
      const reponse = await $fetch<ApiResponse<ContributionFicheAPI>>(
        `${apiBase}/api/fiches-pays/${ficheId}/contributions`,
        {
          method: 'POST',
          headers: authHeaders(),
          body,
        },
      )

      if (!reponse.success || !reponse.data) {
        throw new Error(reponse.error || t('opportunite.erreurs.soumission'))
      }
      return reponse.data
    }
    catch (e: any) {
      const message = e?.data?.error || e?.message || t('opportunite.erreurs.reseau')
      erreur.value = message
      console.error('Erreur soumettreContribution:', e)
      return null
    }
    finally {
      chargement.value = false
    }
  }

  /** Lister les contributions d'une fiche */
  const listerContributions = async (
    ficheId: string,
    filtres: ContributionFiltres = {},
  ): Promise<ContributionListeAPI | null> => {
    try {
      const params = new URLSearchParams()
      if (filtres.etat) params.set('etat', filtres.etat)
      if (filtres.section) params.set('section', filtres.section)
      if (filtres.page) params.set('page', String(filtres.page))
      if (filtres.par_page) params.set('par_page', String(filtres.par_page))

      const queryString = params.toString()
      const url = `${apiBase}/api/fiches-pays/${ficheId}/contributions${queryString ? `?${queryString}` : ''}`

      const reponse = await $fetch<ApiResponse<ContributionListeAPI>>(url, {
        headers: authHeaders(),
      })

      if (!reponse.success || !reponse.data) return null
      return reponse.data
    }
    catch (e: any) {
      console.error('Erreur listerContributions:', e)
      return null
    }
  }

  /** Lister les contributeurs valides d'une fiche */
  const listerContributeurs = async (ficheId: string): Promise<ContributeurAPI[]> => {
    try {
      const reponse = await $fetch<ApiResponse<ContributeurAPI[]>>(
        `${apiBase}/api/fiches-pays/${ficheId}/contributeurs`,
      )
      return reponse.success && reponse.data ? reponse.data : []
    }
    catch {
      return []
    }
  }

  // La modération des contributions (valider/rejeter) est réservée à l'admin
  // et passe par useAdminContributions (PATCH /api/admin/profils-pays/contributions/{id}/etat).

  // ── Afripulse : Méthodes de soumission et de lecture enrichies ──────

  /**
   * Soumettre une contribution Afripulse (JSON structurée).
   * Erreurs typées :
   *   • HTTP 401 → utilisateur non connecté
   *   • HTTP 429 → {@link ErreurLimiteAtteinte} rate-limit atteint
   *   • HTTP 404 → fiche pays inexistante
   */
  const soumettreContributionEnrichie = async (
    ficheId: string,
    body: {
      type_objet_contribution: TypeObjetContribution
      section_afripulse?: SectionAfripulse
      type_contribution: 'ajout' | 'edition' | 'suppression'
      target_id?: string
      nouvelle_valeur_jsonb?: unknown
      justification?: string
    },
  ): Promise<ContributionFicheAPI | null> => {
    try {
      const reponse = await $fetch<ApiResponse<ContributionFicheAPI>>(
        `${apiBase}/api/fiches-pays/${encodeURIComponent(ficheId)}/contributions`,
        {
          method: 'POST',
          headers: { ...authHeaders(), 'Content-Type': 'application/json' },
          body: {
            section: body.section_afripulse ?? body.type_objet_contribution,
            type_objet_contribution: body.type_objet_contribution,
            section_afripulse: body.section_afripulse,
            type_contribution: body.type_contribution,
            target_id: body.target_id,
            nouvelle_valeur_jsonb: body.nouvelle_valeur_jsonb,
            justification: body.justification,
          },
        },
      )
      if (!reponse.success || !reponse.data) {
        throw new Error(reponse.error || t('opportunite.erreurs.soumission_impossible'))
      }
      return reponse.data
    }
    catch (e: any) {
      const status = e?.response?.status ?? e?.statusCode
      const message = e?.data?.error || e?.message || t('opportunite.erreurs.reseau')
      if (status === 429) {
        erreur.value = `Quota dépassé : ${message}`
      } else {
        erreur.value = message
      }
      console.error('Erreur soumettreContributionEnrichie:', e)
      return null
    }
  }

  /** Lister les sites touristiques d'une fiche (filtre categorie optionnel) */
  const listerSitesTouristiques = async (
    ficheId: string,
    categorie?: CategorieSiteTouristique,
  ): Promise<SiteTouristiqueAPI[]> => {
    try {
      const url = categorie
        ? `${apiBase}/api/fiches-pays/${ficheId}/sites-touristiques?categorie=${categorie}`
        : `${apiBase}/api/fiches-pays/${ficheId}/sites-touristiques`
      const reponse = await $fetch<ApiResponse<SiteTouristiqueAPI[]>>(url, { headers: authHeaders() })
      return reponse.data ?? []
    }
    catch (e) {
      console.error('Erreur listerSitesTouristiques:', e)
      return []
    }
  }

  /** Lister les secteurs d'opportunités d'une fiche */
  const listerSecteursOpportunites = async (
    ficheId: string,
  ): Promise<SecteurOpportuniteAPI[]> => {
    try {
      const reponse = await $fetch<ApiResponse<SecteurOpportuniteAPI[]>>(
        `${apiBase}/api/fiches-pays/${ficheId}/secteurs-opportunites`,
        { headers: authHeaders() },
      )
      return reponse.data ?? []
    }
    catch (e) {
      console.error('Erreur listerSecteursOpportunites:', e)
      return []
    }
  }

  /** Lister les recettes culinaires populaires d'une fiche */
  const listerRecettesCulinaires = async (
    ficheId: string,
  ): Promise<RecetteCulinaireAPI[]> => {
    try {
      const reponse = await $fetch<ApiResponse<RecetteCulinaireAPI[]>>(
        `${apiBase}/api/fiches-pays/${ficheId}/recettes-culinaires`,
        { headers: authHeaders() },
      )
      return reponse.data ?? []
    }
    catch (e) {
      console.error('Erreur listerRecettesCulinaires:', e)
      return []
    }
  }

  /** Obtenir un site touristique par son ID (page de détail dédiée) */
  const obtenirSiteTouristique = async (
    ficheId: string,
    siteId: string,
  ): Promise<SiteTouristiqueAPI | null> => {
    try {
      const reponse = await $fetch<ApiResponse<SiteTouristiqueAPI>>(
        `${apiBase}/api/fiches-pays/${encodeURIComponent(ficheId)}/sites-touristiques/${encodeURIComponent(siteId)}`,
        { headers: authHeaders() },
      )
      return reponse.success ? reponse.data ?? null : null
    } catch (e) {
      console.error('Erreur obtenirSiteTouristique:', e)
      return null
    }
  }

  /** Obtenir un secteur d'opportunité par son ID (page de détail dédiée) */
  const obtenirSecteurOpportunite = async (
    ficheId: string,
    secteurId: string,
  ): Promise<SecteurOpportuniteAPI | null> => {
    try {
      const reponse = await $fetch<ApiResponse<SecteurOpportuniteAPI>>(
        `${apiBase}/api/fiches-pays/${encodeURIComponent(ficheId)}/secteurs-opportunites/${encodeURIComponent(secteurId)}`,
        { headers: authHeaders() },
      )
      return reponse.success ? reponse.data ?? null : null
    } catch (e) {
      console.error('Erreur obtenirSecteurOpportunite:', e)
      return null
    }
  }

  /** Obtenir une recette culinaire par son ID (page de détail dédiée) */
  const obtenirRecetteCulinaire = async (
    ficheId: string,
    recetteId: string,
  ): Promise<RecetteCulinaireAPI | null> => {
    try {
      const reponse = await $fetch<ApiResponse<RecetteCulinaireAPI>>(
        `${apiBase}/api/fiches-pays/${encodeURIComponent(ficheId)}/recettes-culinaires/${encodeURIComponent(recetteId)}`,
        { headers: authHeaders() },
      )
      return reponse.success ? reponse.data ?? null : null
    } catch (e) {
      console.error('Erreur obtenirRecetteCulinaire:', e)
      return null
    }
  }

  /** Obtenir une personnalité connue par son ID (page de détail dédiée) */
  const obtenirPersonnalite = async (
    ficheId: string,
    personnaliteId: string,
  ): Promise<PersonnaliteConnueAPI | null> => {
    try {
      const reponse = await $fetch<ApiResponse<PersonnaliteConnueAPI>>(
        `${apiBase}/api/fiches-pays/${encodeURIComponent(ficheId)}/personnalites/${encodeURIComponent(personnaliteId)}`,
        { headers: authHeaders() },
      )
      return reponse.success ? reponse.data ?? null : null
    } catch (e) {
      console.error('Erreur obtenirPersonnalite:', e)
      return null
    }
  }

  /** Lister les personnalités connues d'une fiche (filtre domaine optionnel) */
  const listerPersonnalites = async (
    ficheId: string,
    domaine?: DomainePersonnalite,
  ): Promise<PersonnaliteConnueAPI[]> => {
    try {
      const url = domaine
        ? `${apiBase}/api/fiches-pays/${ficheId}/personnalites?domaine=${domaine}`
        : `${apiBase}/api/fiches-pays/${ficheId}/personnalites`
      const reponse = await $fetch<ApiResponse<PersonnaliteConnueAPI[]>>(url, { headers: authHeaders() })
      return reponse.data ?? []
    }
    catch (e) {
      console.error('Erreur listerPersonnalites:', e)
      return []
    }
  }

  /** Lister les savoirs pratiques d'une fiche (filtre categorie optionnel) */
  const listerSavoirsPratiques = async (
    ficheId: string,
    categorie?: CategorieSavoir,
  ): Promise<SavoirPratiqueAPI[]> => {
    try {
      const url = categorie
        ? `${apiBase}/api/fiches-pays/${ficheId}/savoirs-pratiques?categorie=${categorie}`
        : `${apiBase}/api/fiches-pays/${ficheId}/savoirs-pratiques`
      const reponse = await $fetch<ApiResponse<SavoirPratiqueAPI[]>>(url, { headers: authHeaders() })
      return reponse.data ?? []
    }
    catch (e) {
      console.error('Erreur listerSavoirsPratiques:', e)
      return []
    }
  }

  // ── US3 : Création d'une nouvelle fiche pays ──────────────────────
  /**
   * Soumettre une proposition de nouvelle fiche pays. Erreurs typées :
   *   • HTTP 401 → non authentifié
   *   • HTTP 409 → {fiche_pays_id, message} - fiche existante (proposer modification)
   *   • HTTP 422 → code_iso2 hors Afripulse (54 pays africains)
   *   • HTTP 429 → rate-limit
   */
  const creerFichePays = async (
    payload: {
      code_iso2: string
      slogan?: string
      population?: number | null
      superficie_km2?: number | null
      biographie?: string
      contexte?: string
      monnaie?: string
      langue_officielle?: string
      langues_populaires?: string
      hymne_national?: string
      fuseau_horaire?: string
      image_couverture_url?: string
      image_drapeau_url?: string
      image_embleme_url?: string
      justification?: string
    },
  ): Promise<{ id: string, etat: string, created_at: string } | null> => {
    try {
      const reponse = await $fetch<ApiResponse<{ id: string, etat: string, created_at: string }>>(
        `${apiBase}/api/fiches-pays`,
        {
          method: 'POST',
          headers: { ...authHeaders(), 'Content-Type': 'application/json' },
          body: payload,
        },
      )
      if (!reponse.success || !reponse.data) {
        throw new Error(reponse.error || t('opportunite.erreurs.creation_impossible'))
      }
      return reponse.data
    }
    catch (e: any) {
      const status = e?.response?.status ?? e?.statusCode
      const message = e?.data?.error || e?.message || t('opportunite.erreurs.reseau')
      if (status === 409) {
        erreur.value = `Cette fiche pays existe déjà : ${message}`
      } else if (status === 422) {
        erreur.value = `Pays hors périmètre Afripulse : ${message}`
      } else if (status === 429) {
        erreur.value = `Quota dépassé : ${message}`
      } else {
        erreur.value = message
      }
      console.error('Erreur creerFichePays:', e)
      return null
    }
  }

  // ── US4 : Recommandations & galerie photos ────────────────────────

  /**
   * Lister les recommandations visiteurs d'une fiche (lecture publique paginée).
   * Ne retourne que les recommandations `active = TRUE AND deleted_at IS NULL`.
   * Auteurs supprimés anonymisés (`utilisateur_id = null`).
   *
   * @param ficheId UUID de la fiche pays
   * @param page numéro de page (>= 1, défaut 1)
   * @param parPage taille de page (1..50, défaut 10)
   * @returns `{ note_moyenne, nombre_total, recommandations }` ou `null` en cas d'erreur
   */
  const listerRecommandations = async (
    ficheId: string,
    page = 1,
    parPage = 10,
  ): Promise<{
    note_moyenne: number | null
    nombre_total: number
    recommandations: Array<{
      id: string
      utilisateur_id: string | null
      auteur_nom: string | null
      auteur_prenom: string | null
      auteur_photo_url: string | null
      note: number
      commentaire: string
      created_at: string
    }>
  } | null> => {
    try {
      const params = new URLSearchParams({ page: String(page), par_page: String(parPage) })
      const reponse = await $fetch<ApiResponse<any>>(
        `${apiBase}/api/fiches-pays/${ficheId}/recommandations?${params}`,
      )
      return reponse.data ?? null
    }
    catch (e) {
      console.error('Erreur listerRecommandations:', e)
      return null
    }
  }

  /**
   * Lister la galerie photos visiteurs d'une fiche (lecture publique paginée).
   * Auteurs supprimés anonymisés (`utilisateur_id = null`).
   *
   * @param ficheId UUID de la fiche pays
   * @param page numéro de page (>= 1, défaut 1)
   * @param parPage taille de page (1..60, défaut 12)
   * @returns `{ nombre_total, photos }` ou `null` en cas d'erreur
   */
  const listerGaleriePhotos = async (
    ficheId: string,
    page = 1,
    parPage = 12,
  ): Promise<{
    nombre_total: number
    photos: Array<{
      id: string
      chemin_fichier: string
      legende: string
      format: string
      largeur_px: number
      hauteur_px: number
      utilisateur_id: string | null
      auteur_nom: string | null
      auteur_prenom: string | null
      created_at: string
    }>
  } | null> => {
    try {
      const params = new URLSearchParams({ page: String(page), par_page: String(parPage) })
      const reponse = await $fetch<ApiResponse<any>>(
        `${apiBase}/api/fiches-pays/${ficheId}/galerie-photos?${params}`,
      )
      return reponse.data ?? null
    }
    catch (e) {
      console.error('Erreur listerGaleriePhotos:', e)
      return null
    }
  }

  /**
   * Soumettre une contribution multipart (photos + légendes).
   * Erreurs typées : 401, 413 (photo trop grande), 429 (rate-limit).
   */
  const soumettreContributionMultipart = async (
    ficheId: string,
    body: {
      section?: SectionAfripulse
      type_objet: 'photo_visiteur'
      type_contribution: 'ajout' | 'edition'
      photos: File[]
      legendes: string[]
      justification?: string
    },
  ): Promise<{ id: string, etat: string, created_at: string, nombre_photos: number } | null> => {
    try {
      const formData = new FormData()
      if (body.section) formData.append('section', body.section)
      formData.append('type_objet', body.type_objet)
      formData.append('type_contribution', body.type_contribution)
      if (body.justification) formData.append('justification', body.justification)
      body.photos.forEach(file => formData.append('photos', file))
      body.legendes.forEach(leg => formData.append('legendes', leg))

      const reponse = await $fetch<ApiResponse<any>>(
        `${apiBase}/api/fiches-pays/${ficheId}/contributions/multipart`,
        {
          method: 'POST',
          headers: authHeaders(),
          body: formData,
        },
      )
      if (!reponse.success || !reponse.data) throw new Error(reponse.error || t('opportunite.erreurs.upload_impossible'))
      return reponse.data
    }
    catch (e: any) {
      const status = e?.response?.status ?? e?.statusCode
      const message = e?.data?.error || e?.message || t('opportunite.erreurs.reseau')
      if (status === 413) erreur.value = `Photo trop volumineuse : ${message}`
      else if (status === 429) erreur.value = `Quota dépassé : ${message}`
      else erreur.value = message
      console.error('Erreur soumettreContributionMultipart:', e)
      return null
    }
  }

  /**
   * Uploader une image isolée pour une contribution (site, personnalité).
   * Retourne l'URL relative (`/uploads/...`) à placer dans le payload, ou null.
   */
  const uploaderImageContribution = async (fichier: File): Promise<string | null> => {
    try {
      const formData = new FormData()
      formData.append('image', fichier)
      const reponse = await $fetch<ApiResponse<{ url: string }>>(
        `${apiBase}/api/fiches-pays/contributions/upload-image`,
        {
          method: 'POST',
          headers: authHeaders(),
          body: formData,
        },
      )
      if (!reponse.success || !reponse.data?.url) {
        throw new Error(reponse.error || t('opportunite.erreurs.upload_impossible'))
      }
      return reponse.data.url
    }
    catch (e: any) {
      const status = e?.response?.status ?? e?.statusCode
      const message = e?.data?.error || e?.message || t('opportunite.erreurs.reseau')
      if (status === 413) erreur.value = `Image trop volumineuse : ${message}`
      else erreur.value = message
      console.error('Erreur uploaderImageContribution:', e)
      return null
    }
  }

  // ── US5 : Avis de visiteurs sur un site ──────────────────────────

  /**
   * Lister les avis visibles d'un site (paginé) + agrégats (note moyenne, total).
   * Lecture publique ; exclut les avis masqués/supprimés.
   */
  const listerAvisSite = async (
    siteId: string,
    page = 1,
    parPage = 10,
  ): Promise<AvisSiteListe | null> => {
    try {
      const params = new URLSearchParams({ page: String(page), par_page: String(parPage) })
      const reponse = await $fetch<ApiResponse<AvisSiteListe>>(
        `${apiBase}/api/sites-touristiques/${encodeURIComponent(siteId)}/avis?${params}`,
      )
      return reponse.data ?? null
    }
    catch (e) {
      console.error('Erreur listerAvisSite:', e)
      return null
    }
  }

  /**
   * Déposer ou mettre à jour son avis sur un site (upsert). Auth requise.
   * Erreurs typées : 401 (non connecté), 404 (site absent), 422 (validation).
   */
  const soumettreAvisSite = async (
    siteId: string,
    note: number,
    commentaire: string,
  ): Promise<{ id: string, note: number, commentaire: string, created_at: string } | null> => {
    try {
      const reponse = await $fetch<ApiResponse<{ id: string, note: number, commentaire: string, created_at: string }>>(
        `${apiBase}/api/sites-touristiques/${encodeURIComponent(siteId)}/avis`,
        {
          method: 'POST',
          headers: { ...authHeaders(), 'Content-Type': 'application/json' },
          body: { note, commentaire },
        },
      )
      if (!reponse.success || !reponse.data) throw new Error(reponse.error || t('opportunite.erreurs.soumission_impossible'))
      return reponse.data
    }
    catch (e: any) {
      const message = e?.data?.error || e?.message || t('opportunite.erreurs.reseau')
      erreur.value = message
      console.error('Erreur soumettreAvisSite:', e)
      return null
    }
  }

  /** Résout une URL d'image stockée (`/uploads/...` → préfixée par l'API ; http(s) inchangé). */
  const resoudreUrlImage = (url: string | null | undefined): string => {
    if (!url) return ''
    if (url.startsWith('http://') || url.startsWith('https://')) return url
    return `${apiBase}${url}`
  }

  // ────────────────────────────────────────────────────────────
  // Réactions, signalement, partage communautaire
  // ────────────────────────────────────────────────────────────

  /** Like/dislike (toggle) sur une fiche pays. Authentification requise. */
  const reagirFiche = async (
    ficheId: string,
    typeReaction: 'like' | 'dislike',
  ): Promise<ReactionFicheEtat | null> => {
    try {
      const reponse = await $fetch<ApiResponse<ReactionFicheEtat>>(
        `${apiBase}/api/fiches-pays/${encodeURIComponent(ficheId)}/reaction`,
        {
          method: 'POST',
          headers: { ...authHeaders(), 'Content-Type': 'application/json' },
          body: { type_reaction: typeReaction },
        },
      )
      return reponse.success ? reponse.data ?? null : null
    } catch (e) {
      console.error('Erreur reagirFiche:', e)
      return null
    }
  }

  /** Signaler une fiche pays. Au-delà du seuil, la fiche est bloquée. */
  const signalerFiche = async (
    ficheId: string,
    motif?: string,
  ): Promise<SignalementFicheEtat | null> => {
    try {
      const reponse = await $fetch<ApiResponse<SignalementFicheEtat>>(
        `${apiBase}/api/fiches-pays/${encodeURIComponent(ficheId)}/signalement`,
        {
          method: 'POST',
          headers: { ...authHeaders(), 'Content-Type': 'application/json' },
          body: { motif: motif || undefined },
        },
      )
      return reponse.success ? reponse.data ?? null : null
    } catch (e) {
      console.error('Erreur signalerFiche:', e)
      return null
    }
  }

  /**
   * Signaler une CONTRIBUTION individuelle (recette, site, personnalité, secteur,
   * savoir). Au-delà de 10 signalements distincts, la contribution est suspendue.
   */
  const signalerContribution = async (
    typeObjet: TypeObjetContribution,
    objetId: string,
    payload?: { motif?: string, description?: string },
  ): Promise<SignalementContributionEtat | null> => {
    try {
      const reponse = await $fetch<ApiResponse<SignalementContributionEtat>>(
        `${apiBase}/api/fiches-pays/contributions/${encodeURIComponent(typeObjet)}/${encodeURIComponent(objetId)}/signalement`,
        {
          method: 'POST',
          headers: { ...authHeaders(), 'Content-Type': 'application/json' },
          body: {
            motif: payload?.motif || undefined,
            description: payload?.description || undefined,
          },
        },
      )
      return reponse.success ? reponse.data ?? null : null
    } catch (e) {
      console.error('Erreur signalerContribution:', e)
      return null
    }
  }

  /** Partager une fiche dans le mur communautaire (légende facultative). */
  const partagerFiche = async (
    ficheId: string,
    legende?: string,
  ): Promise<PartageFicheAPI | null> => {
    try {
      const reponse = await $fetch<ApiResponse<PartageFicheAPI>>(
        `${apiBase}/api/fiches-pays/${encodeURIComponent(ficheId)}/partages`,
        {
          method: 'POST',
          headers: { ...authHeaders(), 'Content-Type': 'application/json' },
          body: { legende: legende || undefined },
        },
      )
      return reponse.success ? reponse.data ?? null : null
    } catch (e) {
      console.error('Erreur partagerFiche:', e)
      return null
    }
  }

  /** Liste paginée des fiches partagées (mur communautaire, public). */
  const listerPartagesFiches = async (
    page = 1,
    parPage = 20,
  ): Promise<PartageFicheListeAPI | null> => {
    try {
      const reponse = await $fetch<ApiResponse<PartageFicheListeAPI>>(
        `${apiBase}/api/fiches-pays/partages?page=${page}&par_page=${parPage}`,
        { headers: authHeaders() },
      )
      return reponse.success ? reponse.data ?? null : null
    } catch (e) {
      console.error('Erreur listerPartagesFiches:', e)
      return null
    }
  }

  // ── Sous-objets afripulse : réactions & partage communautaire (11k) ──

  /** Like/dislike (toggle) sur un sous-objet. Authentification requise. */
  const reagirElement = async (
    typeObjet: TypeObjetElement,
    objetId: string,
    typeReaction: 'like' | 'dislike',
  ): Promise<ReactionFicheEtat | null> => {
    try {
      const reponse = await $fetch<ApiResponse<ReactionFicheEtat>>(
        `${apiBase}/api/fiches-pays/elements/${encodeURIComponent(typeObjet)}/${encodeURIComponent(objetId)}/reaction`,
        {
          method: 'POST',
          headers: { ...authHeaders(), 'Content-Type': 'application/json' },
          body: { type_reaction: typeReaction },
        },
      )
      return reponse.success ? reponse.data ?? null : null
    } catch (e) {
      console.error('Erreur reagirElement:', e)
      return null
    }
  }

  /** Partager un sous-objet dans le mur communautaire (légende facultative). */
  const partagerElement = async (
    typeObjet: TypeObjetElement,
    objetId: string,
    legende?: string,
  ): Promise<PartageElementAPI | null> => {
    try {
      const reponse = await $fetch<ApiResponse<PartageElementAPI>>(
        `${apiBase}/api/fiches-pays/elements/${encodeURIComponent(typeObjet)}/${encodeURIComponent(objetId)}/partages`,
        {
          method: 'POST',
          headers: { ...authHeaders(), 'Content-Type': 'application/json' },
          body: { legende: legende || undefined },
        },
      )
      return reponse.success ? reponse.data ?? null : null
    } catch (e) {
      console.error('Erreur partagerElement:', e)
      return null
    }
  }

  /** Liste paginée des sous-objets partagés (mur communautaire, public). */
  const listerPartagesElements = async (
    page = 1,
    parPage = 20,
  ): Promise<PartageElementListeAPI | null> => {
    try {
      const reponse = await $fetch<ApiResponse<PartageElementListeAPI>>(
        `${apiBase}/api/fiches-pays/elements/partages?page=${page}&par_page=${parPage}`,
        { headers: authHeaders() },
      )
      return reponse.success ? reponse.data ?? null : null
    } catch (e) {
      console.error('Erreur listerPartagesElements:', e)
      return null
    }
  }

  return {
    chargement: readonly(chargement),
    erreur: readonly(erreur),
    listerFiches,
    obtenirFiche,
    listerRegions,
    // Réactions / signalement / partage
    reagirFiche,
    signalerFiche,
    signalerContribution,
    partagerFiche,
    listerPartagesFiches,
    // Sous-objets : réactions & partage communautaire
    reagirElement,
    partagerElement,
    listerPartagesElements,
    // Contributions
    soumettreContribution,
    listerContributions,
    listerContributeurs,
    // Afripulse (sections enrichies)
    soumettreContributionEnrichie,
    uploaderImageContribution,
    resoudreUrlImage,
    listerSitesTouristiques,
    obtenirSiteTouristique,
    listerSecteursOpportunites,
    obtenirSecteurOpportunite,
    listerRecettesCulinaires,
    obtenirRecetteCulinaire,
    listerPersonnalites,
    obtenirPersonnalite,
    listerSavoirsPratiques,
    // US3 / US4
    creerFichePays,
    listerRecommandations,
    listerGaleriePhotos,
    soumettreContributionMultipart,
    // US5 : avis de site
    listerAvisSite,
    soumettreAvisSite,
  }
}
