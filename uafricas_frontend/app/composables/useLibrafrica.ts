/**
 * Librafrica (`/bibliotheque/numerique`) : classement, bibliothèque, fiche.
 * L'écran est dans l'adresse : rien pour l'accueil, `?vue=pays` pour chercher
 * par pays, `?territoire=` pour un pays, `?vue=etageres` et les filtres pour la bibliothèque, `?cote=` (celle du
 * code QR) ou `?titre=` pour une fiche, `?vue=feuille|etiquette` à imprimer ; `?vue=partager` pour
 * déposer, `?depot=` et `?accord=` pour l'auteur, `?signer=` pour un co-auteur ; `?cote=…&vue=lire`
 * pour lire, `?vue=contributions` (demandes, accès, signalements), `?vue=copies` (sans connexion).
 */
import type { InjectionKey, Ref } from 'vue'

export interface TypeLibrafrica {
  cle: string, nom: string, famille: string, feminin: boolean
  fond: string, encre: string, carte: string, accent: string
}
export interface ClassementLibrafrica {
  rayons: { cle: string, nom: string }[]
  familles: { cle: string, rayon: string, nom: string }[]
  types: TypeLibrafrica[]
  domaines: { cle: string, nom: string }[]
  metiers: { cle: string, nom: string, ligne_par_defaut: string | null }[]
  territoires: { code: string, nom: string, region: string, titres: number }[]
}
export type AccesLibrafrica = 'libre' | 'lecture' | 'extrait' | 'bibliotheque' | 'attente' | 'membres' | 'date' | 'personnes' | 'demande' | 'fiche' | 'signale'
export interface CarteLibrafrica {
  ref: string
  cote: string | null
  titre: string
  titre_court: string | null
  auteurs: string | null
  annee: number | null
  /** Vide pour un ancien « Mémoire » ou « Thèse », que l'auteur doit préciser. */
  type: string | null
  famille: string | null
  rayon: string | null
  type_document: string
  domaine: string | null
  domaine_libre: string | null
  territoires: string[]
  lieu: string | null
  /** Repère de la carte de Librafrica, pas une longitude. */
  carte_x: number | null
  carte_y: number | null
  garde_a: string | null
  echelle: string | null
  forme: string
  acces: AccesLibrafrica
  image: string | null
  /** L'auteur a écrit ce qui a été trouvé. */
  minute: boolean
  /** Avec le filtre d'un métier : la phrase écrite pour lui. */
  ligne?: string
  trouvaille?: { passage: string | null, ou: string[], voisin: boolean }
}
export interface FicheLibrafrica extends CarteLibrafrica {
  id: string
  /** L'auteur a signé un accord : lui seul en change les termes. */
  signe: boolean
  ouvert_le: string | null
  telechargement: string
  usages: string[]
  probleme: string | null
  trouve: string | null
  en_faire: string | null
  limite: string | null
  description: string
  lignes: { metier: string, texte: string }[]
  commandee_par: string | null
  a_reprendre: string[]
  a_refaire: string[]
  projet: string | null
  depot: string | null
  editeur: string | null
  lien: string | null
  document: string | null
  telechargeable: boolean
  a_propos_auteur: string | null
  accord_le: string | null
  date_publication: string | null
  ajoute_le: string
  avant: CarteLibrafrica[]
  apres: CarteLibrafrica[]
  cousins: CarteLibrafrica[]
}
/** Nombres de titres, tenus par le serveur : la page n'en montre qu'une partie. */
export interface ComptesLibrafrica {
  pays: Record<string, number>
  regions: Record<string, number>
  zones: { af?: number, am?: number }
  familles: Record<string, number>
  domaines: Record<string, number>
}
export interface ResultatsLibrafrica {
  titres: CarteLibrafrica[]
  total: number
  pages: number
  rayons: Record<string, number>
  en_ligne: number
  comptes: ComptesLibrafrica
  racines: string[]
}

export const CLE_LIBRAFRICA: InjectionKey<{ classement: Ref<ClassementLibrafrica | null> }> = Symbol('librafrica')

export const FILTRES_LIBRAFRICA = ['q', 'rayon', 'famille', 'type', 'domaine', 'metier', 'echelle', 'pays', 'auteur', 'de', 'a', 'forme'] as const
export type FiltreLibrafrica = typeof FILTRES_LIBRAFRICA[number]

export function useLibrafrica() {
  const { public: { apiBaseUrl, siteUrl } } = useRuntimeConfig()
  const apiBase = apiBaseUrl as string
  const { t, te } = useI18n({ useScope: 'global' })
  const nomTerritoire = useNomTerritoire()
  const classement = inject(CLE_LIBRAFRICA, null)?.classement ?? ref<ClassementLibrafrica | null>(null)

  const lire = async <T>(chemin: string, query: Record<string, unknown> = {}) =>
    (await $fetch<{ data: T }>(`${apiBase}/api/librafrica${chemin}`, { query })).data

  /** Les noms du classement sont dans les messages ; un nom ajouté en base s'affiche tel quel. */
  const nommer = (groupe: 'types' | 'familles' | 'domaines' | 'rayons' | 'metiers', cle: string) =>
    te(`librafrica.${groupe}.${cle}`) || te(`librafrica.${groupe}.${cle}`, 'fr')
      ? t(`librafrica.${groupe}.${cle}`)
      : (classement.value?.[groupe].find(x => x.cle === cle)?.nom ?? cle)

  /** Le vrai nom d'un titre : « Thèse de doctorat », ou l'ancien type s'il reste à préciser. */
  const nomType = (c: CarteLibrafrica) => {
    if (c.type) return nommer('types', c.type)
    const cle = CLES_TYPE_DOCUMENT[c.type_document]
    return cle ? t(cle) : c.type_document
  }
  const feminin = (c: CarteLibrafrica) => classement.value?.types.find(x => x.cle === c.type)?.feminin ?? c.type_document === 'Thèse'
  /** « cette thèse », « ce mémoire », « cet article ». */
  const ce = (c: CarteLibrafrica) => {
    if (!c.type || c.type === 'autre') return t('librafrica.vie.ce_travail')
    const nom = nomType(c).replace(/^Autre /, '')
    const court = (t('librafrica.vie.mot_entier') === '1' ? nom : c.famille === 'diplome' ? nom.split(' ')[0]! : nom).toLowerCase()
    return t(`librafrica.vie.ce_${feminin(c) ? 'f' : /^[aeiouyéèêhœ]/.test(court) ? 'v' : 'm'}`, { type: court })
  }
  const nomDomaine = (c: CarteLibrafrica) =>
    c.domaine === 'autre' && c.domaine_libre ? c.domaine_libre : c.domaine ? nommer('domaines', c.domaine) : ''
  const nomPays = (code: string) =>
    nomTerritoire(classement.value?.territoires.find(x => x.code === code.toUpperCase())?.nom ?? code, code)
  /** « Kinshasa, RD Congo » ; le pays seul quand le lieu est le pays. */
  const nomLieu = (c: CarteLibrafrica) => {
    const pays = c.territoires.map(nomPays)
    const lieuEstPays = c.lieu && classement.value?.territoires.some(x => x.nom === c.lieu)
    return [...new Set([lieuEstPays ? null : c.lieu, pays.length > 2 ? null : pays.join(', ')])].filter(Boolean).join(', ')
  }
  const lieuCourt = (c: CarteLibrafrica) => {
    const iso = c.lieu && classement.value?.territoires.find(x => x.nom === c.lieu)?.code
    return iso ? nomPays(iso) : (c.lieu ?? (c.territoires[0] ? nomPays(c.territoires[0]) : ''))
  }

  /** Couleurs de la couverture : le type, sinon le premier type de sa famille. */
  const couleurs = (c: CarteLibrafrica): TypeLibrafrica | undefined => {
    const types = classement.value?.types ?? []
    return types.find(x => x.cle === c.type) ?? types.find(x => x.famille === c.famille) ?? types.find(x => x.cle === 'autre')
  }

  const lien = (c: CarteLibrafrica, vue?: 'feuille' | 'etiquette' | 'lire') => ({
    path: '/bibliotheque/numerique',
    query: { [c.cote ? 'cote' : 'titre']: c.ref, ...(vue ? { vue } : {}) },
  })
  const lienPays = (code: string) => ({ path: '/bibliotheque/numerique', query: { territoire: code.toLowerCase() } })
  const nomRegion = (r: string) => t(`librafrica.regions.${platLibrafrica(r).replace(/[^a-z]+/g, '_')}`)
  /** Adresse imprimée : elle ne doit jamais changer. */
  const adresse = (c: CarteLibrafrica) =>
    `${String(siteUrl).replace(/\/$/, '')}/bibliotheque/numerique?${c.cote ? 'cote' : 'titre'}=${encodeURIComponent(c.ref)}`

  return {
    classement, nommer, nomType, feminin, ce, nomDomaine, nomPays, nomLieu, lieuCourt, couleurs, lien, lienPays, nomRegion, adresse,
    fichier: (url: string) => (url.startsWith('/') ? `${apiBase}${url}` : url),
    chargerClassement: () => lire<ClassementLibrafrica>('/classement'),
    chargerTitres: (query: Record<string, unknown>) => lire<ResultatsLibrafrica>('/titres', query),
    chargerFiche: (r: string) => lire<FicheLibrafrica>(`/titres/${encodeURIComponent(r)}`),
  }
}
