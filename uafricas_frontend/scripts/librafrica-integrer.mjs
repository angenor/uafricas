#!/usr/bin/env node
/**
 * Reprend les données dessinées de la maquette Librafrica, telles quelles.
 *
 *   node scripts/librafrica-integrer.mjs ../Bouillons/librafrica-v2
 *
 * Écrit : une silhouette par territoire (`public/librafrica/pays/{iso2}.svg`,
 * appelée par `<use>` : rien ne pèse dans le script de la page), leurs cadres
 * (`utils/librafricaPays.ts`), les icônes (`utils/librafricaIcones.ts`) et les
 * six décors de la salle (`assets/css/librafrica-decors.css`).
 */
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { join, dirname } from 'node:path'
import { fileURLToPath } from 'node:url'

const maquette = process.argv[2]
if (!maquette) throw new Error('Dossier de la maquette attendu')
const front = join(dirname(fileURLToPath(import.meta.url)), '..')
const ENTETE = 'GÉNÉRÉ par scripts/librafrica-integrer.mjs, ne pas modifier.'

const PAYS = new Function(`${readFileSync(join(maquette, 'donnees/carte.js'), 'utf8')};return PAYS`)()
if (PAYS.length !== 89) throw new Error(`${PAYS.length} territoires, 89 attendus`)
mkdirSync(join(front, 'public/librafrica/pays'), { recursive: true })
for (const p of PAYS) {
  if (!p.t || p.b.length !== 4) throw new Error(`Silhouette absente : ${p.c}`)
  writeFileSync(join(front, `public/librafrica/pays/${p.c}.svg`),
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="${p.b.join(' ')}"><path id="p" d="${p.t}"/></svg>\n`)
}
writeFileSync(join(front, 'app/utils/librafricaPays.ts'), `// ${ENTETE}
/** Cadre de chaque silhouette dans le repère de la carte : x, y, largeur, hauteur. */
export const CADRES_LIBRAFRICA: Record<string, readonly [number, number, number, number]> = {
${PAYS.map(p => `  ${p.c}: [${p.b.join(', ')}],`).join('\n')}
}
`)

const icones = JSON.parse(readFileSync(join(maquette, 'donnees/icones.json'), 'utf8'))
writeFileSync(join(front, 'app/utils/librafricaIcones.ts'), `// ${ENTETE}
/** Icônes au trait, grille de 24. */
export const ICONES_LIBRAFRICA: Record<string, string> = ${JSON.stringify(icones, null, 2)}
`)

const html = readFileSync(join(maquette, 'Maquette-Librafrica-v2.html'), 'utf8')

// ─── Les deux cartes : un fichier chacune, un tracé par pays (`<use>`) ─────
const { AMER } = new Function(`${readFileSync(join(maquette, 'donnees/carte.js'), 'utf8')};return { AMER }`)()
const centre = p => [p.b[0] + p.b[2] / 2, p.b[1] + p.b[3] / 2].map(x => +x.toFixed(2))
const afrique = PAYS.filter(p => !p.z)
const amerique = PAYS.filter(p => p.z === 'am').concat({ c: 'ht', b: null, m: AMER.ht })
const trace = p => (p.m === undefined ? p.t : p.m)
const planche = l => `<svg xmlns="http://www.w3.org/2000/svg">${l.map(([id, d]) => `<path id="${id}" d="${d}"/>`).join('')}</svg>\n`
writeFileSync(join(front, 'public/librafrica/carte-af.svg'), planche(afrique.map(p => [p.c, p.t])))
writeFileSync(join(front, 'public/librafrica/carte-am.svg'), planche([['fond', AMER.fond], ...amerique.filter(trace).map(p => [p.c, trace(p)])]))

const constante = (nom) => {
  const m = html.match(new RegExp(`const ${nom}=(\\{[^}]*\\})`))
  if (!m) throw new Error(`${nom} introuvable`)
  return new Function(`return ${m[1]}`)()
}
const villes = constante('VILLES')
const reperes = Object.fromEntries(Object.entries(constante('BUL')).filter(([, v]) => v))
writeFileSync(join(front, 'app/utils/librafricaCarte.ts'), `// ${ENTETE}
type Point = readonly [number, number]
/** Centre de chaque pays sur la carte d'Afrique ; un petit pays a son repère à côté. */
export const AFRIQUE_LIBRAFRICA: Record<string, Point> = ${JSON.stringify(Object.fromEntries(afrique.map(p => [p.c, reperes[p.c] ?? centre(p)])))}
/** Centre de chaque territoire sur la carte des Caraïbes et des Amériques. */
export const AMERIQUES_LIBRAFRICA: Record<string, Point> = ${JSON.stringify(Object.fromEntries(amerique.map(p => [p.c, p.c === 'ht' ? AMER.htc : centre(p)])))}
/** Îles trop petites pour un tracé : un rond. */
export const ILOTS_LIBRAFRICA: readonly string[] = ${JSON.stringify(amerique.filter(p => !trace(p)).map(p => p.c))}
/** Villes où des travaux sont gardés, placées à côté de la carte d'Afrique. */
export const VILLES_LIBRAFRICA: Record<string, Point> = ${JSON.stringify(villes)}
/** Départ d'une ligne sur la carte des Amériques : Montréal, sinon l'est. */
export const MONTREAL_LIBRAFRICA: Point = ${JSON.stringify(AMER.mtl)}
`)

// ─── Les dessins de l'accueil ───────────────────────────────────────────────
const lignes = html.split('\n')
const bloc = (debut, fin) => {
  const i = lignes.findIndex(l => l.startsWith(debut))
  const j = lignes.findIndex((l, k) => k >= i && fin.test(l))
  if (i < 0 || j < 0) throw new Error(`Dessin introuvable : ${debut}`)
  return lignes.slice(i, j + 1).join('\n')
}
const icones2 = JSON.parse(readFileSync(join(maquette, 'donnees/icones.json'), 'utf8'))
const dessins = new Function('P', 'I', `${bloc('function scene(', /<\/svg>\`\}$/)}
${bloc('const livreOuvert', /./)}
${bloc('const enfant', /./)}
${bloc('function sceneRayon', /return .*<\/svg>/)}
${bloc('const TC=', /./)}
${bloc('const forme=', /./)}
${bloc('const liv=', /./)}
${bloc('const pers=', /./)}
${bloc('const mot=', /./)}
${bloc('const bul=', /./)}
${bloc('const DESSIN=', /\]\};\s*$/)}
${bloc('const maison=', /./)}
${bloc('const SCP=', /\]\};\s*$/)}
${bloc('const sceneProjet=', /./)}
return { scene, sceneRayon, DESSIN, SCP, sceneProjet }`)(c => PAYS.find(p => p.c === c), icones2)
mkdirSync(join(front, 'public/librafrica/scenes'), { recursive: true })
const scenes = { 'histoire-1': dessins.scene(0), 'histoire-2': dessins.scene(1), 'histoire-3': dessins.scene(2), 'rayon-etude': dessins.sceneRayon('etude'), 'rayon-oeuvre': dessins.sceneRayon('oeuvre') }
// Les douze activités : l'image large de l'en-tête et des petites cartes, et la haute des grandes cartes.
const HAUT = { seconde: -120, vrai: -120, adopter: -112 }
for (const [cle, dessiner] of Object.entries(dessins.DESSIN)) {
  const [fond, trait] = dessiner()
  for (const [suffixe, cadre] of [['', '0 0 480 240'], ['-haute', `0 ${HAUT[cle] ?? -60} 480 360`]]) {
    scenes[`activite-${cle}${suffixe}`] = `<svg viewBox="${cadre}" preserveAspectRatio="xMidYMid slice"><rect x="-200" y="-200" width="900" height="700" fill="${fond}"/>${trait.replaceAll('font-family="Young Serif"', 'font-family="Young Serif, Georgia, serif"')}</svg>`
  }
}
for (const cle of Object.keys(dessins.SCP)) scenes[`projet-${cle}`] = dessins.sceneProjet(cle)
for (const [nom, svg] of Object.entries(scenes)) {
  if (/undefined|NaN/.test(svg)) throw new Error(`Dessin incomplet : ${nom}`)
  writeFileSync(join(front, `public/librafrica/scenes/${nom}.svg`), `${svg.replace('<svg ', '<svg xmlns="http://www.w3.org/2000/svg" ')}\n`)
}

const decors = [...html.matchAll(/^\[data-decor=(\w+)\]\{.*$/gm)]
if (decors.length !== 6) throw new Error(`${decors.length} décors, 6 attendus`)
writeFileSync(join(front, 'app/assets/css/librafrica-decors.css'), `/* ${ENTETE}
   --f fond, --m motif, --e écriture, --p planche, --n niche de l'étagère. */
${decors.map(d => `[data-decor='${d[1]}'] ${d[0].slice(d[0].indexOf('{'))}`).join('\n')}
`)
console.log(`${PAYS.length} silhouettes, ${Object.keys(icones).length} icônes, ${decors.length} décors`)
