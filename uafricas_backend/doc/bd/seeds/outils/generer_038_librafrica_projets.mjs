#!/usr/bin/env node
/**
 * Génère seeds/038_librafrica_projets.sql depuis la maquette :
 *
 *   node seeds/outils/generer_038_librafrica_projets.mjs <maquette>/donnees/projets.json
 *
 * Les chiffres relevés dans les cinq études commandées et les projets que les
 * neuf recherches relevées aident à préparer. Les annonces de la maquette sont
 * fictives : elles ne sont pas reprises.
 */
import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const ICI = dirname(fileURLToPath(import.meta.url))
const source = JSON.parse(readFileSync(process.argv[2], 'utf8'))
const connus = new Set(JSON.parse(readFileSync(join(ICI, 'librafrica_travaux.json'), 'utf8')).map(t => t.id))
const q = v => `'${String(v).replaceAll("'", "''")}'`
const verifier = id => { if (!connus.has(id)) throw new Error(`Titre inconnu : ${id}`); return id }

const chiffres = Object.entries(source.chiffres).map(([id, c]) =>
  `    (${q(verifier(id))}, ${q(JSON.stringify(Object.entries(c).map(([nom, valeur]) => ({ nom, valeur }))))})`)
const recherches = source.projets.flatMap(p => p.recherches.map(id => `    (${q(verifier(id))}, ${q(p.cle)})`))

writeFileSync(join(ICI, '..', '038_librafrica_projets.sql'), `-- 038 : Librafrica, projets et chiffres (GÉNÉRÉ par outils/generer_038_librafrica_projets.mjs)
-- Rejouable : un titre signé par son auteur, ou déjà rempli, n'est pas touché.
-- Suppose la migration 115 et le seed 035.
BEGIN;
UPDATE media_content.livre l SET chiffres = x.chiffres::JSONB
  FROM (VALUES
${chiffres.join(',\n')}
  ) x(cle, chiffres)
 WHERE l.cle_import = x.cle AND l.chiffres = '[]' AND l.auteur_accord_le IS NULL;
UPDATE media_content.livre l SET projet = x.projet
  FROM (VALUES
${recherches.join(',\n')}
  ) x(cle, projet)
 WHERE l.cle_import = x.cle AND l.projet IS NULL AND l.auteur_accord_le IS NULL;
COMMIT;
`)
console.log(`${chiffres.length} études, ${recherches.length} recherches`)
