/**
 * Comprendre un besoin écrit en français : « Je vends 20 tonnes de cajou, de
 * Korhogo au Maroc ». Règles simples, sur l'appareil ; rien n'est envoyé.
 */
import VOC from '~/marche/donnees/vocabulaire.json'
import { CODES, type Filiere, type Iso } from '~/marche/calculs'
import { NOMS_PAYS_FR } from '~/utils/carteAfrique'

export type Sens = 'vend' | 'cherche' | 'investit' | 'troc' | 'don'
export interface Besoin { sens: Sens | '', f: string, a: Iso | '', b: Iso | '', quantite: string, ville: string, autre: string }

const SYNONYMES = VOC.synonymes as Record<string, string>
const VILLES = VOC.villes as Record<string, Iso>
const ALIAS = VOC.alias as Record<string, Iso>
export const FILIERES_EN = VOC.filieres_en as Record<string, string>

export const plat = (t: string) => t.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase().trim()
const mots = (t: string) => ` ${plat(t).replace(/[^a-z0-9.,]+/g, ' ').replace(/(^|\D)[.,]|[.,](?!\d)/g, '$1 ').replace(/ +/g, ' ').trim()} `
const ACCENTS: Record<string, string> = { Thies: 'Thiès', Lome: 'Lomé', Yaounde: 'Yaoundé', Bouake: 'Bouaké', Ndjamena: 'N’Djamena' }
const UNITES: Record<string, string> = { t: 'tonnes', piece: 'pièce', pieces: 'pièces', tete: 'tête', tetes: 'têtes' }

export const comprendre = (texte: string, filieres: Filiere[]): Besoin => {
  const t = mots(texte)
  const r: Besoin = { sens: '', f: '', a: '', b: '', quantite: '', ville: '', autre: '' }
  if (!t.trim()) return r
  r.sens = / (cherche|recherche|achete|acheter|besoin|commande|trouver|buy|need) /.test(t) ? 'cherche'
    : / (vends|vend|vendre|vendons|propose|exporte|exporter|offre|offrons|sell|selling) /.test(t) ? 'vend'
      : / (investis|investir|cofinancer|invest) /.test(t) ? 'investit'
        : / (echange|troc|contre|swap) /.test(t) ? 'troc' : / (donne|don|offert|give) /.test(t) ? 'don' : ''
  const q = t.match(/ (\d+(?:[.,]\d+)?) ?(tonnes?|t|kg|kilos?|sacs?|conteneurs?|pieces?|litres?|caisses?|cartons?|tetes?) /)
  if (q) r.quantite = `${q[1]!.replace('.', ',')} ${UNITES[q[2]!] ?? q[2]}`

  interface Lieu { i: number, c: Iso, n: string, ville: boolean, k?: 'a' | 'b' }
  const lieux: Lieu[] = []
  const voir = (n: string, c: Iso, ville = false) => {
    const i = t.indexOf(` ${n} `)
    if (n && i >= 0 && !lieux.some(l => i >= l.i && i < l.i + l.n.length)) lieux.push({ i, c, n, ville })
  }
  for (const [n, c] of Object.entries(ALIAS)) voir(n, c)
  for (const c of [...CODES].sort((x, y) => (NOMS_PAYS_FR[y] ?? '').length - (NOMS_PAYS_FR[x] ?? '').length)) voir(mots(NOMS_PAYS_FR[c] ?? '').trim(), c)
  for (const [n, c] of Object.entries(VILLES)) voir(n, c, true)
  lieux.sort((x, y) => x.i - y.i)
  const role = (l: Lieu) => {
    const avant = t.slice(0, l.i + 1)
    return / (vers|jusqu a|jusqu au|pour|destination|to) (le |la |l |les )?$/.test(avant) ? 'b' : / (de|du|d|des|depuis|from) (le |la |l |les )?$/.test(avant) ? 'a' : ''
  }
  const libres: Lieu[] = []
  for (const l of lieux) {
    const k = role(l)
    if (k && !r[k]) { r[k] = l.c; l.k = k }
    else libres.push(l)
  }
  const achete = r.sens === 'cherche'
  for (const l of libres) {
    const k = achete ? (r.b ? 'a' : 'b') : (r.a ? 'b' : 'a')
    if (!r[k] && r.a !== l.c && r.b !== l.c) { r[k] = l.c; l.k = k }
  }
  if (r.a === r.b) r.b = ''
  const chezMoi = lieux.find(l => l.ville && l.k === (achete ? 'b' : 'a'))
  if (chezMoi) {
    const n = chezMoi.n.split(' ').map((x, i) => i && ['es', 'le'].includes(x) ? x : x[0]!.toUpperCase() + x.slice(1)).join(' ')
    r.ville = ACCENTS[n] ?? n
  }

  let reste = t
  for (const l of lieux) reste = reste.replace(` ${l.n} `, ' | ')
  const noms = filieres.map(f => [f.slug, mots(f.nom).trim(), mots(FILIERES_EN[f.slug] ?? '').trim()] as const).sort((x, y) => y[1].length - x[1].length)
  const seul = (w: string) => {
    if (Object.hasOwn(SYNONYMES, w)) return SYNONYMES[w]
    const s = w.replace(/s$/, '')
    return noms.find(([, n]) => w.length > 3 && (n === w || n === s || (n.split(' ')[0] === s && !['produits', 'materiel', 'produit'].includes(s))))?.[0]
  }
  r.f = noms.find(([, n, e]) => reste.includes(` ${n} `) || (e && reste.includes(` ${e} `)))?.[0]
    ?? reste.trim().split(' ').map(seul).find(Boolean) ?? ''
  // « or » est aussi une conjonction : il faut qu'il soit bien l'objet de la phrase.
  if (r.f === 'or' && !/ (l |d |de l |en |kg |grammes? |mon |notre |vends |vendre |achete |acheter |cherche )or /.test(t)) r.f = ''
  if (!r.f && r.sens && r.sens !== 'investit') {
    const m = texte.match(/(?:vends?|vendre|vendons|cherche|achète|acheter|propose|donne|échange)\s+(?:\d+[\d,.]*\s*\S+\s+(?:de |d['’])?|des |du |de la |de l['’]|mes |mon |ma |un |une )([\p{L}-]{4,}(?:\s(?!(?:de|du|des|vers|pour|depuis|dans|chez|avec|jusqu)(?:\s|$))[\p{L}-]{4,})?)/iu)
    if (m && !lieux.some(l => l.n === plat(m[1]!))) r.autre = m[1]!.slice(0, 40)
  }
  return r
}

/** Une filière répond-elle à une recherche libre (« poisson », « savon ») ? */
export const filiereRepond = (f: Filiere, q: string) => {
  const z = plat(q)
  return !z || plat(f.nom).includes(z) || (FILIERES_EN[f.slug] ?? '').includes(z)
    || (z.length > 2 && Object.entries(SYNONYMES).some(([s, x]) => x === f.slug && s.startsWith(z)))
}
