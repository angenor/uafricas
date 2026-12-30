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
import { createHash } from 'node:crypto'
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
// Le logo du site (validé le 21/12/2026) reste celui du site : la maquette livre
// peut-être encore l'ancien. On le garde avant de vider le dossier, puis on le remet.
const logoSite = join(racine, 'public/afrolang/images/logo-africans.png')
const logoGarde = existsSync(logoSite) ? readFileSync(logoSite) : null
remplacer(join(sortie, 'public/afrolang'), join(racine, 'public/afrolang'))
if (logoGarde) writeFileSync(logoSite, logoGarde)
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
//    Une salle publique servie par le serveur s'ouvre dans la salle en direct
//    de la maquette (`Direct`), branchée sur la visioconférence (section 7).
//    Une rencontre porte l'adresse de sa page (`/afrolang/rencontre/{id}`) : on
//    y réserve, et son bouton « Entrer » revient sur `/afrolang#/salle/{id}`.
//    Sans adresse ni salle publique, en mode `api`, la langue n'a pas encore de
//    salle réelle : on ne montre pas la scène d'exemple, aux personnes fictives.
raccorder('Afrolang.vue', [
  ['jeton: { type: String, default: \'\' } },', 'jeton: { type: String, default: \'\' }, rafraichir: { type: Function, default: null } },'],
  ['  emits: [\'connexion\'],', '  emits: [\'connexion\', \'naviguer\'],'],
  ['surConnexion: () => this.$emit(\'connexion\') });', 'surConnexion: () => this.$emit(\'connexion\'), rafraichir: () => this.rafraichir?.() });'],
  ['    entrer(s) { if (s.adresse) { location.href = s.adresse; return; } this.salle = s; gagner(s.code); },',
    '    entrer(s) { if (this.mode === \'api\' && s.publique) { this.salle = s; gagner(s.code); return; } if (s.adresse) { gagner(s.code); this.$emit(\'naviguer\', s.adresse); return; } if (this.mode === \'api\') { this.annoncer(\'La salle de cette langue ouvre bientôt. Tu peux déjà l’écouter, chercher ses mots et jouer.\'); return; } this.salle = s; gagner(s.code); },'],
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
  ['nom: \'Africonnect\'', 'nom: \'Afroconnect\''],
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
  ['\'https://www.africans-world.org/devenir-expert\'', '\'/afrodiapertise/offrir\''],
])
raccorder('Jouer.vue', [
  [':href="\'https://www.africans-world.org/activites/\' + q[3]" target="_blank" rel="noopener"', ':href="\'/activites/\' + q[3]"'],
])

// 5. Étape 2 : les rencontres à heure fixe (migration 79, `afrolang_espace.rs`).
//    Le serveur crée la rencontre, fixe sa durée et ses places, et fait le code
//    d'une rencontre privée (la maquette le tirait dans le navigateur). Une
//    rencontre porte l'adresse de sa page, `/afrolang/rencontre/{id}`, où l'on
//    réserve et d'où l'on entre ; le code ne s'y montre au guide que le temps de
//    l'onglet. Les salles publiques passent après les rencontres dans les listes,
//    et la page d'une langue reconnaît sa salle publique à `publique`.
raccorder('ecrans.js', [
  ['const toutesSalles = () => [...COMMUNS.salles, ...ETAT.creees].sort((a, b) => a.dans - b.dans);',
    'const toutesSalles = () => [...COMMUNS.salles, ...ETAT.creees].sort((a, b) => (a.publique ? 1 : 0) - (b.publique ? 1 : 0) || a.dans - b.dans);'],
])
raccorder('Fiche.vue', [
  ['publique() { return this.salles.find((s) => s.dans <= 0 && !s.prive) || {',
    'publique() { return this.salles.find((s) => s.publique) || this.salles.find((s) => s.dans <= 0 && !s.prive && !s.adresse) || {'],
  ['    salles() { return toutesSalles().filter((s) => s.code === this.l.code); },',
    '    salles() { return toutesSalles().filter((s) => s.code === this.l.code); }, rencontres() { return this.salles.filter((s) => !s.publique && s.adresse); },'],
  ['components: { Etoffe, Ecoute, Icone, Trait, Portrait }', 'components: { Etoffe, Ecoute, Icone, Trait, Portrait, LigneSalle }'],
  ['import { toutesSalles } from \'./ecrans.js\';', 'import { toutesSalles } from \'./ecrans.js\';\nimport LigneSalle from \'./LigneSalle.vue\';'],
  ['<Trait nom="plus"></Trait>Proposer une rencontre</button>',
    '<Trait nom="plus"></Trait>Proposer une rencontre</button><a href="/afrolang/rencontre"><Trait nom="cadenas"></Trait>Rejoindre avec un code</a>'],
  ['</button></nav></div>',
    '</button></nav><section v-if="rencontres.length" class="largeur rencontres-langue" aria-labelledby="t-rencontres"><h2 id="t-rencontres">Rencontres</h2><LigneSalle v-for="s in rencontres" :key="s.id" :s="s" @entrer="$emit(\'entrer\', $event)" @annonce="$emit(\'annonce\', $event)"></LigneSalle></section></div>'],
])
raccorder('LigneSalle.vue', [
  ['\'Place réservée. Un rappel partira une heure avant.\'', '\'Place réservée.\''],
])
raccorder('Creer.vue', [
  ['import { ETAT } from \'./services.js\';', 'import { ETAT, SERVICES, gardable } from \'./services.js\';'],
  ['erreur: \'\' }; },', 'erreur: \'\', envoi: false }; },'],
  ['<button class="bouton plein grand">Ouvrir la salle</button>', '<button class="bouton plein grand" :disabled="envoi">Ouvrir la salle</button>'],
  ['methods: { valider() {',
    'methods: { async ouvrirSurServeur() { if (!this.l) { this.erreur = \'Choisissez la langue de la salle.\'; return; } if (!SERVICES.jeton) { SERVICES.surConnexion(); return; } if (this.envoi) return; this.envoi = true; this.erreur = \'\'; try { const s = await SERVICES.appeler(\'POST\', \'/salles\', { code: this.l.code, type: this.type, pour: this.type === \'cours\' ? this.pour : undefined, titre: this.titre.trim(), debut: Date.now() + +this.quand * 6e4, prive: this.prive }); if (s.codeSecret) { try { sessionStorage.setItem(\'afrolang-code-\' + s.id, s.codeSecret); } catch { /* stockage bloqué */ } } ETAT.creees.push(s); SERVICES.photo = gardable(ETAT); this.$emit(\'fait\', s); } catch (e) { this.erreur = e.message; } finally { this.envoi = false; } }, valider() { if (SERVICES.mode === \'api\') { this.ouvrirSurServeur(); return; }'],
])
raccorder('Afrolang.vue', [
  ['    creee(s) { this.creation = null; ', '    creee(s) { this.creation = null; if (s.adresse) { this.$emit(\'naviguer\', s.adresse); return; } '],
])

// 6. Accueil : la carte qui dit bonjour (maquette validée le 28/12/2026) est écrite
//    pour la plateforme dans `app/afrolang-pont/accueil/`, au même contrat que
//    l'accueil de l'équipe design (`aide`, `entrer`, `annonce`, `creer`). Celui de
//    la maquette n'est plus chargé : si l'équipe design le change, le script le
//    dit, à relire avant de décider s'il faut reprendre quelque chose.
raccorder('Afrolang.vue', [
  [`import Accueil from './Accueil.vue';`, `import Accueil from '../afrolang-pont/accueil/Accueil.vue';`],
])
const EMPREINTE_ACCUEIL = 'def4fe4127b0de4a'
const accueilMaquette = join(composants, 'Accueil.vue')
const empreinte = createHash('sha256').update(readFileSync(accueilMaquette)).digest('hex').slice(0, 16)
if (empreinte !== EMPREINTE_ACCUEIL) console.warn(`Accueil.vue de la maquette a changé (empreinte ${empreinte}) : à relire.`)
rmSync(accueilMaquette)

// 7. La salle en direct (`Direct.vue`) sur la visioconférence du site. La
//    définition de la maquette passe par `brancherDirect` (`app/afrolang-pont/
//    direct.js`) : en mode `api`, les personnes, les caméras, les micros,
//    l'écran partagé, le tour de parole, le fil, les réactions et les
//    signalements viennent de LiveKit et des routes `/api/afrolang/sessions/*`
//    (`app/afrolang-pont/salle.js`), et le serveur vérifie chaque droit.
//    Le thème du jour et le tableau (écrit par la modération, vu par tous)
//    sont partagés. Ce que le site n'a pas encore est caché ici, en mode `api`
//    seulement : roue du thème, sanctions minutées, écran et crayon confiés,
//    passation de la modération, salles privées créées depuis la salle (un
//    lien mène aux rencontres), et les réactions ou réponses à un message.
raccorder('Direct.vue', [
  [`import { REACTIONS_SALLE, frapperRoue } from './salle.js';`,
    `import { REACTIONS_SALLE, frapperRoue } from './salle.js';\nimport { brancherDirect } from '../afrolang-pont/direct.js';`],
  ['export default {\n  // Salle en direct', 'export default brancherDirect({\n  // Salle en direct'],
  ['  },\n};\n</script>', '  },\n});\n</script>'],
  [`<video v-if="g === 'moi' && camera" :ref="lierCamera" class="ma-camera" :class="{ miroir }" autoplay muted playsinline></video>`,
    `<video v-if="pont ? pont.aVideo(g) : g === 'moi' && camera" :ref="(el) => pont ? pont.lier(el, g) : lierCamera(el)" class="ma-camera" :class="{ miroir: miroir && g === 'moi' }" autoplay muted playsinline></video>`],
  [`<span v-if="peutSanctionner && g !== 'moi'" class="barre-modo-suite"`, `<span v-if="peutSanctionner && g !== 'moi' && !pont" class="barre-modo-suite"`],
  [`<b>Tu partages ton écran</b> · tout le monde le voit<button type="button" class="bouton rouge petit-s" @click="finPartage">Arrêter le partage</button>`,
    `<template v-if="partageur === 'moi' || !pont"><b>Tu partages ton écran</b> · tout le monde le voit<button type="button" class="bouton rouge petit-s" @click="finPartage">Arrêter le partage</button></template><b v-else>{{ MEMBRES[partageur]?.nom || 'Quelqu’un' }} partage son écran</b>`],
  [`<button type="button" :aria-pressed="modeTheme === 'roue'" @click="modeTheme = 'roue'">`, `<button v-if="!pont" type="button" :aria-pressed="modeTheme === 'roue'" @click="modeTheme = 'roue'">`],
  ['<div v-if="peutSanctionner" class="groupe-t crayon-t"', '<div v-if="peutSanctionner && !pont" class="groupe-t crayon-t"'],
  [`<button type="button" class="bouton ocre" :disabled="demandesMain.some((d) => d.qui === 'moi' && d.quoi === 'tableau')" @click="demanderMain('tableau')">`,
    `<button v-if="!pont" type="button" class="bouton ocre" :disabled="demandesMain.some((d) => d.qui === 'moi' && d.quoi === 'tableau')" @click="demanderMain('tableau')">`],
  [`'Tout le monde voit le tableau. La modération écrit et donne le crayon.'`, `(pont ? 'Tout le monde voit le tableau. La modération y écrit.' : 'Tout le monde voit le tableau. La modération écrit et donne le crayon.')`],
  ['<span><b>Tu regardes le tableau.</b>La modération donne le crayon.</span>', `<span><b>Tu regardes le tableau.</b>{{ pont ? 'La modération y écrit.' : 'La modération donne le crayon.' }}</span>`],
  ['<p class="note-direct">', '<p v-if="!pont" class="note-direct">'],
  [`<span v-if="peutSanctionner && g !== 'moi' && g !== 'afrolang'" class="mains"`, `<span v-if="peutSanctionner && g !== 'moi' && g !== 'afrolang' && !pont" class="mains"`],
  [`<template v-if="peutSanctionner && g !== 'moi' && g !== 'afrolang'"><button v-if="sanctions[g]"`, `<template v-if="peutSanctionner && g !== 'moi' && g !== 'afrolang' && !pont"><button v-if="sanctions[g]"`],
  ['<template v-if="jeModere && !designe">', '<template v-if="jeModere && !designe && !pont">'],
  ['<section id="salles-privees" class="salles-privees">', '<template v-if="!pont"><section id="salles-privees" class="salles-privees">'],
  ['Vérifie-le auprès de la personne qui t’invite.</p></form></template>',
    'Vérifie-le auprès de la personne qui t’invite.</p></form></template><section v-else id="salles-privees" class="salles-privees"><h3><Trait nom="cadenas"></Trait>Salles privées</h3><p class="note">Une salle privée ou une rencontre se propose pour une heure choisie, puis se rejoint avec son code.</p><button type="button" class="bouton plein" @click="$emit(\'creer\', s.code)"><Trait nom="plus"></Trait>Proposer une rencontre</button> <a class="bouton" href="/afrolang/rencontre"><Trait nom="cadenas"></Trait>J’ai un code</a></section></template>'],
  ['<div class="reac-chat animaux" role="group" aria-label="Réactions">', '<div v-if="!pont" class="reac-chat animaux" role="group" aria-label="Réactions">'],
  ['<button type="button" class="aime-chat"', '<button v-if="!pont" type="button" class="aime-chat"'],
  ['<button type="button" @click="ouvrirReponse(m)">', '<button v-if="!pont" type="button" @click="ouvrirReponse(m)">'],
  ['<button type="button" @click="auTableau(m)">', '<button v-if="!pont" type="button" @click="auTableau(m)">'],
  ['<button type="button" class="bouton plein grand" @click="entrer">J’accepte et j’entre<Trait nom="suite"></Trait></button>',
    '<button type="button" class="bouton plein grand" :disabled="pont && pont.etat === \'connexion\'" @click="entrer">{{ pont && pont.etat === \'connexion\' ? \'Connexion…\' : \'J’accepte et j’entre\' }}<Trait nom="suite"></Trait></button>'],
])
// Une salle se change sans fermer la page : chaque salle a son propre pont.
// Une rencontre s'ouvre aussi par son adresse, `#/salle/{id}`.
raccorder('Afrolang.vue', [
  ['<direct v-if="salle" :s="salle"', '<direct v-if="salle" :key="salle.id" :s="salle"'],
  [`import { MENU, SOUS, PAGES } from './menu.js';`, `import { MENU, SOUS, PAGES } from './menu.js';\nimport { trouverSalle } from '../afrolang-pont/direct.js';`],
  [`if (p === 'salles') { location.replace('#/langues'); return; }`, `if (p === 'salles') { location.replace('#/langues'); return; } if (p === 'salle' && x) { this.ouvrirParAdresse(x); return; }`],
  ['    creer(code) { this.rendre = document.activeElement;',
    '    async ouvrirParAdresse(id) { if (!this.pret) await new Promise((ok) => { const fin = this.$watch(\'pret\', (v) => { if (v) { fin(); ok(); } }); }); let s = null; try { s = await trouverSalle(id); } catch (e) { this.annoncer(e.message); } location.replace(s ? \'#/langue/\' + s.code : \'#/accueil\'); if (s) this.salle = s; },\n    creer(code) { this.rendre = document.activeElement;'],
])

// 8. La hauteur libre (`--libre`) se mesure aussi à l'arrivée des langues. La
//    maquette mesure 0,6 s après l'ouverture au plus tard : si le serveur répond
//    ensuite, l'écran n'a pas de hauteur et le bas de page (les six portes de
//    l'accueil) passe sous la fenêtre.
raccorder('Afrolang.vue', [
  ['  watch: { jeton() { this.charger(); } },',
    '  watch: { jeton() { this.charger(); }, pret() { this.$nextTick(this.mesure); } },'],
])
console.log('AfroLang installé dans app/afrolang et public/afrolang (images et voix).')
