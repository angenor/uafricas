// Données de la carte d'accueil d'AfroLang : les langues de l'inventaire, posées
// sur les contours des pays, avec leurs photos.
//
// Les contours (`@svg-maps/world`), les photos et leurs crédits sont dans
// `public/medias-afrolang/carte.json`. Les langues viennent de `app/afrolang/`
// (inventaire Glottolog de la maquette) : une nouvelle livraison de l'équipe
// design place donc ses langues toute seule.
import { LANGUES, voixDe } from '../../afrolang/commun.js'
import { PHRASES } from '../../afrolang/contenus.js'
import { simplifier } from '../../afrolang/etoffe.js'

export type Boite = [number, number, number, number]

export interface LangueCarte {
  code: string
  nom: string
  /** Noms, autres noms et code, sans accents : ce que la recherche lit. */
  cle: string
  nomCle: string
  famille: string
  pays: string[]
  /** Le pays à nommer quand il n'y a la place que pour un seul : celui où tombe son point. */
  principal: string
  x: number
  y: number
  /** Faux pour une langue sans coordonnées : elle vit dans la liste, pas sur la carte. */
  placee: boolean
  /** 0 éteinte à 4 transmise ; `null` si inconnue. */
  vie: number | null
  diaspora: boolean
  bonjour: string
  /** [fichier, auteur, licence] */
  voix: [string, string, string] | null
  salle: boolean
}

export interface PaysCarte {
  iso: string
  d: string
  b: Boite
  /** Le point le plus à l'intérieur du pays : son nom s'y pose. */
  x: number
  y: number
  aire: number
  langues: number
}

/** Une salle publique, telle que `/api/afrolang/espace` la sert : une par langue. */
export interface SalleCarte {
  id: string
  code: string
  /** Personnes présentes en ce moment. */
  pris: number
  dans: number
  publique: boolean
}

export interface PhotoCarte {
  fichier: string
  lieu: string
  iso: string
  auteur: string
  licence: string
  source: string
}

export interface Terre { iso: string, d: string, b: Boite, trace: Path2D }

export interface DonneesCarte {
  langues: LangueCarte[]
  parCode: Map<string, LangueCarte>
  pays: PaysCarte[]
  parIso: Map<string, PaysCarte>
  /** Contours d'Afrique puis des Amériques ; l'indice sert d'identifiant de forme. */
  terres: Terre[]
  photos: PhotoCarte[]
  photoDe: (code: string) => PhotoCarte | undefined
}

/** Régions des Amériques, par pays principal de la langue. */
export const REGIONS: [cle: string, pays: string[]][] = [
  ['nord', ['US', 'CA', 'MX']],
  ['caraibes', 'AG AI AW BB BL BQ BS CU CW DM DO GD GP HT JM KN LC MF MQ MS PR SX TC TT VC VG VI'.split(' ')],
  ['centre', ['BZ', 'CR', 'GT', 'HN', 'NI', 'PA']],
  ['sud', ['BR', 'CO', 'GF', 'GY', 'SR', 'VE']],
]

/** Régions d'Afrique, dans le découpage de Codimoi et de Librafrica. */
export const REGIONS_AFRIQUE: [cle: string, pays: string[]][] = [
  ['ouest', 'BF BJ CI CV GH GM GN GW LR ML MR NE NG SL SN TG'.split(' ')],
  ['est', 'BI DJ ER ET KE KM MG MU RE RW SC SO SS TZ UG YT'.split(' ')],
  ['centre', 'AO CD CF CG CM GA GQ ST TD'.split(' ')],
  ['australe', 'BW LS MW MZ NA SZ ZA ZM ZW'.split(' ')],
  ['nord', 'DZ EG EH LY MA SD TN'.split(' ')],
]

/**
 * Le point de Glottolog est le centre d'une aire : il tombe parfois juste de
 * l'autre côté d'une frontière. Pour ces langues, on dit nous-mêmes leur pays.
 */
const CHEZ: Record<string, string> = {
  aar: 'DJ', guw: 'BJ', kri: 'SL', loz: 'ZM', lun: 'ZM', mfv: 'GW', mhw: 'BW', nya: 'MW',
  nzi: 'GH', pov: 'GW', sbs: 'ZM', seh: 'MZ', srm: 'SR', tbz: 'TG', tuq: 'TD', yao: 'MW',
}

export const URL_PHOTOS = '/medias-afrolang/photos/'

/** Projection de Mercator, à l'échelle des contours de `@svg-maps/world`. */
const projeter = (lon: number, lat: number): [number, number] => [
  474.9 + 2.805 * lon,
  462.9 - 160.7 * Math.log(Math.tan(Math.PI / 4 + (lat * Math.PI) / 360)),
]

let toile: CanvasRenderingContext2D | null = null
const dansTrace = (t: Terre, x: number, y: number) => {
  toile ??= document.createElement('canvas').getContext('2d')!
  return toile.isPointInPath(t.trace, x, y)
}
const dansBoite = (b: Boite, x: number, y: number) => x >= b[0] && x <= b[2] && y >= b[1] && y <= b[3]

/** Terre ou mer : décide de la couleur d'un nom et du côté où il se pose. */
export const surTerre = (terres: Terre[], x: number, y: number) =>
  terres.some(t => dansBoite(t.b, x, y) && dansTrace(t, x, y))

function centrer(p: PaysCarte, t: Terre) {
  const N = 16
  const dx = (p.b[2] - p.b[0]) / N
  const dy = (p.b[3] - p.b[1]) / N
  const dedans: [number, number][] = []
  const dehors: [number, number][] = []
  for (let i = -1; i <= N; i++) {
    for (let j = -1; j <= N; j++) {
      const q: [number, number] = [p.b[0] + (i + 0.5) * dx, p.b[1] + (j + 0.5) * dy]
      ;(dansTrace(t, q[0], q[1]) ? dedans : dehors).push(q)
    }
  }
  let max = -1
  for (const a of dedans) {
    let m = Infinity
    // Un nom est large : on compte moins l'écart horizontal que l'écart vertical.
    for (const o of dehors) m = Math.min(m, (a[0] - o[0]) ** 2 * 0.45 + (a[1] - o[1]) ** 2)
    if (m > max) {
      max = m
      p.x = a[0]
      p.y = a[1]
    }
  }
}

interface FichierCarte {
  pays: [string, string, Boite][]
  ameriques: [string, string, Boite][]
  photos: PhotoCarte[]
  couvertures: Record<string, number>
}
interface LangueInventaire {
  code: string, nom: string, cle: string, famille: string, pays: string[]
  lon: number | null, lat: number | null, vie: number | null, diaspora: boolean
}

let enMemoire: Promise<DonneesCarte> | null = null

/** Chargées une fois par visite ; un échec se retente. */
export function chargerCarte(): Promise<DonneesCarte> {
  enMemoire ??= preparer().catch((e) => {
    enMemoire = null
    throw e
  })
  return enMemoire
}

async function preparer(): Promise<DonneesCarte> {
  const reponse = await fetch('/medias-afrolang/carte.json')
  if (!reponse.ok) throw new Error(`carte.json : ${reponse.status}`)
  const f = await reponse.json() as FichierCarte

  const terres: Terre[] = [...f.pays, ...f.ameriques].map(([iso, d, b]) => ({ iso, d, b, trace: new Path2D(d) }))
  const pays: PaysCarte[] = f.pays.map(([iso, d, b]) => ({
    iso, d, b, x: (b[0] + b[2]) / 2, y: (b[1] + b[3]) / 2, aire: (b[2] - b[0]) * (b[3] - b[1]), langues: 0,
  }))
  pays.forEach((p, k) => centrer(p, terres[k]!))
  const parIso = new Map(pays.map(p => [p.iso, p]))

  const terreDe = new Map(terres.map(t => [t.iso, t]))
  const estChez = (iso: string, x: number, y: number) => {
    const terre = terreDe.get(iso)
    return !!terre && dansBoite(terre.b, x, y) && dansTrace(terre, x, y)
  }
  /** Le pays sous le point ; pour une île ou une côte, on cherche un peu autour. */
  const paysDuPoint = (lesPays: string[], x: number, y: number) => {
    if (lesPays.length < 2) return lesPays[0]
    for (const r of [0, 1.5, 3]) {
      for (const [i, j] of [[r, 0], [-r, 0], [0, r], [0, -r]] as const) {
        const iso = lesPays.find(p => estChez(p, x + i, y + j))
        if (iso) return iso
      }
    }
  }

  const enFrancais = new Intl.DisplayNames(['fr'], { type: 'region' })
  const debutDuNom = (iso: string) => simplifier(enFrancais.of(iso) ?? iso).slice(0, 5)
  const phrases = PHRASES as Record<string, { bonjour: string }>
  const langues = (LANGUES as unknown as LangueInventaire[]).map((l): LangueCarte => {
    const placee = typeof l.lon === 'number' && typeof l.lat === 'number'
    const chez = parIso.get(l.pays[0] ?? '')
    const [x, y] = placee ? projeter(l.lon!, l.lat!) : chez ? [chez.x, chez.y] : [0, 0]
    const bonjour = phrases[l.code]?.bonjour ?? ''
    const nomCle = simplifier(l.nom)
    // Le créole haïtien se parle dans plusieurs pays : on nomme Haïti, pas le premier de la liste.
    const principal = CHEZ[l.code]
      ?? (l.diaspora ? l.pays.find(iso => nomCle.includes(debutDuNom(iso))) : placee ? paysDuPoint(l.pays, x, y) : undefined)
      ?? l.pays[0] ?? ''
    return {
      code: l.code, nom: l.nom, cle: l.cle, nomCle, famille: l.famille, pays: l.pays, principal,
      x, y, placee, vie: l.vie, diaspora: l.diaspora, bonjour,
      voix: bonjour ? voixDe(l.code, bonjour) as LangueCarte['voix'] : null, salle: false,
    }
  })
  for (const l of langues) if (!l.diaspora) for (const iso of l.pays) { const p = parIso.get(iso); if (p) p.langues++ }

  const parCode = new Map(langues.map(l => [l.code, l]))
  return {
    langues, parCode, pays, parIso, terres, photos: f.photos,
    // Jamais la photo d'un autre pays que celui que l'on écrit dessous.
    photoDe: (code) => {
      const p = f.photos[f.couvertures[code] ?? -1]
      return p && (!p.iso || p.iso === parCode.get(code)?.principal) ? p : undefined
    },
  }
}

/** Une petite carte à la place d'une photo : le pays de la langue, son point et, en grand, les pays voisins. */
export function cadrerVignette(d: DonneesCarte, l: LangueCarte, voisins = l.diaspora) {
  let k = l.diaspora ? d.terres.findIndex(t => dansBoite(t.b, l.x, l.y) && dansTrace(t, l.x, l.y)) : -1
  if (k < 0) k = d.terres.findIndex(t => t.iso === l.principal)
  let b: Boite = k < 0 ? [l.x, l.y, l.x, l.y] : d.terres[k]!.b
  b = [Math.min(b[0], l.x), Math.min(b[1], l.y), Math.max(b[2], l.x), Math.max(b[3], l.y)]
  let cote = Math.max(b[2] - b[0], b[3] - b[1], l.diaspora ? 14 : 5) * 1.24
  let x = (b[0] + b[2]) / 2
  let y = (b[1] + b[3]) / 2
  // Une langue du sud des États-Unis ou du Brésil : on se rapproche d'elle.
  if (l.diaspora && cote > 34) {
    cote = 34
    x = l.x
    y = l.y
  }
  const autour = voisins
    ? d.terres.flatMap((t, n) => (n !== k && t.b[0] < x + cote && t.b[2] > x - cote && t.b[1] < y + cote && t.b[3] > y - cote ? [n] : []))
    : []
  const n = (v: number) => +v.toFixed(3)
  return {
    vue: `${n(x - cote / 2)} ${n(y - cote / 2)} ${n(cote)} ${n(cote)}`,
    terre: k, autour, rayon: n(cote * (l.diaspora ? 0.035 : 0.06)), trait: n(cote * 0.012),
  }
}

/** Une lettre ourlée ou guèze demande une police qui la dessine. */
export const lettresRares = (t: string) => /[ẸẹỌọỤụሀ-፿]/.test(t)
