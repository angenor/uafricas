#!/usr/bin/env node
/**
 * Génère `uafricas_backend/doc/bd/schemas/39b_i18n_seed.sql` depuis le bundle
 * `app/i18n/locales/<langue>/*.json` (features 015-i18n et 016 : fr, en, es, pt…).
 *
 *   node scripts/i18n-generer-seed.mjs     (ou : pnpm i18n:seed)
 *
 * - Clés aplaties `<module>.<chemin>` (le nom du fichier est le 1er segment).
 * - `shared.cle_traduction` : une ligne par clé, `valeur_source` = texte fr.
 * - `shared.traduction` : une ligne par clé pour chaque langue AUTRE que fr.
 *   Le français n'y est PAS semé : dans le modèle de `39_i18n.sql`, une ligne
 *   `fr` est une SURCHARGE du texte source faite au back-office (le filtre
 *   « traduites / manquantes » du back-office la lit ainsi, et un PUT égal au
 *   texte source la supprime). La semer ferait passer toute clé pour corrigée.
 *   `--avec-fr` la sème malgré tout (déconseillé).
 * - Idempotent : `ON CONFLICT DO NOTHING` partout — une valeur corrigée au
 *   back-office n'est jamais écrasée. Corollaire : un texte MODIFIÉ dans le
 *   bundle après un premier passage n'atteint pas la base par ce fichier
 *   (seules les clés nouvelles y entrent) ; le pousser par l'import du
 *   back-office (`POST /api/admin/i18n/import/{langue}` avec `ecraser`).
 * - Toute langue du bundle (sous-dossier de `locales/`) est semée ; sa ligne
 *   `shared.langue` doit exister AVANT ce fichier (39_i18n.sql pour fr/en,
 *   39a_i18n_langues_es_pt.sql pour es/pt, 39c_i18n_langues_africaines.sql
 *   pour ar, ha, am, zu, yo, mg, ig, wo, ln, ff ; une nouvelle migration au-delà).
 * - Échoue (code 1) si une valeur est vide, si une clé sort du format du CHECK
 *   SQL, ou si une clé d'une langue traduite n'a pas d'équivalent fr.
 */
import { writeFileSync } from 'node:fs'
import { join, relative } from 'node:path'
import { RACINE_FRONT, FORMAT_CLE, chargerLangue, languesDuBundle } from './i18n-commun.mjs'

const AVEC_FR = process.argv.includes('--avec-fr')
const AUTRES_LANGUES = languesDuBundle().filter(l => l !== 'fr')
const LANGUES_TRADUITES = AVEC_FR ? ['fr', ...AUTRES_LANGUES] : AUTRES_LANGUES
const TAILLE_LOT = 500
const SORTIE = join(RACINE_FRONT, '..', 'uafricas_backend', 'doc', 'bd', 'schemas', '39b_i18n_seed.sql')

const erreurs = []
const dicos = {}
for (const langue of ['fr', ...AUTRES_LANGUES]) {
  const { plat, erreurs: errs, anomalies } = chargerLangue(langue)
  erreurs.push(...errs)
  for (const a of anomalies) erreurs.push(`${langue} ${a.cle} : ${a.raison}`)
  dicos[langue] = plat
}

const cles = Object.keys(dicos.fr).sort()
for (const cle of cles) {
  if (!FORMAT_CLE.test(cle)) erreurs.push(`${cle} : clé hors format du CHECK SQL`)
  if (cle.length > 200) erreurs.push(`${cle} : plus de 200 caractères`)
  if (cle.split('.')[0].length > 60) erreurs.push(`${cle} : module de plus de 60 caractères`)
  if (dicos.fr[cle].trim() === '') erreurs.push(`fr ${cle} : valeur vide`)
}
for (const langue of AUTRES_LANGUES) {
  for (const cle of Object.keys(dicos[langue])) {
    if (!(cle in dicos.fr)) erreurs.push(`${langue} ${cle} : clé absente du français`)
    else if (dicos[langue][cle].trim() === '') erreurs.push(`${langue} ${cle} : valeur vide`)
  }
}
if (erreurs.length) {
  console.error(`✗ ${erreurs.length} erreur(s) — seed non généré :`)
  erreurs.slice(0, 50).forEach(e => console.error(`   ${e}`))
  console.error('   (lancer `node scripts/i18n-verifier.mjs` pour le détail)')
  process.exit(1)
}

/** Littéral SQL standard (`standard_conforming_strings = on`) : seul `'` est doublé. */
const sql = v => `'${String(v).replaceAll('\'', '\'\'')}'`

function lots(lignes) {
  const r = []
  for (let i = 0; i < lignes.length; i += TAILLE_LOT) r.push(lignes.slice(i, i + TAILLE_LOT))
  return r
}

const parties = []
parties.push(`-- ════════════════════════════════════════════════════════════════════════════
-- 39b_i18n_seed.sql — catalogue des clés de traduction du front-office
-- ════════════════════════════════════════════════════════════════════════════
--
--  FICHIER GÉNÉRÉ — NE PAS MODIFIER À LA MAIN.
--  Source : uafricas_frontend/app/i18n/locales/{${['fr', ...AUTRES_LANGUES].join(',')}}/*.json
--  Régénérer après toute modification des dictionnaires du bundle :
--      cd uafricas_frontend && pnpm i18n:verifier && pnpm i18n:seed
--
--  Suppose 39_i18n.sql (tables shared.langue, shared.cle_traduction,
--  shared.traduction ; langues fr et en), 39a_i18n_langues_es_pt.sql
--  (es, pt) et 39c_i18n_langues_africaines.sql (ar, ha, am, zu, yo, mg, ig,
--  wo, ln, ff).
--
--  - shared.cle_traduction : ${cles.length} clés, valeur_source = texte français.
--  - shared.traduction     : langue(s) ${LANGUES_TRADUITES.join(', ')}. Le français n'y est pas semé :
--    une ligne fr y est une SURCHARGE du texte source faite au back-office.
--
--  Idempotent : ON CONFLICT DO NOTHING — une valeur corrigée au back-office
--  n'est jamais écrasée. Un texte MODIFIÉ dans le bundle après un premier
--  passage n'est donc pas repris ici (seules les clés nouvelles entrent) :
--  le pousser par l'import du back-office (POST /api/admin/i18n/import/{langue},
--  « écraser »).
-- ════════════════════════════════════════════════════════════════════════════

SET standard_conforming_strings = on;

BEGIN;
`)

parties.push('-- ── Catalogue des clés ──────────────────────────────────────────────────────')
for (const lot of lots(cles)) {
  const valeurs = lot.map(cle => `    (${sql(cle)}, ${sql(cle.split('.')[0])}, ${sql(dicos.fr[cle])})`).join(',\n')
  parties.push(`INSERT INTO shared.cle_traduction (cle, module, valeur_source) VALUES\n${valeurs}\nON CONFLICT (cle) DO NOTHING;\n`)
}

const comptes = {}
for (const langue of LANGUES_TRADUITES) {
  const lignes = cles.filter(cle => cle in dicos[langue])
  comptes[langue] = lignes.length
  parties.push(`-- ── Traductions : ${langue} (${lignes.length}) ${'─'.repeat(Math.max(0, 52 - String(lignes.length).length))}`)
  for (const lot of lots(lignes)) {
    const valeurs = lot.map(cle => `    (${sql(cle)}, ${sql(langue)}, ${sql(dicos[langue][cle])})`).join(',\n')
    parties.push(`INSERT INTO shared.traduction (cle, langue_code, valeur) VALUES\n${valeurs}\nON CONFLICT (cle, langue_code) DO NOTHING;\n`)
  }
}

parties.push('COMMIT;\n')
const contenu = parties.join('\n')
writeFileSync(SORTIE, contenu)
console.log(`✓ ${relative(process.cwd(), SORTIE)} : ${cles.length} clés, traductions ${Object.entries(comptes).map(([l, n]) => `${l}=${n}`).join(', ')}, ${contenu.split('\n').length} lignes`)
