/**
 * AfroZmarket : calculs sur les achats réels entre pays d'Afrique (base BACI du
 * CEPII via l'OEC, moyenne 2022-2024). Fonctions pures, sans état ni texte :
 * le serveur sert l'atlas, la page calcule. « Rien de relevé » se rend `undefined`
 * ou liste vide, jamais zéro.
 */
import FICHES from '~/marche/donnees/pays.json'

export type Iso = string
export type Bi = [string, string]
export interface FichePays {
  g: 'm' | 'f' | 'v' | 'p' | 'n'
  l: string
  u: string[]
  e?: number
  xy: [number, number]
  cap: Bi
  ind: string
  dev: Array<[string, string, string]>
  dnote?: Bi
  sig?: string
  dep?: string
  str?: 'v' | 'r' | 'd'
  ouv: number
  papss?: 'v' | 'c'
  libre?: number
  sansv?: number
  foc?: string
  port?: Bi
  voisin?: Bi
  struct?: Array<[Bi, Bi, string]>
  lois?: Array<[Bi, Bi, string]>
  doc?: Array<[Bi, string]>
  trx?: [Bi, Bi, string]
  prot?: Record<string, ['g' | 'o' | 'n', Bi, string]>
  cni?: 'd' | 's' | 'c'
}
export const FICHE = FICHES as unknown as Record<Iso, FichePays>
export const CODES: Iso[] = Object.keys(FICHE)
export const estPays = (c: unknown): c is Iso => typeof c === 'string' && Object.hasOwn(FICHE, c)

export type Fournisseur = [Iso, number]
export type Achat = [filiere: string, valeur: number, fournisseurs: Fournisseur[]]
export interface Filiere { id: string, slug: string, nom: string, famille: string }
export interface PaysAtlas { id: string, iso: Iso, nom: string, acteurs: number, annonces: number }
export interface AtlasBrut {
  filieres: Filiere[]
  pays: PaysAtlas[]
  ventes: Array<[Iso, string, number]>
  achats: Array<[Iso, string, number, Fournisseur[]]>
  monde: Array<[Iso, string, number, number | null, Array<[string, number]>]>
  periode: string
}
export interface Place { a: Iso, b: Iso, f: string, v: number, s: Fournisseur, p: number, n: number }

/** Relations rompues ou frontière fermée : jamais mises en avant, toujours consultables. */
const SENSIBLES = new Set(['dz-ma', 'bi-rw', 'cd-rw', 'bj-ne', 'er-et'])
export const cleRoute = (a: Iso, b: Iso) => [a, b].sort().join('-')
export const sensible = (a: Iso, b: Iso) => SENSIBLES.has(cleRoute(a, b))

/** Kilomètres à vol d'oiseau entre capitales, arrondis à 50. */
export const km = (a: Iso, b: Iso) => {
  const r = Math.PI / 180
  const [la, lo] = FICHE[a]!.xy
  const [lb, lp] = FICHE[b]!.xy
  const h = Math.sin((lb - la) * r / 2) ** 2 + Math.cos(la * r) * Math.cos(lb * r) * Math.sin((lp - lo) * r / 2) ** 2
  return Math.round(12742 * Math.asin(Math.sqrt(h)) / 50) * 50
}

/** L'union la plus étroite partagée par deux pays. */
const ORDRE_UNIONS = 'UEMOA CEMAC SACU EAC CEDEAO SADC COMESA'.split(' ')
export const UNIONS = ORDRE_UNIONS
export const unionCommune = (a: Iso, b: Iso) => ORDRE_UNIONS.find(u => FICHE[a]!.u.includes(u) && FICHE[b]!.u.includes(u))
export const paysDeUnion = (u: string) => CODES.filter(c => FICHE[c]!.u.includes(u))

/** Entrer dans `b` avec un passeport de `a` : couleur et raison. */
export const entrer = (a: Iso, b: Iso): { feu: 'g' | 'o' | 'n', cas: 'sans' | 'cedeao' | 'ouvert' | 'preparer' | 'visa', note: number } => {
  const note = FICHE[b]!.ouv
  if (FICHE[b]!.sansv) return { feu: 'g', cas: 'sans', note }
  if (FICHE[a]!.u.includes('CEDEAO') && FICHE[b]!.u.includes('CEDEAO')) return { feu: 'g', cas: 'cedeao', note }
  return note >= 70 ? { feu: 'g', cas: 'ouvert', note } : note >= 35 ? { feu: 'o', cas: 'preparer', note } : { feu: 'n', cas: 'visa', note }
}

/** 2 : même monnaie nationale ; 1 : une monnaie acceptée des deux côtés ; 0 : aucune. */
export const memeMonnaie = (a: Iso, b: Iso): 0 | 1 | 2 => {
  const [x, y] = [FICHE[a]!.dev, FICHE[b]!.dev]
  if (x[0]![2] === y[0]![2]) return 2
  return x.some(d => d[2] !== 'USD' && y.some(e => e[2] === d[2])) ? 1 : 0
}

/* ---- transporter ---- */
const FROID = new Set(['banane', 'ananas', 'fruits-legumes', 'agrumes', 'fleurs-coupees', 'peche', 'betail'])
const LIQUIDE = new Set('petrole gaz-naturel huile-de-palme huile-d-olive chimie'.split(' '))
const VRAC = new Set('ciment fer bauxite manganese phosphate charbon engrais sel titane fer-acier bois cereales'.split(' '))
const CHER = new Set(['or', 'diamant', 'pierres-precieuses', 'medicaments'])
export const estFragile = (f: string) => FROID.has(f)
/** [icône, clé de texte] du soin à prendre d'un produit. */
export const soin = (f: string): [string, string] => FROID.has(f) ? ['snowflake', f.replace(/-/g, '_')] : LIQUIDE.has(f) ? ['droplet', 'liquide'] : VRAC.has(f) ? ['box', 'vrac'] : ['sun', 'sec']
export const ILES = new Set('cv st mg mu sc km'.split(' '))
export interface Mode { mode: 'mer' | 'route' | 'air', etat: 'su' | 'po' | 'no' | 'lo', cas: string, source?: string }
const EOLIS = 'https://www.eolislogistique.com/nosmetiers.php'
const PRAIA = 'https://logistafrica.com/a-la-une/la-liaison-maritime-praia-dakar-devrait-etre-operationnelle-dici-fin-2026/'
export const modes = (a: Iso, b: Iso, f = ''): Mode[] => {
  const connue = cleRoute(a, b) === 'ci-sn'
  const ports = FICHE[a]!.port && FICHE[b]!.port
  const vite = FROID.has(f) || CHER.has(f)
  const ile = ILES.has(a) || ILES.has(b)
  return [
    { mode: 'mer', etat: connue ? 'su' : 'po', cas: connue ? (a === 'ci' ? 'ci_sn' : 'sn_ci') : ports ? 'ports' : 'voisin', source: connue ? EOLIS : undefined },
    ile ? { mode: 'route', etat: 'no', cas: 'ile' } : connue ? { mode: 'route', etat: 'su', cas: 'ci_sn', source: PRAIA } : km(a, b) < 2600 ? { mode: 'route', etat: 'po', cas: 'possible' } : { mode: 'route', etat: 'lo', cas: 'long' },
    { mode: 'air', etat: vite ? 'po' : 'lo', cas: f === 'banane' ? 'banane' : vite ? 'urgent' : 'rare' },
  ]
}
/** Compagnies relevées sur la route Abidjan-Dakar, avec leur source. */
export const COMPAGNIES: Record<string, Array<{ nom: string, cle: string, source: string }>> = {
  'ci-sn': [
    { nom: 'Eolis, Africa Express Line', cle: 'eolis', source: EOLIS },
    { nom: 'Eazy Chain', cle: 'eazy', source: 'https://africaharbors.com/reinventer-le-cabotage-ouest-africain-par-la-donnee-et-lactif/' },
  ],
}

/** Filières du quotidien : ni mines, ni énergie, ni automobile. */
export const estCourante = (fil: Filiere | undefined) => !!fil && ['agriculture', 'peche_elevage', 'industrie'].includes(fil.famille) && fil.slug !== 'automobile'

/** Un entier par jour UTC : le même pays pour tous, toute la journée. */
export const jourUtc = () => Math.floor(Date.now() / 864e5)

export const creerAtlas = (brut: AtlasBrut) => {
  const filiere: Record<string, Filiere> = Object.fromEntries(brut.filieres.map(f => [f.slug, f]))
  const pays: Record<Iso, PaysAtlas> = Object.fromEntries(brut.pays.map(p => [p.iso, p]))
  const ventes: Record<Iso, string[]> = {}
  for (const [c, f] of brut.ventes) if (estPays(c)) (ventes[c] ??= []).push(f)
  const achats: Record<Iso, Achat[]> = {}
  for (const [c, f, v, s] of brut.achats) if (estPays(c) && filiere[f]) (achats[c] ??= []).push([f, Number(v), s.filter(x => estPays(x[0]))])
  for (const c in achats) achats[c]!.sort((p, q) => q[1] - p[1])
  const monde: Record<Iso, AtlasBrut['monde']> = {}
  for (const l of brut.monde) if (estPays(l[0])) (monde[l[0]] ??= []).push([l[0], l[1], Number(l[2]), l[3] === null ? null : Number(l[3]), l[4]])

  const achat = (b: Iso, f: string) => (achats[b] ?? []).find(x => x[0] === f)
  const part = (x: Achat | undefined, a: Iso) => x?.[2].find(s => s[0] === a)?.[1] ?? 0
  const vend = (a: Iso, f: string) => (ventes[a] ?? []).includes(f)
  /** Ce que `b` achète déjà à `a`. */
  const dejaVendu = (a: Iso, b: Iso) => (achats[b] ?? [])
    .map(x => ({ f: x[0], v: x[1] * part(x, a) / 100, p: part(x, a) })).filter(x => x.v >= 0.05).sort((p, q) => q.v - p.v)
  /** Ce que `a` exporte, et que `b` achète surtout ailleurs. */
  const places = (a: Iso, b: Iso): Place[] => (achats[b] ?? [])
    .filter(x => vend(a, x[0]) && x[2][0] && x[2][0][0] !== a && x[1] >= 0.3)
    .map(x => ({ a, b, f: x[0], v: x[1], s: x[2][0]!, p: part(x, a), n: x[1] * (1 - part(x, a) / 100) / (1 + km(a, b) / 3000) }))
    .sort((p, q) => q.v - p.v)
  const acheteurs = (f: string) => Object.keys(achats).map(b => ({ c: b, x: achat(b, f)! })).filter(r => r.x && r.x[1] >= 0.3).sort((p, q) => q.x[1] - p.x[1])
  const vendeurs = (f: string) => Object.keys(ventes).filter(a => vend(a, f)).sort((p, q) => ventes[p]!.indexOf(f) - ventes[q]!.indexOf(f))
  const routes = (a: Iso, ok: (f: string) => boolean = () => true) => Object.keys(achats)
    .filter(b => b !== a && !sensible(a, b)).flatMap(b => places(a, b).filter(x => ok(x.f))).sort((p, q) => q.n - p.n)
  const courante = (f: string) => estCourante(filiere[f])
  /** Six places variées pour l'accueil : un pays ou un produit n'y paraît qu'une fois. */
  const placesAccueil = () => {
    const vus = new Set<string>()
    const l: Place[] = []
    const toutes = Object.keys(ventes).flatMap(a => routes(a, courante).filter(r => r.v >= 8 && r.v <= 400 && r.p <= 35).slice(0, 3)).sort((p, q) => q.n - p.n)
    for (const r of toutes) {
      if (vus.has(r.a) || vus.has(r.f) || vus.has(`>${r.b}`)) continue
      vus.add(r.a).add(r.f).add(`>${r.b}`)
      l.push(r)
      if (l.length === 6) break
    }
    return l
  }
  /** Six pays où vendre (ou acheter) un produit depuis `c`. */
  const conseil = (sens: 'vendre' | 'acheter', f: string, c: Iso) => {
    const vd = sens === 'vendre'
    const x = achat(c, f)
    return (vd ? acheteurs(f).map(r => ({ o: r.c, v: r.x[1], p: 0 })) : vendeurs(f).map(a => ({ o: a, v: x?.[1] ?? 0, p: part(x, a) })))
      .filter(r => r.o !== c && !sensible(r.o, c))
      .map((r) => {
        const k = km(c, r.o)
        const u = unionCommune(c, r.o)
        const rang = (ventes[r.o] ?? []).indexOf(f)
        return { ...r, k, u, rang: rang + 1, n: (vd ? r.v : 10 - Math.min(9, rang) + r.p / 8) / (1 + k / 3000) * (u ? 1.25 : 1) }
      }).sort((p, q) => q.n - p.n).slice(0, 6)
  }
  /** Ce qu'un pays vend au reste du continent, d'après ses acheteurs. */
  const venteAfrique = (c: Iso, ok: (f: string) => boolean = () => true) =>
    Object.entries(achats).reduce((s, [b, l]) => b === c ? s : s + l.reduce((t, x) => ok(x[0]) ? t + x[1] * part(x, c) / 100 : t, 0), 0)
  const achatAfrique = (c: Iso, ok: (f: string) => boolean = () => true) => (achats[c] ?? []).reduce((t, x) => ok(x[0]) ? t + x[1] : t, 0)
  /** Pays à qui demander, pour la page « Je vends / J'achète » : les plus proches d'abord. */
  const candidats = (sens: 'vendre' | 'acheter', f: string, m: Iso) => (sens === 'vendre'
    ? acheteurs(f).map(r => ({ c: r.c, v: r.x[1], p: part(r.x, m) }))
    : vendeurs(f).map(a => ({ c: a, v: venteAfrique(a, g => g === f), p: part(achat(m, f), a) })))
    .filter(r => r.c !== m && !sensible(r.c, m)).map(r => ({ ...r, k: km(m, r.c) }))
    .sort((p, q) => (q.v + 0.5) / (1 + q.k / 3000) - (p.v + 0.5) / (1 + p.k / 3000))
  /** La meilleure chance entre chez soi et un pays : lui vendre, lui acheter. */
  const chance = (m: Iso, c: Iso) => {
    const v = [...places(m, c).map(x => ({ f: x.f, v: x.v * (1 - x.p / 100) })), ...dejaVendu(m, c)].filter(x => courante(x.f)).sort((p, q) => q.v - p.v)[0]
    const w = [...dejaVendu(c, m), ...places(c, m)].filter(x => courante(x.f)).sort((p, q) => q.v - p.v)[0]
    return { vendre: v?.f, acheter: w?.f ?? (ventes[c] ?? []).find(courante), entree: entrer(m, c) }
  }
  /** Le pays du jour vu de `m` : seulement ceux où les deux chances existent. */
  const paysDuJour = (m: Iso, decalage = 0) => {
    const l = CODES.filter(c => c !== m && !sensible(m, c)).filter((c) => { const h = chance(m, c); return h.vendre && h.acheter })
    return l.length ? l[(jourUtc() + decalage) % l.length] : undefined
  }
  /** Trois premiers partenaires, en part de tous les échanges relevés du pays. */
  const partenaires = (c: Iso) => {
    const f: Record<Iso, number> = {}
    const v: Record<Iso, number> = {}
    for (const x of achats[c] ?? []) for (const [p, q] of x[2]) f[p] = (f[p] ?? 0) + x[1] * q / 100
    for (const b in achats) if (b !== c) for (const x of achats[b]!) { const q = part(x, c); if (q) v[b] = (v[b] ?? 0) + x[1] * q / 100 }
    const tri = (o: Record<Iso, number>) => Object.entries(o).sort((p, q) => q[1] - p[1]).slice(0, 3)
    const total = achatAfrique(c) + venteAfrique(c)
    const poids = [...new Set([...Object.keys(f), ...Object.keys(v)])].map(p => ({ c: p, pct: total ? ((f[p] ?? 0) + (v[p] ?? 0)) / total * 100 : 0, client: (v[p] ?? 0) > (f[p] ?? 0) }))
      .sort((p, q) => q.pct - p.pct).slice(0, 3)
    return { fournisseurs: tri(f), clients: tri(v), premiers: poids }
  }
  /** Produits dont un seul pays fournit au moins 80 %. */
  const dependances = (c: Iso) => (achats[c] ?? []).filter(x => (x[2][0]?.[1] ?? 0) >= 80 && x[1] >= 3 && x[0] !== 'petrole').slice(0, 4)
  return { filieres: brut.filieres, filiere, pays, ventes, achats, monde, periode: brut.periode, achat, part, vend, dejaVendu, places, acheteurs, vendeurs, routes, courante, placesAccueil, conseil, venteAfrique, achatAfrique, candidats, chance, paysDuJour, partenaires, dependances }
}
export type Atlas = ReturnType<typeof creerAtlas>

/** Ce que l'on peut dire d'un produit entre deux pays. */
export const verdict = (at: Atlas, a: Iso, b: Iso, f: string) => {
  const m = at.achat(b, f)
  const p = at.part(m, a)
  const cas = !m ? 'ouvrir' : p >= 50 ? 'existe' : p > 0 ? 'ouverte' : at.vend(a, f) ? 'place' : 'marche'
  return { cas, feu: p > 0 ? 'g' : cas === 'place' ? 'o' : 'n', achat: m, part: p, deja: m ? m[1] * p / 100 : 0 } as const
}
