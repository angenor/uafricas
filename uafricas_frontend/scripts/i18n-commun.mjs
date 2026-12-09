/**
 * Outils partagés des scripts i18n (feature 015-i18n) : lecture des
 * dictionnaires du bundle `app/i18n/locales/{langue}/{module}.json` et
 * aplatissement `<module>.<chemin>`. Node pur, aucune dépendance.
 */
import { readdirSync, readFileSync, existsSync } from 'node:fs'
import { join, dirname } from 'node:path'
import { fileURLToPath } from 'node:url'

export const RACINE_FRONT = join(dirname(fileURLToPath(import.meta.url)), '..')
export const DOSSIER_LOCALES = join(RACINE_FRONT, 'app', 'i18n', 'locales')

/** Format imposé par le CHECK de `shared.cle_traduction.cle` (39_i18n.sql). */
export const FORMAT_CLE = /^[a-z0-9_]+(\.[a-zA-Z0-9_]+)+$/

/** Langues présentes dans le bundle (sous-dossiers de `locales/`). */
export function languesDuBundle() {
  return readdirSync(DOSSIER_LOCALES, { withFileTypes: true })
    .filter(d => d.isDirectory())
    .map(d => d.name)
    .sort()
}

/**
 * Aplatit un arbre JSON en `{ "<prefixe>.<chemin>": valeur }`.
 * Les feuilles non textuelles sont signalées dans `anomalies`.
 */
export function aplatir(arbre, prefixe, sortie = {}, anomalies = []) {
  for (const [k, v] of Object.entries(arbre)) {
    const cle = `${prefixe}.${k}`
    if (typeof v === 'string') sortie[cle] = v
    else if (v && typeof v === 'object' && !Array.isArray(v)) aplatir(v, cle, sortie, anomalies)
    else anomalies.push({ cle, raison: Array.isArray(v) ? 'tableau (non supporté)' : `valeur de type ${v === null ? 'null' : typeof v}` })
  }
  return sortie
}

/**
 * Charge tous les modules d'une langue.
 * → `{ plat: { cle: valeur }, modules: [nom], erreurs: [texte], anomalies: [{cle, raison}] }`
 */
export function chargerLangue(langue) {
  const dossier = join(DOSSIER_LOCALES, langue)
  const plat = {}
  const modules = []
  const erreurs = []
  const anomalies = []
  if (!existsSync(dossier)) return { plat, modules, erreurs: [`dossier absent : ${dossier}`], anomalies }
  for (const fichier of readdirSync(dossier).filter(f => f.endsWith('.json')).sort()) {
    const module = fichier.slice(0, -5)
    modules.push(module)
    let arbre
    try {
      arbre = JSON.parse(readFileSync(join(dossier, fichier), 'utf8'))
    }
    catch (e) {
      erreurs.push(`${langue}/${fichier} : JSON invalide (${e.message})`)
      continue
    }
    if (!arbre || typeof arbre !== 'object' || Array.isArray(arbre)) {
      erreurs.push(`${langue}/${fichier} : la racine doit être un objet`)
      continue
    }
    aplatir(arbre, module, plat, anomalies)
  }
  return { plat, modules, erreurs, anomalies }
}
