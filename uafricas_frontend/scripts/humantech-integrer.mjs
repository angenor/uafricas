// Installe dans le site la version Nuxt de Humantech livrée par l'équipe design
// (les bibliothèques vivantes, `Bouillons/humantech-a-envoyer.zip`).
//
// Usage, depuis uafricas_frontend :
//   node scripts/humantech-integrer.mjs <dossier humantech de la maquette>/nuxt/sortie
//
// La maquette se modifie chez l'équipe design, qui régénère `nuxt/sortie` avec
// son `nuxt/generer.mjs`. On ne retouche jamais les fichiers copiés à la main :
// les raccords propres à la plateforme sont appliqués ICI, et le script échoue
// si l'un d'eux ne trouve plus son point d'ancrage (la maquette a changé, il
// faut alors relire le raccord).
//
//   components/humantech/  →  app/humantech/   (hors de l'auto-import Nuxt : les
//                                               .js de données ne sont pas des
//                                               composants ; les images restent
//                                               à côté de style.css, qui les cite)
//   pages/                 →  ignoré : app/pages/bibliotheque/humaine/[...chemin].vue
//                             est écrite pour la plateforme.
import { cpSync, readFileSync, rmSync, writeFileSync, existsSync, mkdirSync, readdirSync } from 'node:fs'
import { join, resolve } from 'node:path'

const sortie = process.argv[2]
if (!sortie || !existsSync(join(sortie, 'components/humantech/Humantech.vue'))) {
  console.error('Donnez le dossier nuxt/sortie de la maquette Humantech.')
  process.exit(1)
}
const racine = resolve(import.meta.dirname, '..')
const composants = join(racine, 'app/humantech')

// On vide le dossier au lieu de le supprimer : Windows refuse de supprimer un
// dossier ouvert dans un terminal ou un éditeur.
mkdirSync(composants, { recursive: true })
for (const nom of readdirSync(composants)) rmSync(join(composants, nom), { recursive: true, force: true })
cpSync(join(sortie, 'components/humantech'), composants, { recursive: true })

/** Remplace une fois, ou échoue : un raccord qui ne s'applique plus doit se voir. */
function raccorder(fichier, remplacements) {
  const chemin = join(composants, fichier)
  let texte = readFileSync(chemin, 'utf8')
  for (const [avant, apres] of remplacements) {
    const n = texte.split(avant).length - 1
    if (n !== 1) throw new Error(`${fichier} : « ${avant.slice(0, 60)}… » trouvé ${n} fois au lieu d'une.`)
    texte = texte.replace(avant, () => apres)
  }
  writeFileSync(chemin, texte)
}

// 1. Les autres applications, à leurs adresses sur le site (la maquette visait
//    le domaine de production).
raccorder('reference.js', [
  ["const SITE = 'https://www.africans-world.org';", "const SITE = '';"],
  ["  africalive: SITE + '/evenements/liste',", "  africalive: SITE + '/evenements',"],
])

// 2. Le serveur. L'API a sa propre adresse (`apiBaseUrl`). Le jeton d'accès
//    dure 15 minutes : sur un 401, on le renouvelle une fois et on rejoue
//    l'appel. Les erreurs arrivent préfixées (« Validation: ») : la page les
//    affiche telles quelles, on retire le préfixe. Les photos rangées par le
//    serveur (/uploads/…) et les fichiers des récits se lisent sur l'adresse
//    de l'API.
raccorder('services.js', [
  ["function creerServices(mode, obtenirJeton) {\n  return mode === 'api' ? servicesApi(obtenirJeton) : servicesDemo();",
    "function creerServices(mode, obtenirJeton, adresseApi = '/api', rafraichir = null) {\n  return mode === 'api' ? servicesApi(obtenirJeton, adresseApi, rafraichir) : servicesDemo();"],
  ['function servicesApi(obtenirJeton) {\n  const appeler = async (chemin, corps) => {\n    const jeton = obtenirJeton();',
    "const PREFIXES_ERREUR = /^(Validation|Upload|Non trouve|Non autorise|Acces interdit|Conflit|Limite atteinte|Erreur base de donnees): /;\n\nfunction servicesApi(obtenirJeton, adresseApi, rafraichir) {\n  const base = adresseApi.replace(/\\/api$/, '');\n  const absolue = (adresse) => (adresse && adresse.startsWith('/') ? base + adresse : adresse);\n  const appeler = async (chemin, corps, jetonNeuf) => {\n    const jeton = jetonNeuf || obtenirJeton();"],
  ["    const reponse = await fetch('/api' + chemin, {", '    const reponse = await fetch(adresseApi + chemin, {'],
  ["    const resultat = await reponse.json().catch(() => null);\n    if (!reponse.ok || !resultat?.success) {\n      const erreur = new Error(resultat?.error || ",
    "    if (reponse.status === 401 && jeton && !jetonNeuf && rafraichir) {\n      const neuf = await rafraichir();\n      if (neuf) return appeler(chemin, corps, neuf);\n    }\n    const resultat = await reponse.json().catch(() => null);\n    if (!reponse.ok || !resultat?.success) {\n      const erreur = new Error(resultat?.error?.replace(PREFIXES_ERREUR, '') || "],
  ['    photo: b.photoUrl || null,', '    photo: absolue(b.photoUrl) || null,'],
  ["    maFiche: () => (obtenirJeton() ? appeler('/bibliotheques-humaines/moi/demande').catch(siAbsent(null)) : Promise.resolve(null)),",
    "    maFiche: () => (obtenirJeton()\n      ? appeler('/bibliotheques-humaines/moi/demande').then((f) => f && { ...f, photo: absolue(f.photo) }).catch(siAbsent(null))\n      : Promise.resolve(null)),"],
])

// 3. La page reçoit l'adresse de l'API et de quoi renouveler le jeton. Se
//    connecter passe par la page de connexion du site, qui ramène ici.
raccorder('Humantech.vue', [
  // Chemin relatif explicite : Vite ne résout pas « images/… » dans un gabarit.
  ['<img src="images/logo-africans.png"', '<img src="./images/logo-africans.png"'],
  ["  emits: ['naviguer'],", "  emits: ['naviguer', 'connexion'],"],
  ["    jeton: { type: String, default: '' },",
    "    jeton: { type: String, default: '' },\n    // Adresse de l'API de la plateforme, et renouvellement du jeton d'accès\n    // (rend le nouveau, ou une chaîne vide).\n    api: { type: String, default: '/api' },\n    rafraichir: { type: Function, default: null },"],
  ['this.services = creerServices(this.mode, () => this.jeton);',
    'this.services = creerServices(this.mode, () => this.jeton, this.api, () => this.rafraichir?.());'],
  ['<a class="bouton plein" :href="LIENS.connexion">Se connecter</a>',
    '<a class="bouton plein" :href="LIENS.connexion" @click.prevent="fermer(); $emit(\'connexion\')">Se connecter</a>'],
])

console.log('Humantech installé dans app/humantech.')
