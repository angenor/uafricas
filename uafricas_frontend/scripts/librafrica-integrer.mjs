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
const decors = [...html.matchAll(/^\[data-decor=(\w+)\]\{.*$/gm)]
if (decors.length !== 6) throw new Error(`${decors.length} décors, 6 attendus`)
writeFileSync(join(front, 'app/assets/css/librafrica-decors.css'), `/* ${ENTETE}
   --f fond, --m motif, --e écriture, --p planche, --n niche de l'étagère. */
${decors.map(d => `[data-decor='${d[1]}'] ${d[0].slice(d[0].indexOf('{'))}`).join('\n')}
`)
console.log(`${PAYS.length} silhouettes, ${Object.keys(icones).length} icônes, ${decors.length} décors`)
