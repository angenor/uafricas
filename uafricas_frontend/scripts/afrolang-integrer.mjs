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

// 6. Accueil : la carte des perles couvre tout le haut de page et l'Afrique s'y
//    cale à droite, à une taille tirée de la HAUTEUR seule. Sur un écran haut
//    par rapport à sa largeur, elle grandit vers la gauche et passe sous le
//    texte. Ici, elle ne dépasse plus le bord droit de la colonne de texte
//    (`.appel`) quand les deux sont côte à côte ; l'arc de la diaspora, qui
//    passe sous le texte, garde sa place. Sur téléphone (texte au-dessus de la
//    carte), rien ne change.
raccorder('Perles.vue', [
  ['k = Math.min((this.l - 2 * marge) / (e - o), (this.h - 2 * marge) / 73.5)',
    'k = Math.min((this.l - 2 * marge) / (e - o), (this.h - 2 * marge) / 73.5, this.collier ? this.placeLibre(r, marge) / (e - o) : Infinity)'],
  ['methods: {',
    'methods: { placeLibre(r, marge) { const t = this.$el.parentElement && this.$el.parentElement.querySelector(\'.appel\'); if (!t) return this.l - 2 * marge; const a = t.getBoundingClientRect(); if (!a.width || a.bottom <= r.top || a.top >= r.bottom) return this.l - 2 * marge; return Math.max(260, this.l - marge - (a.right - r.left) - 32); },'],
])

console.log('AfroLang installé dans app/afrolang et public/afrolang (images et voix).')
