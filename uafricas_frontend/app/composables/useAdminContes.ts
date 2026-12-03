/**
 * Back-office des Contes du terroir (feature 027, US3).
 *
 * Les interfaces reprennent `models/admin/jeu_conte.rs`. L'éditeur voit les
 * deux secrets que le membre ne voit qu'après son geste (la vraie suite d'un
 * pari, la position d'un détail) : ces routes exigent `jeu.gerer`, la
 * relecture culturelle `conte.relire`.
 */
import type { ApiResponse } from '~/types/admin'

export type EtatConte = 'brouillon' | 'en_relecture' | 'approuve' | 'publie' | 'retire'

export const LIBELLES_ETAT_CONTE: Record<EtatConte, string> = {
  brouillon: 'Brouillon',
  en_relecture: 'En relecture',
  approuve: 'Approuvé',
  publie: 'Publié',
  retire: 'Retiré',
}

export const CLASSES_ETAT_CONTE: Record<EtatConte, string> = {
  brouillon: 'badge-ghost',
  en_relecture: 'badge-warning',
  approuve: 'badge-info',
  publie: 'badge-success',
  retire: 'badge-error',
}

export const LICENCES_CONTE = [
  { valeur: 'domaine_public', libelle: 'Domaine public' },
  { valeur: 'cc0', libelle: 'CC0' },
  { valeur: 'cc_by', libelle: 'CC BY' },
  { valeur: 'cc_by_sa', libelle: 'CC BY-SA' },
  { valeur: 'cession', libelle: 'Cession de droits écrite' },
]

export const MOTIFS_SIGNALEMENT_CONTE: Record<string, string> = {
  sacre: 'Sacré ou initiatique',
  inexact: 'Inexact',
  irrespectueux: 'Irrespectueux',
  droits: 'Droits',
  autre: 'Autre',
}

export interface ConteAdminListeAPI {
  id: string
  slug: string
  titre: string
  peuple: string | null
  etat: EtatConte
  motif_retrait: string | null
  nombre_scenes: number
  servable: boolean
  a_relire: boolean
  signalements_ouverts: number
  updated_at: string
}

export interface ConteChampsAPI {
  titre: string
  slug: string
  accroche: string | null
  duree_minutes: number
  couverture_url: string | null
  vignette_url: string | null
  morale: string | null
  morales_leurres: string[]
  proverbe_id: string | null
  peuple: string | null
  langue: string | null
  region: string | null
  type_source: 'collecte_orale' | 'archive' | 'reecriture' | null
  references_sources: string | null
  auteur_reecriture: string | null
  conteur: string | null
  collecteur: string | null
  date_collecte: string | null
  consentement_atteste: boolean
  licence_texte: string | null
  contexte_recit: string | null
  formule_ouverture: string | null
  formule_ouverture_langue: string | null
  formule_cloture: string | null
  formule_cloture_langue: string | null
}

export interface FragmentAdminAPI {
  moment: 'avant_pari' | 'apres_pari'
  texte: string
  texte_langue: string | null
  audio_url: string | null
  audio_langue_url: string | null
  credit_voix: string | null
  licence_voix: string | null
}

export interface PlacementAdminAPI {
  personnage_id: string
  nom: string
  silhouette_url: string | null
  largeur: number | null
  hauteur: number | null
  u: number
  v: number
  echelle: number
  miroir: boolean
}

export interface DetailAdminAPI {
  libelle: string
  indice: string
  indice_renforce: string | null
  explication: string
  u: number
  v: number
  tolerance: number
}

export interface SceneChampsAPI {
  titre: string
  texte_alternatif: string
  fond_url: string | null
  milieu_url: string | null
  avant_url: string | null
  largeur: number
  hauteur: number
  credit_auteur: string | null
  licence: string | null
  credit_source_url: string | null
  savez_vous: string | null
  savez_vous_mot: string | null
  savez_vous_traduction: string | null
}

export interface SceneAdminAPI extends SceneChampsAPI {
  id: string
  ordre: number
  poids_octets: number | null
  fragments: FragmentAdminAPI[]
  personnages: PlacementAdminAPI[]
  pari: { question: string, suites: string[], vraie: number } | null
  details: DetailAdminAPI[]
}

export interface VarianteAdminAPI {
  peuple: string
  resume: string
  source: string
  pays_ids: string[]
}

export interface ConteAdminAPI extends ConteChampsAPI {
  id: string
  etat: EtatConte
  publie_at: string | null
  motif_retrait: string | null
  cree_par: string | null
  updated_at: string
  pays: Array<{ pays_id: string, iso: string, nom: string, principal: boolean }>
  scenes: SceneAdminAPI[]
  variantes: VarianteAdminAPI[]
  epreuves: Array<{ id: string, origine: string, forme: string | null, etat: string, enonce: string, servable: boolean }>
  relectures: Array<{ id: string, relecteur_nom: string, qualite: string, decision: 'approuve' | 'renvoye', motif: string | null, empreinte: string, created_at: string }>
  servable: boolean
  a_relire: boolean
}

export interface PersonnageAdminAPI {
  id?: string
  slug?: string | null
  nom: string
  nom_langue: string | null
  langue: string | null
  trait: string
  symbolique: string
  tradition: string | null
  silhouette_url: string | null
  largeur: number | null
  hauteur: number | null
  credit_auteur: string | null
  licence: string | null
  credit_source_url: string | null
}

export interface SignalementConteAPI {
  id: string
  conte_id: string
  conte_titre: string
  conte_slug: string
  motif: string
  texte: string | null
  membre: string
  created_at: string
  traite_at: string | null
}

export interface ManqueAPI { objet: string, champ: string }

export interface MediaConteAPI {
  url: string
  vignette_url: string | null
  largeur: number | null
  hauteur: number | null
  octets: number
}

export type NatureMediaConte = 'fond' | 'couche' | 'silhouette' | 'couverture' | 'audio'

/** Libellés lisibles des champs signalés par la soumission. */
export const LIBELLES_CHAMPS: Record<string, string> = {
  titre: 'titre',
  couverture_url: 'image de couverture',
  morale: 'morale',
  morales_leurres: 'fausses morales (2 ou 3)',
  peuple: 'peuple ou communauté',
  langue: 'langue',
  contexte_recit: 'contexte du récit',
  licence_texte: 'licence du texte',
  type_source: 'type de source',
  conteur: 'conteur',
  collecteur: 'collecteur',
  date_collecte: 'date de collecte',
  consentement_atteste: 'consentement écrit du conteur',
  auteur_reecriture: 'auteur de la réécriture',
  references_sources: 'références des sources',
  pays: 'pays ou région',
  proverbe_id: 'proverbe lié (doit être un proverbe publié)',
  fond_url: 'fond du décor',
  credit_auteur: 'crédit du décor',
  licence: 'licence du décor',
  narration: 'narration',
}

export const conteChampsVides = (c: ConteAdminAPI): ConteChampsAPI => ({
  titre: c.titre,
  slug: c.slug,
  accroche: c.accroche,
  duree_minutes: c.duree_minutes,
  couverture_url: c.couverture_url,
  vignette_url: c.vignette_url,
  morale: c.morale,
  morales_leurres: [...c.morales_leurres, '', '', ''].slice(0, 3),
  proverbe_id: c.proverbe_id,
  peuple: c.peuple,
  langue: c.langue,
  region: c.region,
  type_source: c.type_source,
  references_sources: c.references_sources,
  auteur_reecriture: c.auteur_reecriture,
  conteur: c.conteur,
  collecteur: c.collecteur,
  date_collecte: c.date_collecte,
  consentement_atteste: c.consentement_atteste,
  licence_texte: c.licence_texte,
  contexte_recit: c.contexte_recit,
  formule_ouverture: c.formule_ouverture,
  formule_ouverture_langue: c.formule_ouverture_langue,
  formule_cloture: c.formule_cloture,
  formule_cloture_langue: c.formule_cloture_langue,
})

export const sceneChamps = (s?: SceneAdminAPI): SceneChampsAPI => ({
  titre: s?.titre ?? '',
  texte_alternatif: s?.texte_alternatif ?? '',
  fond_url: s?.fond_url ?? null,
  milieu_url: s?.milieu_url ?? null,
  avant_url: s?.avant_url ?? null,
  largeur: s?.largeur ?? 2400,
  hauteur: s?.hauteur ?? 800,
  credit_auteur: s?.credit_auteur ?? null,
  licence: s?.licence ?? null,
  credit_source_url: s?.credit_source_url ?? null,
  savez_vous: s?.savez_vous ?? null,
  savez_vous_mot: s?.savez_vous_mot ?? null,
  savez_vous_traduction: s?.savez_vous_traduction ?? null,
})

/** Message d'erreur lisible d'un appel admin (corps `ApiResponse` ou erreur réseau). */
export const messageErreurConte = (e: unknown, defaut = 'L\'opération a échoué.') => {
  const err = e as { data?: { error?: string } }
  const brut = err?.data?.error
  if (!brut) return defaut
  return brut.replace(/^(Validation|Conflit|Non trouvé|NonTrouve|Accès interdit|Acces interdit) ?: ?/, '')
}

/** Les manques renvoyés par une soumission refusée (400 avec `data.manques`). */
export const manquesSoumission = (e: unknown): ManqueAPI[] => {
  const err = e as { data?: { data?: { manques?: ManqueAPI[] } } }
  return err?.data?.data?.manques ?? []
}

export const useAdminContes = () => {
  const { adminFetch } = useAdmin()
  const base = '/api/admin/jeu/contes'
  const lire = async <T>(chemin: string) => (await adminFetch<ApiResponse<T>>(`${base}${chemin}`)).data as T
  const ecrire = async <T>(methode: 'POST' | 'PUT' | 'DELETE', chemin: string, body?: unknown) =>
    (await adminFetch<ApiResponse<T>>(`${base}${chemin}`, { method: methode, body })).data as T

  return {
    lister: () => lire<ConteAdminListeAPI[]>(''),
    obtenir: (id: string) => lire<ConteAdminAPI>(`/${id}`),
    creer: (titre: string) => ecrire<{ id: string, slug: string }>('POST', '', { titre }),
    modifier: (id: string, champs: ConteChampsAPI) =>
      ecrire<ConteAdminAPI>('PUT', `/${id}`, { ...champs, morales_leurres: champs.morales_leurres.filter(l => l.trim()) }),
    definirPays: (id: string, pays: Array<{ pays_id: string, principal: boolean }>) =>
      ecrire<ConteAdminAPI>('PUT', `/${id}/pays`, pays),
    creerScene: (id: string, scene: SceneChampsAPI) =>
      ecrire<{ scene_id: string, alerte_poids: boolean, conte: ConteAdminAPI }>('POST', `/${id}/scenes`, scene),
    modifierScene: (id: string, sid: string, scene: SceneChampsAPI) =>
      ecrire<{ alerte_poids: boolean, conte: ConteAdminAPI }>('PUT', `/${id}/scenes/${sid}`, scene),
    supprimerScene: (id: string, sid: string) => ecrire<ConteAdminAPI>('DELETE', `/${id}/scenes/${sid}`),
    ordonnerScenes: (id: string, ordre: string[]) => ecrire<ConteAdminAPI>('PUT', `/${id}/scenes/ordre`, ordre),
    definirFragments: (id: string, sid: string, fragments: FragmentAdminAPI[]) =>
      ecrire<ConteAdminAPI>('PUT', `/${id}/scenes/${sid}/fragments`, fragments),
    definirPlacements: (id: string, sid: string, placements: Array<Pick<PlacementAdminAPI, 'personnage_id' | 'u' | 'v' | 'echelle' | 'miroir'>>) =>
      ecrire<ConteAdminAPI>('PUT', `/${id}/scenes/${sid}/personnages`, placements),
    definirPari: (id: string, sid: string, pari: { question: string, suites: string[], vraie: number }) =>
      ecrire<ConteAdminAPI>('PUT', `/${id}/scenes/${sid}/pari`, pari),
    supprimerPari: (id: string, sid: string) => ecrire<ConteAdminAPI>('DELETE', `/${id}/scenes/${sid}/pari`),
    definirDetails: (id: string, sid: string, details: DetailAdminAPI[]) =>
      ecrire<ConteAdminAPI>('PUT', `/${id}/scenes/${sid}/details`, details),
    definirVariantes: (id: string, variantes: VarianteAdminAPI[]) =>
      ecrire<ConteAdminAPI>('PUT', `/${id}/variantes`, variantes),
    definirEpreuves: (id: string, epreuves: string[]) => ecrire<ConteAdminAPI>('PUT', `/${id}/epreuves`, epreuves),
    soumettre: (id: string) => ecrire<ConteAdminAPI>('POST', `/${id}/soumettre`),
    publier: (id: string) => ecrire<ConteAdminAPI>('POST', `/${id}/publier`),
    retirer: (id: string, motif: string, texte?: string) => ecrire<ConteAdminAPI>('POST', `/${id}/retirer`, { motif, texte }),
    supprimer: (id: string) => ecrire<{ supprime: boolean }>('DELETE', `/${id}`),
    deposerMedia: (nature: NatureMediaConte, fichier: File) => {
      const corps = new FormData()
      corps.append('nature', nature)
      corps.append('fichier', fichier)
      return ecrire<MediaConteAPI>('POST', '/medias', corps)
    },
    listerPersonnages: () => lire<PersonnageAdminAPI[]>('/personnages'),
    creerPersonnage: (p: PersonnageAdminAPI) => ecrire<{ id: string, slug: string }>('POST', '/personnages', p),
    modifierPersonnage: (pid: string, p: PersonnageAdminAPI) => ecrire<{ id: string }>('PUT', `/personnages/${pid}`, p),
    fileRelecture: () => lire<ConteAdminListeAPI[]>('/relecture'),
    approuver: (id: string, qualite: string) =>
      ecrire<ConteAdminAPI>('POST', `/${id}/approuver`, { qualite, atteste_non_sacre: true }),
    renvoyer: (id: string, qualite: string, motif: string) =>
      ecrire<ConteAdminAPI>('POST', `/${id}/renvoyer`, { qualite, motif }),
    listerSignalements: () => lire<SignalementConteAPI[]>('/signalements'),
    traiterSignalement: (sid: string) => ecrire<{ traite: boolean }>('POST', `/signalements/${sid}/traiter`),
    /** Pays d'Afrique (référentiel public). */
    listerPays: async () => {
      const tous = (await adminFetch<ApiResponse<Array<{ id: string, nom: string, continent?: string | null }>>>('/api/pays')).data ?? []
      const afrique = tous.filter(p => p.continent === 'Afrique')
      return (afrique.length ? afrique : tous).sort((a, b) => a.nom.localeCompare(b.nom, 'fr'))
    },
    /** Proverbes Codimoi publiés, pour relier une morale à un proverbe. */
    chercherProverbes: async (recherche: string) => {
      const r = await adminFetch<ApiResponse<{ data: Array<{ id: string, contenu: string, groupe_ethnique: string | null }> }>>(
        '/api/admin/codimoi',
        { params: { type_codimoi: 'proverbe_adage', etat: 'publie', recherche, par_page: 20 } },
      )
      return r.data?.data ?? []
    },
  }
}
