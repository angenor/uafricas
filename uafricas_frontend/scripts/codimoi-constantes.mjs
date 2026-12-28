// Écrit `uafricas_backend/src/constants/codimoi.json` : ce que le serveur de Codimoi
// contrôle (rubriques et sujets, pays, royaumes du défi). À relancer après toute
// modification de `app/codimoi/donnees/`.
//
//   node scripts/codimoi-constantes.mjs
import { writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { RUBRIQUES } from '../app/codimoi/donnees/rubriques.js'
import { REGIONS } from '../app/codimoi/donnees/regions.js'
import { ROYAUMES } from '../app/codimoi/donnees/royaumes.js'

const cible = join(dirname(fileURLToPath(import.meta.url)), '../../uafricas_backend/src/constants/codimoi.json')
const ids = RUBRIQUES.map((r) => r.id)
if (new Set(ids).size !== ids.length) throw new Error('Deux rubriques portent le même identifiant')
const pays = REGIONS.flatMap((r) => r.pays)
if (new Set(pays.map((p) => p.code)).size !== pays.length) throw new Error('Un pays est cité deux fois')

writeFileSync(cible, JSON.stringify({
  rubriques: RUBRIQUES.map(({ id, nom, site, sujets }) => ({ id, nom, site, sujets })),
  pays: pays.map(({ code, nom }) => ({ code, nom })),
  royaumes: ROYAUMES.map(({ id, nom, de, a, lon, lat, rx, ry }) => ({ id, nom, de, a, lon, lat, rx, ry })),
}, null, 1) + '\n')
console.log(`${ids.length} rubriques, ${pays.length} pays, ${ROYAUMES.length} royaumes`)
