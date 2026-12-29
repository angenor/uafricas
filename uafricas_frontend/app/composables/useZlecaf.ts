/**
 * AfroZmarket (migration 56) : filières de chaque pays et annuaire des acteurs
 * de la ZLECAf. Lecture publique sous `/api/zlecaf` ; inscription d'un acteur
 * par un membre, publiée après vérification du back-office.
 */

interface ApiResponse<T> {
  success: boolean
  data: T | null
  error: string | null
}

export type TypeActeur =
  | 'autorite_commerce'
  | 'chambre_commerce'
  | 'organisme_filiere'
  | 'normes_controle'
  | 'vendeur'
  | 'transporteur'
  | 'transitaire'
  // Migration 120
  | 'douane'
  | 'sante_vegetale'
  | 'promotion_export'
  | 'paiement_assurance'
  | 'juriste_interprete'
  | 'acheteur'
  | 'entrepot'
  | 'port_chargeur'
  | 'autre_metier'

export type Portee = 'national' | 'continental'
export type EtatActeur = 'en_attente' | 'publie' | 'refuse' | 'suspendu'

/** Ordre d'affichage : des institutions vers les opérateurs. */
export const TYPES_ACTEUR: Array<{ valeur: TypeActeur, libelle: string, pluriel: string, icone: string, aide: string }> = [
  { valeur: 'autorite_commerce', libelle: 'Autorité du commerce', pluriel: 'Autorités du commerce', icone: 'fa-solid fa-landmark', aide: 'Ministère, direction du commerce extérieur, point focal ZLECAf.' },
  { valeur: 'chambre_commerce', libelle: 'Chambre de commerce', pluriel: 'Chambres de commerce', icone: 'fa-solid fa-building', aide: "Chambre de commerce et d'industrie, chambre d'agriculture." },
  { valeur: 'organisme_filiere', libelle: 'Organisme de filière', pluriel: 'Organismes de filière', icone: 'fa-solid fa-seedling', aide: 'Conseil, office ou interprofession qui encadre un produit.' },
  { valeur: 'normes_controle', libelle: 'Normes et contrôles', pluriel: 'Normes et contrôles', icone: 'fa-solid fa-clipboard-check', aide: 'Normalisation, certification, analyses et contrôles à l’importation.' },
  { valeur: 'vendeur', libelle: 'Vendeur ou exportateur', pluriel: 'Vendeurs et exportateurs', icone: 'fa-solid fa-store', aide: 'Producteur, coopérative, négociant, exportateur.' },
  { valeur: 'transporteur', libelle: 'Transporteur', pluriel: 'Transporteurs', icone: 'fa-solid fa-truck', aide: 'Transport routier, maritime, aérien ou ferroviaire.' },
  { valeur: 'transitaire', libelle: 'Transitaire', pluriel: 'Transitaires', icone: 'fa-solid fa-boxes-stacked', aide: 'Commissionnaire en douane, logistique, dédouanement.' },
  { valeur: 'douane', libelle: 'Douane', pluriel: 'Douanes', icone: 'fa-solid fa-id-badge', aide: 'Administration qui calcule les droits et laisse passer.' },
  { valeur: 'sante_vegetale', libelle: 'Santé des plantes et des animaux', pluriel: 'Santé des plantes et des animaux', icone: 'fa-solid fa-leaf', aide: 'Service qui délivre le certificat des produits agricoles.' },
  { valeur: 'promotion_export', libelle: 'Promotion des exportations', pluriel: 'Promotion des exportations', icone: 'fa-solid fa-bullhorn', aide: 'Agence qui prépare les entreprises à vendre ailleurs.' },
  { valeur: 'paiement_assurance', libelle: 'Paiement ou assurance', pluriel: 'Paiement et assurances', icone: 'fa-solid fa-coins', aide: 'Payer, être payé, être couvert.' },
  { valeur: 'juriste_interprete', libelle: 'Juriste ou interprète', pluriel: 'Juristes et interprètes', icone: 'fa-solid fa-language', aide: 'Un contrat clair, dans les deux langues.' },
  { valeur: 'acheteur', libelle: 'Acheteur ou importateur', pluriel: 'Acheteurs et importateurs', icone: 'fa-solid fa-box', aide: 'Entreprise qui cherche des fournisseurs.' },
  { valeur: 'entrepot', libelle: 'Entrepôt et froid', pluriel: 'Entrepôts et froid', icone: 'fa-solid fa-warehouse', aide: 'Garder la marchandise en bon état.' },
  { valeur: 'port_chargeur', libelle: 'Port ou chargeur', pluriel: 'Ports et chargeurs', icone: 'fa-solid fa-anchor', aide: 'Port, conseil des chargeurs.' },
  { valeur: 'autre_metier', libelle: 'Autre métier', pluriel: 'Autres métiers', icone: 'fa-solid fa-plus', aide: 'À préciser.' },
]

/** Seuls ces types peuvent couvrir tout le continent (règle tenue aussi en base). */
export const TYPES_CONTINENTAUX: TypeActeur[] = ['vendeur', 'transporteur', 'transitaire']

export const typeActeur = (valeur: string) => TYPES_ACTEUR.find(t => t.valeur === valeur)

export const LIBELLES_ETAT: Record<EtatActeur, string> = {
  en_attente: 'En vérification',
  publie: 'Publiée',
  refuse: 'Refusée',
  suspendu: 'Suspendue',
}

/** Icône d'une famille de filières (les filières n'ont pas d'icône propre). */
export const ICONES_FAMILLE: Record<string, string> = {
  agriculture: 'fa-solid fa-seedling',
  peche_elevage: 'fa-solid fa-fish',
  mines: 'fa-solid fa-gem',
  energie: 'fa-solid fa-bolt',
  industrie: 'fa-solid fa-industry',
  services: 'fa-solid fa-suitcase',
}

/** Outils officiels de la ZLECAf : tarifs et règles d'origine. */
export const OUTILS_ZLECAF = {
  etariff: 'https://etariff.au-afcfta.org/',
  regles_origine: 'https://au-afcfta.org/wp-content/uploads/2024/02/RoO-Manual-English.pdf',
}

export const FAMILLES_FILIERE: Record<string, string> = {
  agriculture: 'Agriculture et forêt',
  peche_elevage: 'Pêche et élevage',
  mines: 'Mines',
  energie: 'Énergie',
  industrie: 'Industrie',
  services: 'Services',
}

export interface FiliereAPI {
  id: string
  slug: string
  nom: string
  famille: string
  nb_pays: number
  /** Pays qui l'achètent au reste de l'Afrique (migration 64). */
  nb_importateurs: number
  icone: string | null
}

export interface FilierePaysAPI {
  id: string
  slug: string
  nom: string
  famille: string
  rang: number
  precision: string | null
}

export interface PaysCarteAPI {
  id: string
  nom: string
  code_iso2: string
  nb_filieres: number
  nb_acteurs: number
  a_filiere: boolean
  /** Rang (1 à 10) de la filière demandée dans ce pays. */
  rang_filiere: number | null
  /** Migration 67 : `ouvert` (un référent tient l'annuaire du pays) ou `bientot`. */
  lancement: Lancement
}

export type Lancement = 'ouvert' | 'bientot'

export const LIBELLES_LANCEMENT: Record<Lancement, string> = {
  ouvert: 'Ouvert',
  bientot: 'Bientôt',
}

export interface PaysRefAPI {
  id: string
  nom: string
  code_iso2: string
}

export interface ActeurAPI {
  id: string
  type_acteur: TypeActeur
  nom: string
  description: string
  portee: Portee
  pays: PaysRefAPI | null
  ville: string | null
  adresse: string | null
  telephone: string | null
  email: string | null
  site_web: string | null
  logo_url: string | null
  filieres: Array<{ id: string, slug: string, nom: string }>
  /** `publique` : fiche rédigée par l'équipe d'après `source_url`, pas encore reprise par l'organisation. */
  origine: 'inscription' | 'publique'
  /** Migration 120 : métier écrit à la main, agrément déclaré, zone de travail, trajets. */
  metier_libre?: string | null
  licence?: string | null
  zone?: 'pays' | 'region' | 'afrique'
  union_code?: string | null
  modes?: string[]
  produits_libres?: string[]
  routes?: Array<[string, string]>
  niveau?: number | null
  membre_id?: string
  source_url?: string | null
  /** Date de la vérification par l'équipe. */
  valide_at?: string | null
  etat?: EtatActeur
  motif_refus?: string | null
  created_at?: string
}

export interface ActeurListeAPI {
  acteurs: ActeurAPI[]
  total: number
  page: number
  par_page: number
}

export interface PaysZlecafAPI {
  /** Annonces publiées qui ciblent ce pays. */
  nb_annonces: number
  pays: PaysRefAPI
  filieres: FilierePaysAPI[]
  acteurs: ActeurAPI[]
  acteurs_continentaux: ActeurAPI[]
  /** Ce que le pays achète au reste de l'Afrique, classé (tout, pas seulement les premières). */
  importations: ImportationAPI[]
  lancement: Lancement
  ouvert_at: string | null
  /** Référents du pays, nommés publiquement. */
  referents: Array<{ utilisateur_id: string, nom: string }>
}

// ─── Référents et revendications (migration 67) ─────────────────────────────

export type EtatRevendication = 'en_attente' | 'acceptee' | 'refusee'

export const LIBELLES_REVENDICATION: Record<EtatRevendication, string> = {
  en_attente: 'En examen',
  acceptee: 'Acceptée',
  refusee: 'Refusée',
}

export interface RevendicationAPI {
  id: string
  acteur_id: string
  acteur_nom: string
  type_acteur: TypeActeur
  pays_nom: string | null
  pays_iso2: string | null
  demandeur_id: string
  demandeur_nom: string
  fonction: string
  message: string
  etat: EtatRevendication
  motif_refus: string | null
  created_at: string
  decide_at: string | null
}

export interface PaysReferentAPI {
  id: string
  nom: string
  code_iso2: string
  lancement: Lancement
  nb_en_attente: number
  nb_revendications: number
  nb_publies: number
}

export interface FournisseurAPI {
  code_iso2: string
  nom: string
  /** Part de la valeur importée, en %. */
  part: number
}

/** Une filière achetée par un pays au reste de l'Afrique (BACI, CEPII). */
export interface ImportationAPI {
  filiere: { id: string, slug: string, nom: string }
  famille: string
  rang: number
  /** Millions de dollars par an, moyenne de la période. */
  valeur_musd: number
  periode: string
  /** Le pays acheteur. */
  pays: PaysRefAPI
  fournisseurs: FournisseurAPI[]
}

export interface ProducteurAPI {
  id: string
  nom: string
  code_iso2: string
  rang: number
  precision: string | null
}

export interface FiliereDetailAPI {
  id: string
  slug: string
  nom: string
  famille: string
  icone: string | null
  description: string | null
  producteurs: ProducteurAPI[]
  /** Pays qui l'achètent, du plus gros au plus petit. */
  importateurs: ImportationAPI[]
  acteurs: ActeurAPI[]
  nb_offres: number
  nb_demandes: number
}

/** Source des importations, citée sous chaque tableau. */
export const SOURCE_IMPORTATIONS =
  'Importations venues d’autres pays d’Afrique, moyenne annuelle 2022-2024, d’après la base BACI du CEPII (via l’OEC).'

/** « 2,3 Md$ », « 290 M$ », « 0,4 M$ » : un ordre de grandeur, pas une comptabilité. */
export const formaterMusd = (musd: number): string => {
  if (musd >= 1000) return `${(musd / 1000).toLocaleString('fr-FR', { maximumFractionDigits: 1 })} Md$`
  if (musd >= 10) return `${Math.round(musd).toLocaleString('fr-FR')} M$`
  return `${musd.toLocaleString('fr-FR', { maximumFractionDigits: 1 })} M$`
}

export interface ActeurSaisie {
  type_acteur: TypeActeur | ''
  nom: string
  description: string
  portee: Portee
  pays_id: string | null
  ville: string
  adresse: string
  telephone: string
  email: string
  site_web: string
  filieres: string[]
}

export interface FiltresActeurs {
  type_acteur?: string
  pays?: string
  filiere?: string
  recherche?: string
  page?: number
}

/** Message lisible d'une erreur d'API (`Validation: …` → `…`). */
export const messageErreurZlecaf = (e: unknown): string => {
  const brut = (e as { data?: { error?: string } })?.data?.error
  return brut ? brut.replace(/^[A-Za-zé ]+:\s*/, '') : 'Une erreur est survenue. Réessayez.'
}

export const useZlecaf = () => {
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()

  const entetes = (): Record<string, string> => {
    const token = userStore.accessToken
    return token ? { Authorization: `Bearer ${token}` } : {}
  }

  const appel = async <T>(
    chemin: string,
    options: { method?: 'GET' | 'POST' | 'PUT' | 'DELETE', body?: unknown, query?: Record<string, unknown> } = {},
  ): Promise<T | null> => {
    const lancer = () => $fetch<ApiResponse<T>>(`${apiBase}/api${chemin}`, {
      method: options.method ?? 'GET',
      body: options.body as Record<string, unknown> | undefined,
      query: options.query,
      headers: entetes(),
    })
    try {
      return (await lancer()).data
    }
    catch (e) {
      const statut = (e as { status?: number })?.status ?? (e as { statusCode?: number })?.statusCode
      if (statut === 401 && userStore.accessToken && await refreshAccessToken()) return (await lancer()).data
      throw e
    }
  }

  /** Les champs vides partent absents : le serveur n'a pas à trier des chaînes vides. */
  const nettoyer = (f: FiltresActeurs) =>
    Object.fromEntries(Object.entries(f).filter(([, v]) => v !== undefined && v !== '' && v !== null))

  return {
    listerFilieres: () => appel<FiliereAPI[]>('/zlecaf/filieres'),
    carte: (filiere?: string) => appel<PaysCarteAPI[]>('/zlecaf/carte', { query: filiere ? { filiere } : {} }),
    obtenirFiliere: (slug: string) => appel<FiliereDetailAPI>(`/zlecaf/filieres/${encodeURIComponent(slug)}`),
    obtenirPays: (iso2: string) => appel<PaysZlecafAPI>(`/zlecaf/pays/${encodeURIComponent(iso2)}`),
    listerActeurs: (f: FiltresActeurs) => appel<ActeurListeAPI>('/zlecaf/acteurs', { query: nettoyer(f) }),
    obtenirActeur: (id: string) => appel<ActeurAPI>(`/zlecaf/acteurs/${id}`),
    mesActeurs: () => appel<ActeurAPI[]>('/zlecaf/acteurs/miens'),
    inscrire: (s: ActeurSaisie) => appel<ActeurAPI>('/zlecaf/acteurs', { method: 'POST', body: s }),
    modifier: (id: string, s: ActeurSaisie) => appel<ActeurAPI>(`/zlecaf/acteurs/${id}`, { method: 'PUT', body: s }),
    retirer: (id: string) => appel<{ id: string }>(`/zlecaf/acteurs/${id}`, { method: 'DELETE' }),

    // « C'est mon organisation »
    revendiquer: (id: string, fonction: string, message: string) =>
      appel<{ id: string, etat: EtatRevendication }>(`/zlecaf/acteurs/${id}/revendiquer`, { method: 'POST', body: { fonction, message } }),
    mesRevendications: () => appel<RevendicationAPI[]>('/zlecaf/revendications/miennes'),

    // Espace référent : liste vide = le membre n'est référent d'aucun pays
    mesPaysReferent: () => appel<PaysReferentAPI[]>('/zlecaf/referent/pays'),
    acteursReferent: (pays?: string, etat?: EtatActeur | '') =>
      appel<ActeurAPI[]>('/zlecaf/referent/acteurs', { query: nettoyer({ pays, etat }) }),
    publierReferent: (id: string) => appel<ActeurAPI>(`/zlecaf/referent/acteurs/${id}/publier`, { method: 'POST', body: {} }),
    refuserReferent: (id: string, motif: string) =>
      appel<ActeurAPI>(`/zlecaf/referent/acteurs/${id}/refuser`, { method: 'POST', body: { motif } }),
    suspendreReferent: (id: string, motif: string) =>
      appel<ActeurAPI>(`/zlecaf/referent/acteurs/${id}/suspendre`, { method: 'POST', body: { motif } }),
    creerFichePublique: (s: ActeurSaisie, source_url: string) =>
      appel<ActeurAPI>('/zlecaf/referent/acteurs', { method: 'POST', body: { ...s, source_url } }),
    revendicationsReferent: (etat?: EtatRevendication | '') =>
      appel<RevendicationAPI[]>('/zlecaf/referent/revendications', { query: nettoyer({ etat }) }),
    accepterRevendication: (id: string) =>
      appel<RevendicationAPI>(`/zlecaf/referent/revendications/${id}/accepter`, { method: 'POST', body: {} }),
    refuserRevendication: (id: string, motif: string) =>
      appel<RevendicationAPI>(`/zlecaf/referent/revendications/${id}/refuser`, { method: 'POST', body: { motif } }),
  }
}
