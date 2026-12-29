#!/usr/bin/env node
/**
 * Génère seeds/036_librafrica_en_clair.sql depuis librafrica_en_clair.json : le jeu
 * « En mots simples » (une phrase savante, trois traductions) de la maquette.
 *
 *   node seeds/outils/generer_036_librafrica_en_clair.mjs
 */
import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const ICI = dirname(fileURLToPath(import.meta.url))
const phrases = JSON.parse(readFileSync(join(ICI, 'librafrica_en_clair.json'), 'utf8'))
const connus = new Set(JSON.parse(readFileSync(join(ICI, 'librafrica_travaux.json'), 'utf8')).map(t => t.id))
const q = v => `'${String(v).replaceAll("'", "''")}'`
const lignes = phrases.map((p) => {
  const de = v => p.choix.filter(c => c.verdict === v).map(c => c.texte)
  if (!connus.has(p.travail) || ['juste', 'trop fort', 'à côté'].some(v => de(v).length !== 1)) throw new Error(`${p.travail} : travail inconnu, ou trois verdicts attendus`)
  return `    (${q(p.travail)}, ${q(JSON.stringify({ phrase: p.phrase, juste: de('juste')[0], fort: de('trop fort')[0], cote: de('à côté')[0] }))})`
})
writeFileSync(join(ICI, '../036_librafrica_en_clair.sql'), `-- 036 : Librafrica, « En mots simples » (GÉNÉRÉ par outils/generer_036_librafrica_en_clair.mjs)
-- Rejouable : une phrase déjà là, ou un titre signé par son auteur, n'est pas réécrit.
-- Suppose la migration 110 et le seed 035.
UPDATE media_content.livre l SET en_clair = x.jeu::JSONB
  FROM (VALUES
${lignes.join(',\n')}
  ) x(cle, jeu)
 WHERE l.cle_import = x.cle AND l.en_clair IS NULL AND l.auteur_accord_le IS NULL;
`)
console.log(`${lignes.length} phrases écrites`)
