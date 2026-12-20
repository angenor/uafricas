// Installe dans le site la version Nuxt d'AfroLang livrée par l'équipe design.
//
// Usage, depuis uafricas_frontend :
//   node scripts/afrolang-integrer.mjs <dossier afrolang de la maquette>/nuxt/sortie
//
// Même principe que `scripts/afripulse-integrer.mjs` : la maquette se modifie
// chez l'équipe design, qui régénère `nuxt/sortie` avec son `nuxt/generer.mjs`.
// On ne retouche jamais les fichiers copiés à la main : les raccords propres à la
// plateforme sont appliqués ICI, et le script échoue si l'un d'eux ne trouve plus
// son point d'ancrage (la maquette a changé, il faut relire le raccord).
//
//   components/afrolang/  →  app/afrolang/          (hors de l'auto-import Nuxt)
//   public/afrolang/      →  public/afrolang/
//   ../../sons/           →  public/afrolang/sons/   (`generer.mjs` ne les copie pas :
//                                                     LISEZMOI, version 53)
//   pages/, plugins/      →  ignorés : app/pages/afrolang/index.vue est écrite pour la
//                             plateforme et pose elle-même `$al` (la maquette touche au
//                             navigateur dès le chargement de ses modules : elle ne doit
//                             être importée que côté client).
import { cpSync, readFileSync, rmSync, writeFileSync, existsSync, mkdirSync, readdirSync } from 'node:fs'
import { join, resolve } from 'node:path'

const sortie = process.argv[2]
if (!sortie || !existsSync(join(sortie, 'components/afrolang/Afrolang.vue'))) {
  console.error('Donnez le dossier nuxt/sortie de la maquette AfroLang.')
  process.exit(1)
}
const racine = resolve(import.meta.dirname, '..')
const composants = join(racine, 'app/afrolang')
const sons = join(sortie, '..', '..', 'sons')
if (!existsSync(sons)) {
  console.error(`Dossier des voix introuvable : ${sons}`)
  process.exit(1)
}

// On vide les dossiers au lieu de les supprimer : Windows refuse de supprimer un
// dossier ouvert dans un terminal ou un éditeur.
function remplacer(source, cible) {
  mkdirSync(cible, { recursive: true })
  for (const nom of readdirSync(cible)) rmSync(join(cible, nom), { recursive: true, force: true })
  cpSync(source, cible, { recursive: true })
}
remplacer(join(sortie, 'components/afrolang'), composants)
remplacer(join(sortie, 'public/afrolang'), join(racine, 'public/afrolang'))
cpSync(sons, join(racine, 'public/afrolang/sons'), { recursive: true })

/** Remplace une fois, ou échoue : un raccord qui ne s'applique plus doit se voir. */
function raccorder(fichier, remplacements) {
  const chemin = join(composants, fichier)
  let texte = readFileSync(chemin, 'utf8')
  for (const [avant, apres] of remplacements) {
    const n = texte.split(avant).length - 1
    if (n !== 1) throw new Error(`${fichier} : « ${avant.slice(0, 60)}… » trouvé ${n} fois au lieu d'une.`)
    texte = texte.replace(avant, apres)
  }
  writeFileSync(chemin, texte)
}

// 1. Le serveur : la page a son propre sous-scope, `/api/afrolang/espace`
//    (`handlers/afrolang_espace.rs`) ; les routes historiques de `/api/afrolang`
//    (salles, sessions, lexique) gardent leurs adresses, et `POST /salles` y
//    existe déjà avec un autre sens.
//    Le jeton d'accès dure 15 minutes : sur un 401, on le renouvelle une fois et
//    on rejoue l'appel. Les erreurs du serveur arrivent préfixées (« Validation: ») :
//    la page les affiche telles quelles, on retire le préfixe.
raccorder('services.js', [
  ['  async demarrer({ mode = \'demo\', api = \'\', jeton = \'\', surErreur, surConnexion } = {}) {\n    Object.assign(this, { mode, api, jeton, surErreur: surErreur || this.surErreur, surConnexion: surConnexion || this.surConnexion });',
    '  async demarrer({ mode = \'demo\', api = \'\', jeton = \'\', surErreur, surConnexion, rafraichir } = {}) {\n    Object.assign(this, { mode, api, jeton, rafraichir: rafraichir || null, surErreur: surErreur || this.surErreur, surConnexion: surConnexion || this.surConnexion });'],
  ['  async appeler(methode, chemin, corps) {',
    '  async appeler(methode, chemin, corps, renouvele) {'],
  ['    const reponse = await fetch(`${this.api}/afrolang${chemin}`, {',
    '    const reponse = await fetch(`${this.api}/afrolang/espace${chemin}`, {'],
  ['    const retour = await reponse.json().catch(() => null);\n    if (!reponse.ok || !retour?.success) throw new Error(retour?.error || ',
    '    if (reponse.status === 401 && this.jeton && !renouvele && this.rafraichir) {\n      const neuf = await this.rafraichir();\n      if (neuf) { this.jeton = neuf; return this.appeler(methode, chemin, corps, true); }\n    }\n    const retour = await reponse.json().catch(() => null);\n    if (!reponse.ok || !retour?.success) throw new Error(retour?.error?.replace(/^(Validation|Upload|Non trouve|Non autorise|Acces interdit|Conflit|Limite atteinte|Erreur base de donnees): /, \'\') || '],
])

// 2. L'enveloppe : renouvellement du jeton, et entrée dans une salle.
//    Une salle publique servie par le serveur porte l'adresse de la
//    visioconférence actuelle (`/afrolang/session/{id}`) : la page change
//    d'adresse dans le site, sans recharger. Sans adresse, en mode `api`, la
//    langue n'a pas encore de salle réelle : la scène de la maquette (`Direct`)
//    est une simulation avec des personnes fictives, on ne l'ouvre pas.
raccorder('Afrolang.vue', [
  ['jeton: { type: String, default: \'\' } },', 'jeton: { type: String, default: \'\' }, rafraichir: { type: Function, default: null } },'],
  ['  emits: [\'connexion\'],', '  emits: [\'connexion\', \'naviguer\'],'],
  ['surConnexion: () => this.$emit(\'connexion\') });', 'surConnexion: () => this.$emit(\'connexion\'), rafraichir: () => this.rafraichir?.() });'],
  ['    entrer(s) { if (s.adresse) { location.href = s.adresse; return; } this.salle = s; gagner(s.code); },',
    '    entrer(s) { if (s.adresse) { gagner(s.code); this.$emit(\'naviguer\', s.adresse); return; } if (this.mode === \'api\') { this.annoncer(\'La salle de cette langue ouvre bientôt. Tu peux déjà l’écouter, chercher ses mots et jouer.\'); return; } this.salle = s; gagner(s.code); },'],
])

// 3. La langue de l'interface suit celle du site (la page règle `REGLAGES.langue`) :
//    la maquette ne doit pas réécrire `<html lang>`, que le site tient pour ses
//    14 langues.
raccorder('langues.js', [
  ['Vue.watch(() => REGLAGES.langue, (l) => { document.documentElement.lang = l; try {', 'Vue.watch(() => REGLAGES.langue, (l) => { try {'],
])

// 4. Les autres applications, à leurs adresses sur ce site (et non sur le site de
//    production, ni sur les maquettes de claude.ai).
raccorder('village.js', [
  ['const SITE = \'https://www.africans-world.org\';', 'const SITE = \'\';'],
  ['\'/opportunite-afrique\'', '\'/afripulse\''],
  ['\'/universite/gouvernance/bad-good-habits\'', '\'/universite/gouvernance/goodhabits\''],
])
{
  // Les maquettes déjà faites : sur la plateforme, ces portes mènent aux pages elles-mêmes.
  const chemin = join(composants, 'village.js')
  const texte = readFileSync(chemin, 'utf8')
  const ligne = /^const MAQUETTES = \{[^\n]*\};$/m
  if (!ligne.test(texte)) throw new Error('village.js : MAQUETTES introuvable.')
  writeFileSync(chemin, texte.replace(ligne, 'const MAQUETTES = {};'))
}
raccorder('contenus.js', [
  ['\'https://www.africans-world.org/devenir-expert\'', '\'/devenir-expert\''],
])
raccorder('Jouer.vue', [
  [':href="\'https://www.africans-world.org/activites/\' + q[3]" target="_blank" rel="noopener"', ':href="\'/activites/\' + q[3]"'],
])

console.log('AfroLang installé dans app/afrolang et public/afrolang (images et voix).')
