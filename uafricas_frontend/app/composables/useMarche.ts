/**
 * AfroZmarket v2 (`Bouillons/afrozmarket-v2`, migration 120) : l'atlas des
 * échanges, les ratifications, le compte du marché et toutes les routes
 * `/api/zlecaf` ajoutées avec elle. Les calculs vivent dans `~/marche/calculs`,
 * sans état ; ici, le chargement, les noms et les phrases.
 */
import { creerAtlas, estPays, FICHE, verdict, type Atlas, type AtlasBrut, type Bi, type Iso } from '~/marche/calculs'
import type { Ratifications } from '~/marche/ratifications'
import { FILIERES_EN, type Sens } from '~/marche/comprendre'

export type NiveauCompte = 0 | 1 | 2
export type TypeCompte = 'part' | 'com' | 'adm' | 'ass'
export interface MembreMarche { id: string, nom: string, niveau: NiveauCompte, type: TypeCompte | null, photo: string | null, depuis?: string }
export interface CompteMarche extends MembreMarche {
  type_compte: TypeCompte
  nom_affiche: string | null
  courriel: string
  courriel_confirme: boolean
  telephone: string | null
  telephone_confirme: boolean
  sms: boolean
  son: boolean
  etat: 'actif' | 'suspendu' | 'exclu'
  suspendu_le: string | null
  reponse: string | null
  pays: Iso | null
  bonnes_reponses: number
  verificateur: boolean
  desk: boolean
  dossier: null | { id: string, numero: string, etat: string, type: TypeCompte, nom: string, pays: Iso, organisme: string, genre: string, motif: string | null, valide_jusque: string | null, signe_le: string | null }
}
export interface AnnonceMarche {
  id: string
  titre: string
  genre: Sens
  filiere: string | null
  filiere_nom: string | null
  produit: string | null
  texte: string | null
  de: Iso | null
  vers: Iso | null
  ville: string | null
  pays: Iso[]
  quantite: string | null
  prix: string | null
  photo: string | null
  date: string
  etat: string
  auteur: MembreMarche
  mienne?: boolean
  photos?: string[]
  favori?: boolean
  echange?: string | null
  signalee?: boolean
}
export type EtapeEchange = 1 | 2 | 3 | 4 | 5
export interface EchangeSuivi {
  id: string
  annonce: string | null
  produit: string
  filiere: string | null
  de: Iso
  vers: Iso
  etape: number
  accord: string | null
  cree_le: string
  termine_le: string | null
  je_vends: boolean
  autre: MembreMarche
  mes_accords: number[]
  ses_accords: number[]
  dates: Record<string, string>
}

/** Le pays d'où l'on regarde le marché : choisi, sinon celui du compte. Gardé un an sur l'appareil. */
export const useMonPays = () => {
  const cookie = useCookie<string | null>('azm_pays', { maxAge: 31_536_000, sameSite: 'lax', default: () => null })
  return computed<Iso | ''>({
    get: () => (estPays(cookie.value) ? cookie.value : ''),
    set: (v) => { cookie.value = estPays(v) ? v : null },
  })
}

let chargement: Promise<void> | null = null

export const useMarche = () => {
  const apiBase = useRuntimeConfig().public.apiBaseUrl as string
  const userStore = useUserStore()
  const { refreshAccessToken } = useAuth()
  const { t, locale } = useI18n({ useScope: 'global' })
  const { formaterNombre, formaterDateCourte } = useFormatLocale()
  const nomTerritoire = useNomTerritoire()
  /** Une phrase du module, avec son nombre : `x('compte.titre')`. */
  const x = (cle: string, p: Record<string, unknown> = {}, n = 1) => t(`afrozmarket.${cle}`, p, n)

  /* ---- le message court en bas de l'écran ---- */
  const mot = useState<{ texte: string, erreur: boolean } | null>('azm_mot', () => null)
  const dire = (texte: string, erreur = false) => {
    const m = { texte, erreur }
    mot.value = m
    setTimeout(() => { if (mot.value?.texte === texte) mot.value = null }, 3600)
  }

  const appel = async <T>(methode: 'GET' | 'POST' | 'PUT' | 'DELETE', chemin: string, corps?: object): Promise<T> => {
    const lancer = () => $fetch<{ data: T }>(`${apiBase}/api/zlecaf${chemin}`, {
      method: methode,
      headers: userStore.accessToken ? { Authorization: `Bearer ${userStore.accessToken}` } : {},
      // Nginx de production refuse un envoi sans corps : toujours un objet.
      body: methode === 'GET' ? undefined : (corps ?? {}),
    })
    try { return (await lancer()).data }
    catch (e) {
      const s = (e as { status?: number })?.status ?? (e as { statusCode?: number })?.statusCode
      if (s === 401 && await refreshAccessToken()) return (await lancer()).data
      throw e
    }
  }
  /** Le motif donné par le serveur, sans son préfixe technique. */
  const messageErreur = (e: unknown) => {
    const m = (e as { data?: { error?: string } })?.data?.error
    return m ? m.replace(/^[^:]{3,40} : (?=[A-ZÀ-Ý])/, '') : t('afrozmarket.commun.erreur')
  }

  /* ---- l'atlas et les ratifications : lus une fois, gardés pour toutes les pages ---- */
  const atlas = useState<Atlas | null>('azm_atlas', () => null)
  const rat = useState<Ratifications | null>('azm_rat', () => null)
  const panne = useState('azm_panne', () => false)
  const charger = async () => {
    if (import.meta.server || (atlas.value && rat.value)) return
    chargement ??= Promise.all([appel<AtlasBrut>('GET', '/atlas'), appel<Ratifications>('GET', '/ratifications')])
      .then(([a, r]) => { atlas.value = markRaw(creerAtlas(a)); rat.value = r; panne.value = false })
      .catch(() => { panne.value = true })
      .finally(() => { chargement = null })
    await chargement
  }

  /* ---- mon compte du marché ---- */
  const compte = useState<CompteMarche | null>('azm_compte', () => null)
  const chargerCompte = async (force = false) => {
    if (!userStore.isAuthenticated) { compte.value = null; return null }
    if (force || !compte.value) compte.value = await appel<CompteMarche>('GET', '/compte').catch(() => null)
    return compte.value
  }

  /* ---- les noms, et les articles du français ---- */
  const fr = computed(() => locale.value !== 'en')
  const bi = (x: Bi | undefined) => (x ? x[fr.value ? 0 : 1] : '')
  const nom = (c: Iso | null | undefined) => (c ? nomTerritoire(c) : '')
  const article = (c: Iso, m: string, f: string, v: string, p: string, n: string) =>
    (fr.value ? { m, f, v, p, n }[FICHE[c]?.g ?? 'n'] : '') + nom(c)
  /** « le Sénégal », « l'Algérie » ; hors du français, le nom seul. */
  const le = (c: Iso) => article(c, 'le ', 'la ', 'l’', 'les ', '')
  const Le = (c: Iso) => { const x = le(c); return x.charAt(0).toUpperCase() + x.slice(1) }
  const au = (c: Iso) => article(c, 'au ', 'en ', 'en ', 'aux ', 'à ')
  const du = (c: Iso) => article(c, 'du ', 'de la ', 'de l’', 'des ', 'de ')
  /** 2 pour un pays au pluriel (les Comores achètent), 1 sinon : choisit la forme du verbe. */
  const nb = (c: Iso) => (FICHE[c]?.g === 'p' ? 2 : 1)
  const nomFiliere = (f: string | null | undefined, produit?: string | null) => {
    if (!f) return produit || t('afrozmarket.commun.autre_produit')
    const en = FILIERES_EN[f]
    if (!fr.value && en) return en.charAt(0).toUpperCase() + en.slice(1)
    return (atlas.value?.filiere[f]?.nom ?? f).replace(/ \(.*/, '')
  }
  /** Le sigle d'une union dans la langue lue : CEDEAO devient ECOWAS en anglais. */
  const sigle = (u: string) => (fr.value ? u : { UEMOA: 'WAEMU', CEDEAO: 'ECOWAS' }[u] ?? u)
  /** « l’UEMOA », « la CEDEAO », « le COMESA » ; avec `de` : « de l’UEMOA », « du COMESA ». */
  const uneUnion = (u: string, de = false) => {
    if (!fr.value) return `the ${sigle(u)}`
    if (/^[AEIOU]/.test(u)) return `${de ? 'de ' : ''}l’${u}`
    return u === 'COMESA' ? `${de ? 'du' : 'le'} ${u}` : `${de ? 'de ' : ''}la ${u}`
  }
  const nomFamille = (k: string) => t(`afrozmarket.familles.${k}`)
  const monnaies = (c: Iso) => (FICHE[c]?.dev ?? []).map(d => `${d[fr.value ? 0 : 1]} (${d[2]})`).join(` ${t('afrozmarket.commun.et')} `)

  /** « 172 M$ », « 1,2 Md$ » : millions de dollars par an, jamais zéro. */
  const montant = (v: number | undefined | null) => {
    if (v === undefined || v === null) return t('afrozmarket.commun.pas_releve')
    if (v >= 1000) return t('afrozmarket.commun.milliards', { n: formaterNombre(v / 1000, { maximumFractionDigits: 1 }) })
    if (v < 1) return t('afrozmarket.commun.moins_un_million')
    return t('afrozmarket.commun.millions', { n: formaterNombre(v, { maximumFractionDigits: v >= 10 ? 0 : 1 }) })
  }
  const kilometres = (v: number) => `${formaterNombre(v)} km`

  /** La réponse en deux lignes sur un produit entre deux pays. */
  const reponse = (a: Iso, b: Iso, f: string) => {
    const at = atlas.value
    if (!at) return null
    const r = verdict(at, a, b, f)
    const s = r.achat?.[2][0]
    return {
      ...r,
      titre: t(`afrozmarket.reponse.${r.cas}_titre`),
      texte: t(`afrozmarket.reponse.${r.cas}`, {
        LeB: Le(b), LeA: Le(a), auA: au(a), nomA: nom(a), duA: du(a), nomS: s ? nom(s[0]) : '', duB: du(b), auB: au(b), total: montant(r.achat?.[1]), part: r.part, auS: s ? au(s[0]) : '', partS: s?.[1] ?? '',
      }, nb(b)),
    }
  }

  return {
    x, mot, dire, rater: (e: unknown) => dire(messageErreur(e), true),
    appel, messageErreur, atlas, rat, panne, charger, compte, chargerCompte,
    fr, bi, nom, le, Le, au, du, nb, nomFiliere, nomFamille, sigle, uneUnion, monnaies, montant, kilometres, reponse,
    formaterNombre, formaterDateCourte,
    media: (u: string | null | undefined) => (u?.startsWith('/uploads/') ? `${apiBase}${u}` : u ?? ''),
  }
}
