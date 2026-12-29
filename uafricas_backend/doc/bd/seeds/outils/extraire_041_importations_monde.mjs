/**
 * Ce que chaque pays d'Afrique achète au MONDE ENTIER, rangé dans les mêmes
 * filières et sur la même période que `zlecaf_importations.json` (achats faits en
 * Afrique) : les deux se comparent donc ligne à ligne.
 *
 * Source : base BACI du CEPII (Etalab 2.0), API publique de l'OEC, SH 2022,
 * moyenne annuelle 2022-2024. Les règles SH4 → filière sont LUES dans
 * `extraire_025_importations_oec.py` : une seule table, jamais deux.
 *
 * Usage : node extraire_041_importations_monde.mjs <dossier de cache>
 * Sorties : zlecaf_importations_monde.json et
 *           uafricas_frontend/app/marche/donnees/hors-afrique.json (part et fournisseurs).
 */
import fs from 'node:fs'
import path from 'node:path'
import { execFile } from 'node:child_process'
import { promisify } from 'node:util'
import { fileURLToPath } from 'node:url'

const ici = path.dirname(fileURLToPath(import.meta.url))
const cache = process.argv[2]
if (!cache) throw new Error('Donner le dossier de cache')
fs.mkdirSync(cache, { recursive: true })
const lire = f => fs.readFileSync(path.join(ici, f), 'utf8')

// ── Règles partagées avec le relevé des achats africains
const py = lire('extraire_025_importations_oec.py')
const deux = n => String(n).padStart(2, '0')
const plage = (a, b) => Array.from({ length: b - a + 1 }, (_, i) => String(a + i).padStart(4, '0'))
const chapitre = c => Array.from({ length: 99 }, (_, i) => deux(c) + deux(i + 1))
const TABLE = new Map()
for (const [, slug, expression] of py.slice(py.indexOf('REGLES = ['), py.indexOf('TABLE = {}')).matchAll(/\("([a-z-]+)",\s*([\s\S]*?)\)(?=,\s*(?:\(|#|\]))/g)) {
  const codes = []
  for (const t of expression.matchAll(/for n in range\((\d+), (\d+)\)|plage\((\d+), (\d+)\)|chapitre\((\d+)\)|"(\d{4})"/g)) {
    if (t[1]) for (let n = +t[1]; n < +t[2]; n++) codes.push(...chapitre(n))
    else if (t[3]) codes.push(...plage(+t[3], +t[4]))
    else if (t[5]) codes.push(...chapitre(+t[5]))
    else codes.push(t[6])
  }
  for (const c of codes) if (!TABLE.has(c)) TABLE.set(c, slug)
}
const afrique = JSON.parse(lire('zlecaf_importations.json'))
const slugs = new Set(TABLE.values())
for (const p of Object.values(afrique.pays)) for (const i of p.importations) if (!slugs.has(i.filiere)) throw new Error(`Règle non lue : ${i.filiere}`)

const iso2 = Object.fromEntries(lire('pays_iso3.txt').trim().split(/\r?\n/).map(l => l.split('|')))
const iso3 = Object.fromEntries(Object.entries(iso2).map(([k, v]) => [v, k]))
const lancer = promisify(execFile)
const API = i => `https://api-v2.oec.world/tesseract/data.jsonrecords?cube=trade_i_baci_a_22&drilldowns=Exporter+Country,HS4&measures=Trade+Value&include=Importer+Country:af${i.toLowerCase()};Year:2022,2023,2024`
const telecharger = async (c) => {
  const f = path.join(cache, `${c}.json`)
  for (let i = 0; i < 4; i++) {
    if (fs.existsSync(f) && fs.statSync(f).size) { try { return JSON.parse(fs.readFileSync(f, 'utf8')).data } catch { fs.unlinkSync(f) } }
    await lancer('curl', ['-s', '-m', '120', '-o', f, API(iso3[c])]).catch(() => {})
  }
  throw new Error(`Téléchargement refusé : ${c}`)
}
const arrondi = (v, n = 1) => Math.round(v * 10 ** n) / 10 ** n
const plus = (m, k, v) => m.set(k, (m.get(k) ?? 0) + v)
const premiers = (m, total) => [...m].sort((a, b) => b[1] - a[1]).filter(([k]) => iso2[k]).slice(0, 3).map(([k, v]) => [iso2[k].toLowerCase(), Math.round(100 * v / total)]).filter(x => x[1] >= 1)

const pays = {}
const hors = {}
const file = Object.keys(afrique.pays)
await Promise.all(Array.from({ length: 4 }, async () => {
  for (let c; (c = file.shift());) {
    const lignes = await telecharger(c)
    let total = 0, africain = 0
    const origines = new Map(), filieres = new Map()
    for (const l of lignes) {
      const v = l['Trade Value'] / 3
      const id = l['Exporter Country ID']
      const de = id.slice(2).toUpperCase()
      const ici = id.startsWith('af')
      total += v
      if (ici) africain += v
      plus(origines, de, v)
      const f = TABLE.get(String(l['HS4 ID']).slice(-4))
      if (!f) continue
      if (!filieres.has(f)) filieres.set(f, { v: 0, a: 0, o: new Map() })
      const z = filieres.get(f)
      z.v += v
      if (ici) z.a += v
      plus(z.o, de, v)
    }
    const deja = Object.fromEntries(afrique.pays[c].importations.map(i => [i.filiere, i.valeur_musd]))
    pays[c] = [...filieres].filter(([, z]) => z.v / 1e6 >= 0.1).sort((a, b) => b[1].v - a[1].v).map(([f, z]) => {
      const ecart = Math.abs(z.a / 1e6 - (deja[f] ?? 0))
      if (ecart > 1 && ecart > 0.1 * (deja[f] ?? 0)) console.warn(`écart ${c} ${f} : ${arrondi(z.a / 1e6)} lu, ${deja[f] ?? 0} dans le seed 025`)
      return { filiere: f, valeur_musd: arrondi(z.v / 1e6), part_afrique: arrondi(100 * z.a / z.v), fournisseurs: premiers(z.o, z.v) }
    })
    hors[c.toLowerCase()] = [arrondi(100 * africain / total), premiers(origines, total), pays[c].filter(z => z.part_afrique < 50).slice(0, 5).map(z => z.filiere)]
  }
}))
const trier = o => Object.fromEntries(Object.entries(o).sort(([a], [b]) => a.localeCompare(b)))
const releve_le = new Date().toISOString().slice(0, 10)
fs.writeFileSync(path.join(ici, 'zlecaf_importations_monde.json'), JSON.stringify({ source: afrique.source, periode: afrique.periode, releve_le, pays: trier(pays) }, null, 1) + '\n')
const lignes = Object.entries(trier(hors)).map(([c, v]) => `${JSON.stringify(c)}:${JSON.stringify(v)}`).join(',\n')
fs.writeFileSync(path.join(ici, '../../../../../uafricas_frontend/app/marche/donnees/hors-afrique.json'), `{"annee":${JSON.stringify(afrique.periode)},"source":"https://oec.world","pays":{\n${lignes}\n}}\n`)
console.log(`${Object.keys(pays).length} pays, ${Object.values(pays).flat().length} lignes`)
