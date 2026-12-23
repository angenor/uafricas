// Installe dans le site la version Nuxt d'Afrodiapertise livrée par l'équipe
// design (Diapertise + Sabbafrica + offres d'emploi, `Bouillons/diapertise-a-envoyer.zip`).
//
// Usage, depuis uafricas_frontend :
//   node scripts/afrodiapertise-integrer.mjs <dossier diapertise de la maquette>/nuxt/sortie
//
// La maquette se modifie chez l'équipe design, qui régénère `nuxt/sortie` avec
// son `nuxt/generer.mjs`. On ne retouche jamais les fichiers copiés à la main :
// les raccords propres à la plateforme sont appliqués ICI, et le script échoue
// si l'un d'eux ne trouve plus son point d'ancrage (la maquette a changé, il
// faut alors relire le raccord).
//
//   components/afrodiapertise/  →  app/afrodiapertise/     (hors de l'auto-import
//                                                            Nuxt : les .js de
//                                                            données ne sont pas
//                                                            des composants)
//   public/afrodiapertise/      →  public/afrodiapertise/
//   pages/                      →  ignoré : app/pages/afrodiapertise/[...chemin].vue
//                                  est écrite pour la plateforme.
import { cpSync, readFileSync, rmSync, writeFileSync, existsSync, mkdirSync, readdirSync } from 'node:fs'
import { join, resolve } from 'node:path'

const sortie = process.argv[2]
if (!sortie || !existsSync(join(sortie, 'components/afrodiapertise/Afrodiapertise.vue'))) {
  console.error('Donnez le dossier nuxt/sortie de la maquette Afrodiapertise.')
  process.exit(1)
}
const racine = resolve(import.meta.dirname, '..')
const composants = join(racine, 'app/afrodiapertise')

// On vide les dossiers au lieu de les supprimer : Windows refuse de supprimer un
// dossier ouvert dans un terminal ou un éditeur.
function remplacer(source, cible) {
  mkdirSync(cible, { recursive: true })
  for (const nom of readdirSync(cible)) rmSync(join(cible, nom), { recursive: true, force: true })
  cpSync(source, cible, { recursive: true })
}
remplacer(join(sortie, 'components/afrodiapertise'), composants)
// Le logo du site (validé le 21/12/2026) reste celui du site.
const logoSite = join(racine, 'public/afrodiapertise/images/logo-africans.png')
const logoGarde = existsSync(logoSite) ? readFileSync(logoSite) : null
remplacer(join(sortie, 'public/afrodiapertise'), join(racine, 'public/afrodiapertise'))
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

// 1. Les autres applications, à leurs adresses sur le site (la maquette visait
//    le domaine de production, et l'ancienne adresse d'Afripulse). Les fiches
//    pays d'Afripulse se trouvent désormais par leur code ISO2.
raccorder('reference.js', [
  ["  accueil: 'https://www.africans-world.org/',", "  accueil: '/',"],
  ["  opafrica: 'https://www.africans-world.org/actions',", "  opafrica: '/actions',"],
  ["  afripulse: 'https://www.africans-world.org/opportunite-afrique',", "  afripulse: '/afripulse',"],
  ["  rootstree: 'https://www.africans-world.org/arbre-genealogique',", "  rootstree: '/arbre-genealogique',"],
  ["  africalive: 'https://www.africans-world.org/evenements',", "  africalive: '/evenements',"],
  ["  africamood: 'https://www.africans-world.org/medias',", "  africamood: '/medias',"],
])
// Mêmes codes que `exchange.pays_page` (migration 95).
const CODES_PAYS = {
  'Afrique du Sud': 'za', 'Algérie': 'dz', 'Angola': 'ao', 'Bénin': 'bj', 'Botswana': 'bw', 'Burkina Faso': 'bf',
  'Burundi': 'bi', 'Cameroun': 'cm', 'Cap-Vert': 'cv', 'Centrafrique': 'cf', 'Comores': 'km', 'Congo': 'cg',
  'Côte d’Ivoire': 'ci', 'Djibouti': 'dj', 'Égypte': 'eg', 'Érythrée': 'er', 'Eswatini': 'sz', 'Éthiopie': 'et',
  'Gabon': 'ga', 'Gambie': 'gm', 'Ghana': 'gh', 'Guinée': 'gn', 'Guinée équatoriale': 'gq', 'Guinée-Bissau': 'gw',
  'Kenya': 'ke', 'Lesotho': 'ls', 'Liberia': 'lr', 'Libye': 'ly', 'Madagascar': 'mg', 'Malawi': 'mw', 'Mali': 'ml',
  'Maroc': 'ma', 'Maurice': 'mu', 'Mauritanie': 'mr', 'Mozambique': 'mz', 'Namibie': 'na', 'Niger': 'ne',
  'Nigeria': 'ng', 'Ouganda': 'ug', 'RD Congo': 'cd', 'Rwanda': 'rw', 'Sao Tomé-et-Principe': 'st', 'Sénégal': 'sn',
  'Seychelles': 'sc', 'Sierra Leone': 'sl', 'Somalie': 'so', 'Soudan': 'sd', 'Soudan du Sud': 'ss', 'Tanzanie': 'tz',
  'Tchad': 'td', 'Togo': 'tg', 'Tunisie': 'tn', 'Zambie': 'zm', 'Zimbabwe': 'zw',
}
raccorder('afripulse.js', [
  ["const ficheAfripulse = (nom) => LIENS.afripulse + (FICHES_AFRIPULSE[nom] ? '/' + FICHES_AFRIPULSE[nom].id : '');",
    `const CODES_PAYS = ${JSON.stringify(CODES_PAYS)};\nconst ficheAfripulse = (nom) => LIENS.afripulse + (CODES_PAYS[nom] ? '/pays/' + CODES_PAYS[nom] : '');`],
])

// 2. Le serveur. Le jeton d'accès dure 15 minutes : sur un 401, on le renouvelle
//    une fois et on rejoue l'appel avec le NOUVEAU jeton. Les erreurs arrivent
//    préfixées (« Validation: ») : la page les affiche telles quelles, on retire
//    le préfixe. Les photos rangées par le serveur (/uploads/…) se lisent sur
//    l'adresse de l'API ; une fiche sans photo prend le dessin du compte. « Mon
//    pont » (lien, ville, envie, pays) n'existe que dans la page : on le garde
//    sur l'appareil.
raccorder('services.js', [
  ["function creerServices(mode, adresseApi, obtenirJeton) {\n  return mode === 'api' ? servicesApi(adresseApi, obtenirJeton) : servicesDemo();",
    "function creerServices(mode, adresseApi, obtenirJeton, rafraichir) {\n  return mode === 'api' ? servicesApi(adresseApi, obtenirJeton, rafraichir) : servicesDemo();"],
  ['function servicesApi(adresseApi, obtenirJeton) {\n  // corps : un objet (JSON) ou un FormData (fichier).\n  const demander = async (methode, adresse, corps) => {\n    const jeton = obtenirJeton(), fichier = corps instanceof FormData;',
    "const PREFIXES_ERREUR = /^(Validation|Upload|Non trouve|Non autorise|Acces interdit|Conflit|Limite atteinte|Erreur base de donnees): /;\nconst CLE_PONT = 'afrodiapertise-pont';\n\nfunction servicesApi(adresseApi, obtenirJeton, rafraichir) {\n  const base = adresseApi.replace(/\\/api$/, '');\n  const photo = (x) => { if (x && typeof x === 'object') x.photo = !x.photo ? '/afrodiapertise/images/compte.svg' : x.photo.startsWith('/uploads/') ? base + x.photo : x.photo; };\n  const photos = (fiche) => { if (!fiche) return; photo(fiche); (fiche.commentaires || []).forEach(photo); (fiche.candidats || []).forEach(photo); };\n  // corps : un objet (JSON) ou un FormData (fichier).\n  const demander = async (methode, adresse, corps, jetonNeuf) => {\n    const jeton = jetonNeuf || obtenirJeton(), fichier = corps instanceof FormData;"],
  ["    const retour = await reponse.json().catch(() => null);\n    if (!reponse.ok || !retour?.success) throw new Error(retour?.error || ",
    "    if (reponse.status === 401 && jeton && !jetonNeuf && rafraichir) {\n      const neuf = await rafraichir();\n      if (neuf) return demander(methode, adresse, corps, neuf);\n    }\n    const retour = await reponse.json().catch(() => null);\n    if (!reponse.ok || !retour?.success) throw new Error(retour?.error?.replace(PREFIXES_ERREUR, '') || "],
  ["      [...tout.experts, ...tout.besoins, ...memoire.besoins].forEach((x) => { if (memoire.reactions[x.id] === 'aime') x.aimes -= 1; });",
    "      [...tout.experts, ...tout.besoins, ...memoire.besoins].forEach((x) => { if (memoire.reactions[x.id] === 'aime') x.aimes -= 1; });\n      [...tout.experts, ...tout.besoins, ...memoire.besoins, memoire.expert, ...(memoire.aVerifier || []).map((v) => v.fiche)].forEach(photos);\n      try { Object.assign(memoire.pont, JSON.parse(localStorage.getItem(CLE_PONT)) || {}); } catch { /* mémoire bloquée : le pont par défaut */ }"],
  ['    garder() {}, effacer() {},',
    '    garder(memoire) { try { localStorage.setItem(CLE_PONT, JSON.stringify(memoire.pont)); } catch { /* on continue sans garder */ } },\n    effacer() {},'],
])

// 3. La page reçoit de quoi renouveler le jeton.
raccorder('Afrodiapertise.vue', [
  ["    jeton: { type: String, default: '' },", "    jeton: { type: String, default: '' },\n    // Renouvelle le jeton d'accès ; rend le nouveau, ou une chaîne vide.\n    rafraichir: { type: Function, default: null },"],
  ['creerServices(this.mode, this.api, () => this.jeton)', 'creerServices(this.mode, this.api, () => this.jeton, () => this.rafraichir?.())'],
])

// 4. Une mission sans note (la structure n'a pas noté l'expert) ne compte pas
//    dans la moyenne et ne montre pas d'étoile : la maquette supposait une note
//    partout, et faisait « NaN ».
raccorder('Afrodiapertise.vue', [
  ['noteDe(e) { const n = (e.missions || []).map((m) => m.note);', 'noteDe(e) { const n = (e.missions || []).map((m) => m.note).filter((x) => typeof x === \'number\');'],
  ['<em><icone nom="etoile"></icone>{{ nombre(m.note) }}</em>', '<em v-if="typeof m.note === \'number\'"><icone nom="etoile"></icone>{{ nombre(m.note) }}</em>'],
])

// 5. Un candidat sans fiche d'expert publiée n'a pas de page dans Afrodiapertise :
//    son nom mène à sa fiche de membre (`profil`, servi par le serveur).
raccorder('Afrodiapertise.vue', [
  ['<a :href="lien(\'expert/\' + e.id)" @click.prevent="aller(\'expert/\' + e.id)">{{ e.nom }}</a><button type="button" class="bouton contour" @click="retenir(b, e)">',
    '<a :href="e.profil || lien(\'expert/\' + e.id)" @click.prevent="e.profil ? $emit(\'naviguer\', e.profil) : aller(\'expert/\' + e.id)">{{ e.nom }}</a><button type="button" class="bouton contour" @click="retenir(b, e)">'],
])

console.log('Afrodiapertise installé dans app/afrodiapertise et public/afrodiapertise.')
