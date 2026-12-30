// Installe dans le site la version Nuxt d'Afripulse livrée par l'équipe design.
//
// Usage, depuis uafricas_frontend :
//   node scripts/afripulse-integrer.mjs <dossier afripulse de la maquette>/nuxt/sortie
//   node scripts/afripulse-integrer.mjs --accueil   (repose le seul accueil, après
//                                                    une retouche de son gabarit)
//
// La maquette se modifie chez l'équipe design, qui régénère `nuxt/sortie` avec
// son `nuxt/generer.mjs`. On ne retouche jamais les fichiers copiés à la main :
// les quelques raccords propres à la plateforme sont appliqués ICI, et le script
// échoue si l'un d'eux ne trouve plus son point d'ancrage (la maquette a changé,
// il faut alors relire le raccord).
//
//   components/afripulse/  →  app/afripulse/       (hors de l'auto-import Nuxt :
//                                                    les .js de données ne sont
//                                                    pas des composants)
//   public/afripulse/      →  public/afripulse/
//   pages/                 →  ignoré : app/pages/afripulse/[...chemin].vue
//                             est écrite pour la plateforme.
import { cpSync, readFileSync, rmSync, writeFileSync, existsSync, mkdirSync, readdirSync } from 'node:fs'
import { createHash } from 'node:crypto'
import { join, resolve } from 'node:path'

const racine = resolve(import.meta.dirname, '..')
const composants = join(racine, 'app/afripulse')

// L'accueil du site n'est pas celui de la maquette : version épurée demandée le
// 28/12/2026. Gabarit dans `scripts/afripulse/accueil.html`, feuille dans
// `app/assets/css/afripulse-accueil.css`. Si l'équipe design retouche SON accueil,
// l'empreinte ne correspond plus : relire ce qui a changé, le reporter dans le
// gabarit si besoin, puis mettre l'empreinte à jour.
const EMPREINTE_ACCUEIL = '68b2b6fe034d8d5b'
function poserAccueil() {
  const chemin = join(composants, 'Afripulse.vue')
  const texte = readFileSync(chemin, 'utf8').replaceAll('\r\n', '\n')
  const debut = texte.indexOf('    <!-- ===== Accueil : ')
  const fin = texte.indexOf('    <!-- ===== Partir : ')
  if (debut < 0 || fin < debut) throw new Error('Afripulse.vue : section Accueil introuvable.')
  const enPlace = texte.slice(debut, fin)
  const empreinte = createHash('sha256').update(enPlace).digest('hex').slice(0, 16)
  if (empreinte !== EMPREINTE_ACCUEIL && !enPlace.includes('scripts/afripulse/accueil.html')) {
    throw new Error(`Afripulse.vue : l'accueil de la maquette a changé (empreinte ${empreinte}). Relire EMPREINTE_ACCUEIL.`)
  }
  const gabarit = readFileSync(join(racine, 'scripts/afripulse/accueil.html'), 'utf8').replaceAll('\r\n', '\n')
  writeFileSync(chemin, texte.slice(0, debut) + gabarit + texte.slice(fin))
}
if (process.argv[2] === '--accueil') {
  poserAccueil()
  console.log('Accueil d’Afripulse posé dans app/afripulse/Afripulse.vue.')
  process.exit(0)
}

const sortie = process.argv[2]
if (!sortie || !existsSync(join(sortie, 'components/afripulse/Afripulse.vue'))) {
  console.error('Donnez le dossier nuxt/sortie de la maquette Afripulse.')
  process.exit(1)
}

// On vide les dossiers au lieu de les supprimer : Windows refuse de supprimer un
// dossier ouvert dans un terminal ou un éditeur.
function remplacer(source, cible) {
  mkdirSync(cible, { recursive: true })
  for (const nom of readdirSync(cible)) rmSync(join(cible, nom), { recursive: true, force: true })
  cpSync(source, cible, { recursive: true })
}
remplacer(join(sortie, 'components/afripulse'), composants)
// Le logo du site (validé le 21/12/2026) reste celui du site : la maquette livre
// peut-être encore l'ancien. On le garde avant de vider le dossier, puis on le remet.
const logoSite = join(racine, 'public/afripulse/images/logo-africans.png')
const logoGarde = existsSync(logoSite) ? readFileSync(logoSite) : null
remplacer(join(sortie, 'public/afripulse'), join(racine, 'public/afripulse'))
if (logoGarde) writeFileSync(logoSite, logoGarde)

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

// 1. Les autres applications de la plateforme, à leurs vraies adresses.
const ADRESSES = {
  diapertise: '/afrodiapertise',
  sabbafrica: '/afrodiapertise/conges',
  marche: '/marche-africain',
  rootstree: '/arbre-genealogique',
  africonnect: '/retrouve-amis',
  humantech: '/bibliotheque/humaine',
  africalive: '/evenements/liste',
  goodways: '/universite/gouvernance/goodways',
}
{
  const chemin = join(composants, 'reference.js')
  let texte = readFileSync(chemin, 'utf8')
  for (const [id, adresse] of Object.entries(ADRESSES)) {
    const ligne = new RegExp(`^(  ${id}: \\{[^\\n]*?)(?:, adresse: '[^']*')? \\},$`, 'm')
    if (!ligne.test(texte)) throw new Error(`reference.js : module ${id} introuvable dans MODULES.`)
    texte = texte.replace(ligne, `$1, adresse: '${adresse}' },`)
  }
  // Le nom a changé après la livraison de la maquette (Afroconnect, migration 121).
  texte = texte.replaceAll('Africonnect', 'Afroconnect')
  writeFileSync(chemin, texte)
}

// 2. Le jeton d'accès dure 15 minutes : sur un 401, on le renouvelle une fois et
//    on rejoue l'appel avec le NOUVEAU jeton (la prop `jeton` ne suivra qu'au
//    rendu suivant). Les erreurs du serveur arrivent préfixées (« Validation: ») :
//    la page les affiche telles quelles, on retire le préfixe.
raccorder('services.js', [
  ['function creerServices(mode, adresseApi, obtenirJeton) {\n  return mode === \'api\' ? servicesApi(adresseApi, obtenirJeton) : servicesDemo();',
    'function creerServices(mode, adresseApi, obtenirJeton, rafraichir) {\n  return mode === \'api\' ? servicesApi(adresseApi, obtenirJeton, rafraichir) : servicesDemo();'],
  ['function servicesApi(adresseApi, obtenirJeton) {\n  const appeler = async (methode, chemin, corps) => {\n    const jeton = obtenirJeton();',
    'const PREFIXES_ERREUR = /^(Validation|Upload|Non trouve|Non autorise|Acces interdit|Conflit|Limite atteinte|Erreur base de donnees): /;\n\nfunction servicesApi(adresseApi, obtenirJeton, rafraichir) {\n  const appeler = async (methode, chemin, corps, jetonNeuf) => {\n    const jeton = jetonNeuf || obtenirJeton();'],
  ['    const retour = await reponse.json().catch(() => null);\n    if (!reponse.ok || !retour?.success) throw new Error(retour?.error || ',
    '    if (reponse.status === 401 && jeton && !jetonNeuf && rafraichir) {\n      const neuf = await rafraichir();\n      if (neuf) return appeler(methode, chemin, corps, neuf);\n    }\n    const retour = await reponse.json().catch(() => null);\n    if (!reponse.ok || !retour?.success) throw new Error(retour?.error?.replace(PREFIXES_ERREUR, \'\') || '],
])
raccorder('Afripulse.vue', [
  ['    jeton: { type: String, default: \'\' },', '    jeton: { type: String, default: \'\' },\n    // Renouvelle le jeton d\'accès ; rend le nouveau, ou une chaîne vide.\n    rafraichir: { type: Function, default: null },'],
  ['creerServices(this.mode, this.api, () => this.jeton)', 'creerServices(this.mode, this.api, () => this.jeton, () => this.rafraichir?.())'],
])

// 3. Les photos envoyées sont rangées par le serveur sous /uploads/afripulse/ :
//    elles se lisent sur l'adresse de l'API, pas sur celle du site.
raccorder('composants.js', [
  ['const adressePhoto = (nom, petite) => (!nom ? \'\' : ',
    'let baseMedias = \'\';\nconst reglerBaseMedias = (base) => { baseMedias = base || \'\'; };\nconst adressePhoto = (nom, petite) => (!nom ? \'\' : nom.startsWith(\'/uploads/\') ? baseMedias + nom : '],
  ['export { ICONES, accorder,', 'export { reglerBaseMedias, ICONES, accorder,'],
])

// 4. La fiche montre trois personnalités, vivantes ou non (Senghor parmi elles), mais
//    « Tout voir » ne comptait que les vivantes : « Personnalités 1 » sous trois
//    visages. La liste des personnalités les prend toutes, les vivantes d'abord ;
//    les figures historiques gardent en plus leur liste à elles (Racines).
raccorder('Afripulse.vue', [
  ['liste: f.gens.filter((g) => !passe(g)).map(vers(\'gens\'',
    'liste: [...f.gens.filter((g) => !passe(g)), ...f.gens.filter(passe)].map(vers(\'gens\''],
])

// 5. L'accueil épuré du site.
poserAccueil()

console.log('Afripulse installé dans app/afripulse et public/afripulse.')
