#!/usr/bin/env node
/**
 * Contrôle de cohérence de l'internationalisation (feature 015-i18n).
 *
 *   node scripts/i18n-verifier.mjs           (ou : pnpm i18n:verifier)
 *   node scripts/i18n-verifier.mjs --detail  (liste complète des avertissements)
 *
 * ERREURS (code de sortie 1) :
 *   - JSON invalide, feuille non textuelle, valeur vide, clé hors format SQL ;
 *   - parité fr/en : mêmes clés, mêmes paramètres `{x}`, même nombre de formes
 *     de pluriel `|` (une langue de plus dans le bundle est comparée à fr) ;
 *   - message refusé par le compilateur de vue-i18n (caractère réservé nu :
 *     `@ { } |`) ou message lié `@:` (presque toujours un `@` non échappé) ;
 *   - clé littérale utilisée hors `/admin` (`t('…')`, `$t('…')`, `te('…')`,
 *     `keypath="…"`) absente du français.
 * AVERTISSEMENTS (n'échouent pas) :
 *   - clés dynamiques non vérifiables (préfixes) ;
 *   - littéraux qui ressemblent à une clé d'un module connu mais n'existent pas ;
 *   - clés orphelines (jamais référencées, ni littéralement ni par préfixe) ;
 *   - texte resté en dur dans les templates publics (heuristique) ;
 *   - formatage de date/nombre figé en français hors `/admin`.
 */
import { readdirSync, readFileSync, statSync } from 'node:fs'
import { join, relative } from 'node:path'
import { createRequire } from 'node:module'
import { RACINE_FRONT, FORMAT_CLE, languesDuBundle, chargerLangue } from './i18n-commun.mjs'

const DETAIL = process.argv.includes('--detail')
const require = createRequire(import.meta.url)

// ── Dépendances transitives (vue-i18n → @intlify/message-compiler ; vue → compiler-sfc)
function resoudreCompilateurMessages() {
  const depuisVueI18n = createRequire(require.resolve('vue-i18n'))
  try {
    return depuisVueI18n('@intlify/message-compiler')
  }
  catch {
    const depuisCore = createRequire(depuisVueI18n.resolve('@intlify/core-base'))
    return depuisCore('@intlify/message-compiler')
  }
}
const compilateur = resoudreCompilateurMessages()
const { parse: parserSfc } = await import('vue/compiler-sfc')

const APP = join(RACINE_FRONT, 'app')
const erreurs = []
const avert = {
  dynamiques: [],
  ressemblantes: [],
  orphelines: [],
  texteEnDur: new Map(),
  formatage: [],
  divers: [],
}

// ════════════════════════════════════════════════════════════════════════
// 1. Dictionnaires : validité, parité, compilation
// ════════════════════════════════════════════════════════════════════════
const langues = languesDuBundle()
if (!langues.includes('fr')) {
  console.error('✗ Dossier app/i18n/locales/fr introuvable.')
  process.exit(1)
}
const dicos = {}
for (const langue of langues) {
  const { plat, modules, erreurs: errs, anomalies } = chargerLangue(langue)
  dicos[langue] = { plat, modules }
  erreurs.push(...errs)
  for (const a of anomalies) erreurs.push(`${langue} ${a.cle} : ${a.raison}`)
}
const fr = dicos.fr.plat

/** Analyse un message : erreurs de compilation, paramètres nommés, formes de pluriel, liens. */
function analyserMessage(message) {
  const problemes = []
  const parseur = compilateur.createParser({ onError: e => problemes.push(e.message) })
  let ast
  try {
    ast = parseur.parse(message)
  }
  catch (e) {
    problemes.push(e.message)
  }
  const parametres = new Set()
  let formes = 1
  let lie = false
  const parcourir = (n) => {
    if (!n || typeof n !== 'object') return
    if (n.type === 1 && Array.isArray(n.cases)) formes = n.cases.length
    if (n.type === 4 && n.key != null) parametres.add(String(n.key))
    if (n.type === 5 && n.index != null) parametres.add(String(n.index))
    if (n.type === 6) lie = true
    for (const v of Object.values(n)) {
      if (Array.isArray(v)) v.forEach(parcourir)
      else if (v && typeof v === 'object' && v.type !== undefined) parcourir(v)
    }
  }
  if (ast) parcourir(ast.body ?? ast)
  return { problemes, parametres, formes, lie }
}

const analyses = {}
for (const langue of langues) {
  analyses[langue] = {}
  for (const [cle, valeur] of Object.entries(dicos[langue].plat)) {
    if (langue === 'fr' || langue === 'en') {
      if (!FORMAT_CLE.test(cle)) erreurs.push(`${langue} ${cle} : clé hors format ^[a-z0-9_]+(\\.[a-zA-Z0-9_]+)+$`)
      if (cle.length > 200) erreurs.push(`${langue} ${cle} : clé de plus de 200 caractères`)
    }
    if (valeur.trim() === '') {
      erreurs.push(`${langue} ${cle} : valeur vide`)
      continue
    }
    const a = analyserMessage(valeur)
    analyses[langue][cle] = a
    for (const p of a.problemes) erreurs.push(`${langue} ${cle} : message invalide pour vue-i18n (${p}) — « ${valeur} »`)
    if (a.lie) erreurs.push(`${langue} ${cle} : message lié « @: » — un @ littéral s'écrit {'@'} — « ${valeur} »`)
  }
}

// Racine répétée (`media.json` contenant `{ "media": … }`) : contraire à la convention.
for (const module of dicos.fr.modules) {
  if (Object.keys(fr).some(c => c.startsWith(`${module}.${module}.`)))
    avert.divers.push(`fr/${module}.json : le nom du module est répété à la racine du JSON`)
}

// Parité : toute langue du bundle face au français.
const parite = { manquantes: 0, enTrop: 0 }
// Modules rendus en français et en anglais seulement (consigne de l'équipe) :
// les autres langues affichent le français, sans bloquer le contrôle.
const FR_EN_SEULEMENT = ['librafrica', 'afrozmarket', 'afroconnect']
const facultatif = (langue, module) => langue !== 'en' && FR_EN_SEULEMENT.includes(module)
for (const langue of langues.filter(l => l !== 'fr')) {
  const autre = dicos[langue].plat
  const modulesFr = new Set(dicos.fr.modules)
  const modulesAutre = new Set(dicos[langue].modules)
  for (const m of modulesFr) if (!modulesAutre.has(m) && !facultatif(langue, m)) erreurs.push(`${langue}/${m}.json : module absent (présent en fr)`)
  for (const m of modulesAutre) if (!modulesFr.has(m)) erreurs.push(`${langue}/${m}.json : module inconnu du français`)
  for (const cle of Object.keys(fr)) {
    if (!(cle in autre)) {
      if (facultatif(langue, cle.split('.')[0])) continue
      parite.manquantes++
      erreurs.push(`${langue} ${cle} : clé manquante (présente en fr)`)
      continue
    }
    const af = analyses.fr[cle]
    const aa = analyses[langue][cle]
    if (!af || !aa) continue
    const pf = [...af.parametres].sort().join(',')
    const pa = [...aa.parametres].sort().join(',')
    if (pf !== pa) erreurs.push(`${langue} ${cle} : paramètres différents — fr {${pf}} / ${langue} {${pa}}`)
    if (af.formes !== aa.formes) erreurs.push(`${langue} ${cle} : ${af.formes} forme(s) de pluriel en fr, ${aa.formes} en ${langue}`)
  }
  for (const cle of Object.keys(autre)) {
    if (!(cle in fr)) {
      parite.enTrop++
      erreurs.push(`${langue} ${cle} : clé absente du français`)
    }
  }
}

// ════════════════════════════════════════════════════════════════════════
// 2. Sources : clés utilisées, préfixes dynamiques, orphelines
// ════════════════════════════════════════════════════════════════════════
/** Fichiers publics : tout `app/` sauf le back-office. */
function estAdmin(rel) {
  return /(^|\/)(pages|components)\/admin(\/|$)/.test(rel)
    || /(^|\/)layouts\/admin\.vue$/.test(rel)
    || /(^|\/)composables\/useAdmin[^/]*\.ts$/.test(rel)
    || /(^|\/)middleware\/admin[^/]*\.ts$/.test(rel)
}
function lister(dossier, acc = []) {
  for (const e of readdirSync(dossier)) {
    const p = join(dossier, e)
    if (statSync(p).isDirectory()) {
      if (e === 'i18n' || e === 'node_modules') continue
      lister(p, acc)
    }
    else if (/\.(vue|ts)$/.test(e) && !e.endsWith('.d.ts')) acc.push(p)
  }
  return acc
}
const tousFichiers = lister(APP).map(p => ({ abs: p, rel: relative(RACINE_FRONT, p) }))
const publics = tousFichiers.filter(f => !estAdmin(relative(APP, f.abs)))

const MODULES = new Set(dicos.fr.modules)
const clesUtilisees = new Map() // cle → [fichier]
const prefixesDynamiques = new Map() // prefixe → [fichier]
const litterauxClesConnus = new Set() // toute chaîne littérale égale à une clé (constantes `cle:`…)

const RE_APPEL_LITTERAL = /(?<![\w$.])(?:\$t|t|te|\$te|tm|\$tm)\(\s*(['"])((?:(?!\1)[^\\\n])+)\1\s*([,)])/g
const RE_APPEL_GABARIT = /(?<![\w$.])(?:\$t|t|te|\$te|tm|\$tm)\(\s*`([^`]*)`/g
const RE_APPEL_CONCAT = /(?<![\w$.])(?:\$t|t|te|\$te|tm|\$tm)\(\s*(['"])((?:(?!\1)[^\\\n])*)\1\s*\+/g
const RE_KEYPATH = /(?<![:\w-])keypath\s*=\s*"([^"]+)"/g
const RE_KEYPATH_LIE = /:keypath\s*=\s*"\s*'([^']+)'\s*"/g
const RE_KEYPATH_GABARIT = /:keypath\s*=\s*"\s*`([^`]*)`\s*"/g
const RE_LITTERAL = /(['"`])([a-z0-9_]+(?:\.[a-zA-Z0-9_]+)+)(\.?)\1/g
// Guillemets doubles exclus des « ressemblantes » : dans un template, `v-if="compte.niveau"` est une expression.
const RE_LITTERAL_PREFIXE = /(['"`])([a-z0-9_]+(?:\.[a-zA-Z0-9_]+)*\.)\$\{/g

const noter = (map, cle, fichier) => {
  if (!map.has(cle)) map.set(cle, new Set())
  map.get(cle).add(fichier)
}
const noterPrefixe = (prefixe, fichier) => {
  // Préfixe utile : au moins « module. » d'un module connu.
  const module = prefixe.split('.')[0]
  if (MODULES.has(module)) noter(prefixesDynamiques, prefixe, fichier)
}

for (const f of publics) {
  const src = readFileSync(f.abs, 'utf8')
  for (const m of src.matchAll(RE_APPEL_LITTERAL)) {
    const cle = m[2]
    if (/^[a-z0-9_]+(\.[a-zA-Z0-9_]+)+$/.test(cle)) noter(clesUtilisees, cle, f.rel)
  }
  for (const m of src.matchAll(RE_APPEL_GABARIT)) {
    const contenu = m[1]
    const i = contenu.indexOf('${')
    if (i === -1) noter(clesUtilisees, contenu, f.rel)
    else noterPrefixe(contenu.slice(0, i), f.rel)
  }
  for (const m of src.matchAll(RE_APPEL_CONCAT)) noterPrefixe(m[2], f.rel)
  for (const m of src.matchAll(RE_KEYPATH)) noter(clesUtilisees, m[1], f.rel)
  for (const m of src.matchAll(RE_KEYPATH_LIE)) noter(clesUtilisees, m[1], f.rel)
  for (const m of src.matchAll(RE_KEYPATH_GABARIT)) {
    const i = m[1].indexOf('${')
    if (i === -1) noter(clesUtilisees, m[1], f.rel)
    else noterPrefixe(m[1].slice(0, i), f.rel)
  }
  // Toute chaîne littérale « module.xxx » : clé stockée dans une constante
  // (`cle: 'marche.types.vente'`) ou préfixe complété plus loin (`'jeu.formes.' + f`).
  for (const m of src.matchAll(RE_LITTERAL)) {
    const cle = m[2]
    if (!MODULES.has(cle.split('.')[0])) continue
    if (m[3] === '.') { noterPrefixe(`${cle}.`, f.rel); continue }
    if (cle in fr) litterauxClesConnus.add(cle)
    else if (!Object.keys(fr).some(k => k.startsWith(`${cle}.`))) {
      if (m[1] !== '"') avert.ressemblantes.push(`${f.rel} : '${cle}'`)
    }
    else noterPrefixe(`${cle}.`, f.rel) // sous-arbre passé à un composant qui complète la clé
  }
  for (const m of src.matchAll(RE_LITTERAL_PREFIXE)) noterPrefixe(m[2], f.rel)
}

for (const [cle, fichiers] of clesUtilisees) {
  if (!(cle in fr)) {
    const sousArbre = Object.keys(fr).some(k => k.startsWith(`${cle}.`))
    const message = `clé utilisée absente du français : ${cle} (${[...fichiers].join(', ')})`
    if (sousArbre) avert.divers.push(`${message} — c'est un sous-arbre, pas un message`)
    else erreurs.push(message)
  }
}
for (const [prefixe, fichiers] of prefixesDynamiques) {
  const couvertes = Object.keys(fr).filter(k => k.startsWith(prefixe)).length
  avert.dynamiques.push(`${prefixe}* (${couvertes} clé(s) couvertes) — ${[...fichiers].slice(0, 3).join(', ')}${fichiers.size > 3 ? '…' : ''}`)
  if (couvertes === 0) avert.divers.push(`préfixe dynamique sans aucune clé : ${prefixe} (${[...fichiers].join(', ')})`)
}
const prefixes = [...prefixesDynamiques.keys()]
for (const cle of Object.keys(fr)) {
  if (clesUtilisees.has(cle) || litterauxClesConnus.has(cle)) continue
  if (prefixes.some(p => cle.startsWith(p))) continue
  avert.orphelines.push(cle)
}

// ════════════════════════════════════════════════════════════════════════
// 3. Texte resté en dur dans les templates publics (heuristique)
// ════════════════════════════════════════════════════════════════════════
/** Marques et noms propres (plan § Conventions) : jamais traduits. */
const MARQUES = [
  'Africans Télé International', 'Africans Thématique', 'Africans International', 'Africans Télé', 'Africans Radio',
  'Retrouv\'Amis', 'AfricanS', 'HumanTech', 'NuMeTech', 'Goodways', 'MOOC', 'CLOM',
  'UAfricas', 'Africans', 'Africans-world', 'Afrolang', 'Vidafrica', 'Afripulse', 'Codimoi', 'Codi-moi', 'Africamood',
  'Humantech', 'Diapertise', 'Librafrica', 'Africanphonie', 'INUDA', 'Championship', 'Africarise', 'Opafrica', 'Novagouv',
  'Muniversa', 'Mindshiftlab', 'Rootstree', 'Afroconnect', 'Sabbafrica', 'AfroZmarket', 'Afroculture', 'Africalive',
  'FactCheck', 'Factcheck', 'Ideaforces', 'IdeaForces', 'Excalidraw', 'LiveKit', 'YouTube', 'Facebook',
  'WhatsApp', 'Telegram', 'LinkedIn', 'Twitter', 'Instagram', 'TikTok', 'Google', 'CinetPay', 'Afrique', 'Africa',
]
/** Jetons techniques sans traduction. */
const JETONS = new Set(['ESC', 'esc', 'UTC', 'px', 'PDF', 'URL', 'FCFA', 'XOF', 'EUR', 'USD', 'NGN', 'ISO', 'ID', 'UUID', 'API', 'SSE', 'HD', 'OK', 'vs', 'FAQ', 'GPS', 'km', 'MB', 'Mo', 'Ko', 'Go', 'JPG', 'PNG', 'WebP', 'MP3', 'MP4', 'SRT', 'VTT', 'JSON', 'CSV', 'Ctrl', 'Shift', 'Esc', 'Enter', 'Tab', 'fa', 'h', 'min', 'sec', 'x', 'kg', 'cm'])
const ATTRS_TEXTE = new Set(['placeholder', 'title', 'aria-label', 'alt', 'label', 'libelle', 'titre', 'sous-titre', 'texte', 'description', 'aria-description'])
const BALISES_IGNOREES = new Set(['style', 'script', 'code', 'pre', 'svg', 'path', 'ClientOnly', 'noscript'])
const FICHIERS_IGNORES = [
  /(^|\/)pages\/refonte\.vue$/, // maquette de la refonte, hors périmètre
  /(^|\/)components\/vidafrica\/VidafricaTapToMark\.vue$/, // monté seulement par /admin/vidafrica (le public a VidafricaTapToMarkPublic)
]

function texteSuspect(texte) {
  let t = texte.replace(/\s+/g, ' ').trim()
  if (!t) return false
  for (const m of MARQUES) t = t.replaceAll(m, ' ')
  // Entités HTML, URL, e-mails, classes FontAwesome.
  t = t.replace(/&[a-z]+;|&#\d+;/gi, ' ').replace(/https?:\/\/\S+|www\.\S+|\S+@\S+/g, ' ').replace(/\bfa-[\w-]+/g, ' ')
  const mots = t.match(/[A-Za-zÀ-ÖØ-öø-ÿŒœ][A-Za-zÀ-ÖØ-öø-ÿŒœ'’-]*/g) ?? []
  return mots.some(mot => mot.replace(/['’-]/g, '').length >= 2 && !JETONS.has(mot))
}

function parcourirTemplate(noeud, rapport) {
  if (!noeud) return
  if (noeud.type === 1) {
    if (BALISES_IGNOREES.has(noeud.tag)) return
    for (const p of noeud.props ?? []) {
      if (p.type === 6 && ATTRS_TEXTE.has(p.name) && p.value && texteSuspect(p.value.content))
        rapport.push(`l.${p.loc.start.line} ${p.name}="${p.value.content.trim().slice(0, 70)}"`)
    }
  }
  if (noeud.type === 2 && texteSuspect(noeud.content))
    rapport.push(`l.${noeud.loc.start.line} « ${noeud.content.replace(/\s+/g, ' ').trim().slice(0, 70)} »`)
  for (const enfant of noeud.children ?? []) parcourirTemplate(enfant, rapport)
}

for (const f of publics.filter(f => f.rel.endsWith('.vue'))) {
  if (FICHIERS_IGNORES.some(re => re.test(f.rel))) continue
  const src = readFileSync(f.abs, 'utf8')
  let descripteur
  try {
    descripteur = parserSfc(src, { filename: f.abs }).descriptor
  }
  catch (e) {
    avert.divers.push(`${f.rel} : SFC illisible (${e.message})`)
    continue
  }
  const ast = descripteur.template?.ast
  if (!ast) continue
  const rapport = []
  parcourirTemplate(ast, rapport)
  if (rapport.length) avert.texteEnDur.set(f.rel, rapport)
}

// ════════════════════════════════════════════════════════════════════════
// 4. Formatage figé en français hors `/admin`
// ════════════════════════════════════════════════════════════════════════
const RE_FORMATAGE = [
  { re: /toLocale\w*String\(\s*['"]fr/g, quoi: "toLocale*String('fr…')" },
  { re: /from\s+['"]date-fns\/locale['"]/g, quoi: 'date-fns/locale' },
  { re: /\bdateRelativeDepuis\b/g, quoi: 'dateRelativeDepuis' },
]
const FORMATAGE_AUTORISE = [/composables\/useFormatLocale\.ts$/]
for (const f of publics) {
  if (FORMATAGE_AUTORISE.some(re => re.test(f.rel))) continue
  const lignes = readFileSync(f.abs, 'utf8').split('\n')
  lignes.forEach((ligne, i) => {
    if (/^\s*(\*|\/\/)/.test(ligne)) return // commentaires
    for (const { re, quoi } of RE_FORMATAGE) {
      re.lastIndex = 0
      if (re.test(ligne)) avert.formatage.push(`${f.rel}:${i + 1} ${quoi}`)
    }
  })
}

// ════════════════════════════════════════════════════════════════════════
// Rapport
// ════════════════════════════════════════════════════════════════════════
const LIMITE = DETAIL ? Infinity : 15
const titre = t => console.log(`\n── ${t}`)
const liste = (elements) => {
  elements.slice(0, LIMITE).forEach(e => console.log(`   ${e}`))
  if (elements.length > LIMITE) console.log(`   … et ${elements.length - LIMITE} de plus (--detail pour tout voir)`)
}

console.log('Vérification i18n — app/i18n/locales')
for (const langue of langues) console.log(`   ${langue} : ${Object.keys(dicos[langue].plat).length} clés, ${dicos[langue].modules.length} modules`)
console.log(`   fichiers publics analysés : ${publics.length} ; clés littérales utilisées : ${clesUtilisees.size} ; préfixes dynamiques : ${prefixesDynamiques.size}`)

titre(`AVERTISSEMENT — clés dynamiques non vérifiables (${avert.dynamiques.length} préfixes)`)
liste(avert.dynamiques.sort())
avert.ressemblantes = [...new Set(avert.ressemblantes)]
titre(`AVERTISSEMENT — littéraux ressemblant à une clé, absents du français (${avert.ressemblantes.length}) — souvent des types de notification ou des chemins de propriété`)
liste(avert.ressemblantes)
titre(`AVERTISSEMENT — clés orphelines (${avert.orphelines.length} / ${Object.keys(fr).length})`)
liste(avert.orphelines)
const totalEnDur = [...avert.texteEnDur.values()].reduce((s, r) => s + r.length, 0)
titre(`AVERTISSEMENT — texte possiblement en dur dans les templates (${totalEnDur} occurrences, ${avert.texteEnDur.size} fichiers)`)
for (const [fichier, rapport] of [...avert.texteEnDur].slice(0, DETAIL ? Infinity : 40)) {
  console.log(`   ${fichier} (${rapport.length})`)
  rapport.slice(0, DETAIL ? Infinity : 3).forEach(r => console.log(`      ${r}`))
}
if (!DETAIL && avert.texteEnDur.size > 40) console.log(`   … et ${avert.texteEnDur.size - 40} fichiers de plus (--detail)`)
titre(`AVERTISSEMENT — formatage figé en français hors /admin (${avert.formatage.length})`)
liste(avert.formatage)
if (avert.divers.length) {
  titre(`AVERTISSEMENT — divers (${avert.divers.length})`)
  liste(avert.divers)
}

titre(`ERREURS (${erreurs.length})`)
liste(erreurs)
console.log('')
if (erreurs.length) {
  console.log(`✗ ${erreurs.length} erreur(s) bloquante(s).`)
  process.exit(1)
}
console.log('✓ Aucune erreur bloquante.')
