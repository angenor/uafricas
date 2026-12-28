// Installe dans le site la version Nuxt d'Ideaforces livrée par l'équipe design
// (avec l'Observatoire de l'intégration africaine, `Bouillons/ideaforces-v3`).
//
// Usage, depuis uafricas_frontend, après `node nuxt/generer.mjs` dans la maquette :
//   node scripts/ideaforces-integrer.mjs <dossier ideaforces-v3 de la maquette>/nuxt/sortie
//
// On ne retouche jamais les fichiers copiés à la main : les raccords propres à
// la plateforme sont appliqués ICI, et le script échoue si l'un d'eux ne trouve
// plus son point d'ancrage (la maquette a changé, il faut relire le raccord).
//
//   components/ideaforces/  →  app/ideaforces/     (hors de l'auto-import Nuxt)
//   public/ideaforces/      →  public/ideaforces/  (images, photos créditées)
//   pages/                  →  ignoré : app/pages/universite/gouvernance/ideaforces/
//                              [...chemin].vue est écrite pour la plateforme.
//
// Il écrit aussi `uafricas_backend/src/constants/ideaforces.json` : les listes
// (thèmes, défis, pays, dimensions…) que le serveur contrôle. Une seule source,
// la maquette : rien à recopier à la main.
import { cpSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { join, resolve } from 'node:path'
import { pathToFileURL } from 'node:url'
import { DEFIS, THEME } from './ideaforces-mentalites.mjs'

const sortie = process.argv[2] && resolve(process.argv[2])
if (!sortie || !existsSync(join(sortie, 'components/ideaforces/Ideaforces.vue'))) {
  console.error('Donnez le dossier nuxt/sortie de la maquette Ideaforces.')
  process.exit(1)
}
const racine = resolve(import.meta.dirname, '..')
const composants = join(racine, 'app/ideaforces')
const publics = join(racine, 'public/ideaforces')

// On vide le dossier au lieu de le supprimer : Windows refuse de supprimer un
// dossier ouvert dans un terminal ou un éditeur.
for (const [de, vers] of [[join(sortie, 'components/ideaforces'), composants], [join(sortie, 'public/ideaforces'), publics]]) {
  mkdirSync(vers, { recursive: true })
  for (const nom of readdirSync(vers)) rmSync(join(vers, nom), { recursive: true, force: true })
  cpSync(de, vers, { recursive: true })
}
// Young Serif et Source Sans 3 sont déjà servies par le site.
rmSync(join(publics, 'polices'), { recursive: true, force: true })

// ── Les listes contrôlées par le serveur ─────────────────────────────────────
const lire = nom => import(pathToFileURL(join(sortie, 'components/ideaforces', nom)))
const [ref, { SUJETS_PAR_THEME }, { PAYS_AFRIQUE }, forces, { PRATIQUES }] = await Promise.all(
  ['reference.js', 'sujets.js', 'carte.js', 'forces.js', 'pratiques.js'].map(lire))
// Le thème ajouté par AfricanS se range après « Culture » (cf. ideaforces-mentalites.mjs).
if (ref.THEMES.some(t => t.id === THEME.id)) throw new Error(`La maquette porte désormais le thème « ${THEME.id} » : retirer l’ajout.`)
const rangTheme = ref.THEMES.findIndex(t => t.id === 'culture') + 1
if (!rangTheme) throw new Error('Le thème « culture » a disparu.')
const themes = ref.THEMES.toSpliced(rangTheme, 0, THEME)
const defis = { ...SUJETS_PAR_THEME, [THEME.id]: DEFIS }
{
  const titres = Object.values(defis).flat().map(([titre]) => titre)
  const double = titres.find((t, i) => titres.indexOf(t) !== i)
  if (double) throw new Error(`Deux défis portent le même titre : ${double}`)
}
const region = nom => ref.REGIONS.findIndex(r => r.pays.includes(nom))
const listes = {
  themes: themes.map(t => ({ id: t.id, nom: t.complet || t.nom })),
  defis: Object.entries(defis).flatMap(([theme, l]) => l.map(([titre]) => ({ titre, theme }))),
  pays: PAYS_AFRIQUE.map(p => ({ code: p.code.toUpperCase(), nom: p.nom, region: region(p.nom) })),
  regions: ref.REGIONS.map(r => r.nom),
  larges: ['Toute l’Afrique', ...ref.REGIONS.map(r => r.nom), 'Afrodescendants et diasporas'],
  ailleurs: [...ref.TERRITOIRES_AFRIQUE, ...ref.ZONES_HORS_AFRIQUE.flatMap(z => z.pays)],
  types: ref.TYPES_AUTEUR.map(t => ({ id: t.id, nom: t.nom, institution: !!t.institution })),
  beneficiaires: forces.BENEFICIAIRES,
  couts: forces.COUTS,
  forces: forces.FORCES.map(f => ({ id: f.id, nom: f.nom })),
  pratiques: Object.fromEntries(Object.entries(PRATIQUES).map(([id, p]) => [id, p.titre])),
  outils: ref.OUTILS.map(o => o.nom),
  dimensions: ref.INDICES.flatMap(i => i.dimensions.map(d => d.id)),
  barometre: ref.GROUPES_BAROMETRE.map(g => ref.OBSERVATOIRE.barometre.filter(b => b.groupe === g.id).map(b => b.id)),
  etudes: ['L’état de l’intégration africaine', ...ref.OBSERVATOIRE.etudes.map(e => e.titre)],
}
const vue = readFileSync(join(composants, 'Ideaforces.vue'), 'utf8')
for (const p of listes.pays) if (p.region < 0) throw new Error(`${p.nom} : sans région.`)
for (const t of listes.larges) if (!vue.includes(t) && !ref.REGIONS.some(r => r.nom === t)) throw new Error(`Grande échelle inconnue de la page : ${t}`)
if (!vue.includes(`RAPPORT: '${listes.etudes[0]}'`)) throw new Error('Le titre du rapport annuel a changé.')
writeFileSync(resolve(racine, '../uafricas_backend/src/constants/ideaforces.json'), JSON.stringify(listes, null, 1) + '\n')

// ── Les raccords ─────────────────────────────────────────────────────────────
/** Remplace une fois (ou `fois`), ou échoue : un raccord qui ne s'applique plus doit se voir. */
function raccorder(fichier, remplacements) {
  const chemin = join(composants, fichier)
  let texte = readFileSync(chemin, 'utf8').replace(/\r\n/g, '\n')
  for (const [avant, apres, fois = 1] of remplacements) {
    const n = texte.split(avant).length - 1
    if (n !== fois) throw new Error(`${fichier} : « ${avant.slice(0, 60)}… » trouvé ${n} fois au lieu de ${fois}.`)
    texte = texte.replaceAll(avant, () => apres)
  }
  writeFileSync(chemin, texte)
}

// 0. Le thème ajouté par AfricanS : tuile, défis, icônes, pratique montrée en exemple.
{
  const { DESSINS_DEFIS } = await lire('icones-defis.js')
  for (const [titre,,, icone] of DEFIS) if (!DESSINS_DEFIS[icone]) throw new Error(`${titre} : icône « ${icone} » inconnue.`)
  raccorder('reference.js', [["  { id: 'autres', famille:", `  ${JSON.stringify(THEME)},\n  { id: 'autres', famille:`]])
  raccorder('sujets.js', [['\nexport { SUJETS_PAR_THEME };', `\n// Ajouté par scripts/ideaforces-mentalites.mjs.\nSUJETS_PAR_THEME.${THEME.id} = ${JSON.stringify(DEFIS.map(d => d.slice(0, 3)), null, 2)};\n\nexport { SUJETS_PAR_THEME };`]])
  raccorder('icones-defis.js', [['\nexport { DESSINS_DEFIS, ICONES_DEFIS };', `\nObject.assign(ICONES_DEFIS, ${JSON.stringify(Object.fromEntries(DEFIS.map(([titre,,, icone]) => [titre, icone])), null, 1)});\n\nexport { DESSINS_DEFIS, ICONES_DEFIS };`]])
  raccorder('pratiques.js', [['const PRATIQUES_THEMES = {', `const PRATIQUES_THEMES = {"${THEME.id}": ["songhai"], `]])
}

// 1. Les autres applications, à leurs adresses sur le site.
raccorder('drapeaux.js', [['export { COLONNES_DRAPEAUX,', 'export { COLONNES_DRAPEAUX, LIGNES_DRAPEAUX,']])
raccorder('reference.js', [
  ["const SITE = 'https://www.africans-world.org';", "const SITE = '';"],
  ["  diapertise: SITE + '/experts',", "  diapertise: SITE + '/afrodiapertise',"],
  ["  africalive: SITE + '/evenements/liste',", "  africalive: SITE + '/evenements',"],
])

// 2. Les polices sont celles du site.
{
  const chemin = join(composants, 'style.css')
  const css = readFileSync(chemin, 'utf8')
  const sans = css.replace(/^@font-face .*\r?\n/gm, '')
  if (sans.includes('/ideaforces/polices/') || sans === css) throw new Error('style.css : les polices ont changé de forme.')
  writeFileSync(chemin, sans)
}

// 3. Le serveur. Le jeton d'accès dure 15 minutes : sur un 401, on le renouvelle
//    une fois et on rejoue l'appel. Les erreurs arrivent préfixées
//    (« Validation: ») : la page les affiche telles quelles, on retire le
//    préfixe. Les photos (/uploads/…) se lisent sur l'adresse de l'API. Les
//    idées du membre arrivent par /moi ET dans la liste publique : on les
//    retire de la seconde, et sa voix est retirée des deux.
raccorder('services.js', [
  ["import { EXEMPLES_IDEES,", "const PREFIXES_ERREUR = /^(Validation|Upload|Non trouve|Non autorise|Acces interdit|Conflit|Limite atteinte|Erreur base de donnees): /;\n\nimport { EXEMPLES_IDEES,"],
  ['function creerServices(mode, adresseApi, obtenirJeton) {', 'function creerServices(mode, adresseApi, obtenirJeton, rafraichir) {'],
  ["servicesApi(adresseApi, obtenirJeton) : servicesDemo()", "servicesApi(adresseApi, obtenirJeton, rafraichir) : servicesDemo()"],
  ["function servicesApi(adresseApi, obtenirJeton) {\n  const appeler = async (methode, chemin, corps) => {\n    const jeton = obtenirJeton();",
    "function servicesApi(adresseApi, obtenirJeton, rafraichir) {\n  const origine = adresseApi.replace(/\\/api$/, '');\n  const absolue = (adresse) => (adresse && adresse.startsWith('/uploads/') ? origine + adresse : adresse || '');\n  const appeler = async (methode, chemin, corps, jetonNeuf) => {\n    const jeton = jetonNeuf || obtenirJeton();"],
  ["    const retour = await reponse.json().catch(() => null);",
    "    if (reponse.status === 401 && jeton && !jetonNeuf && rafraichir) {\n      const neuf = await rafraichir();\n      if (neuf) return appeler(methode, chemin, corps, neuf);\n    }\n    const retour = await reponse.json().catch(() => null);"],
  ["typeof retour?.error === 'string' && retour.error ||", "typeof retour?.error === 'string' && retour.error.replace(PREFIXES_ERREUR, '') ||"],
  ["(liste || []).map((e) => ({ ...e, date: Date.parse(e.date) }));", "(liste || []).map((e) => ({ ...e, date: Date.parse(e.date), ...(e.image ? { image: absolue(e.image) } : {}) }));"],
  ["      const { comite = null, indices", "      const honneur = (g) => ({ ...g, podium: (g?.podium || []).map((p) => ({ ...p, photo: absolue(p.photo) })) });\n      const { comite: membres = null, indices"],
  ["      const memoire = { ...memoireVide(), ...moi, idees: dater(moi.idees),",
    "      const comite = membres && membres.map((m) => ({ ...m, photo: absolue(m.photo) }));\n      if (contenu.gagnants) contenu.gagnants = { concours: honneur(contenu.gagnants.concours), consultation: honneur(contenu.gagnants.consultation) };\n      const memoire = { ...memoireVide(), ...moi, idees: dater(moi.idees),"],
  ["      const idees = dater(contenu.idees).map(", "      const sansMaVoix = (liste) => sansMoi(liste, { soutiens: 'soutient' }, memoire).map((i) => ({ ...i, aime: (i.aime || 0) - ((memoire.animaux[i.id] || 'pasaime') !== 'pasaime' ? 1 : 0) }));\n      memoire.idees = sansMaVoix(memoire.idees);\n      const miennes = new Set(memoire.idees.map((i) => i.id));\n      const idees = dater(contenu.idees).filter((i) => !miennes.has(i.id)).map("],
  ["          idees: sansMoi(idees, { soutiens: 'soutient' }, memoire).map((i) => ({ ...i, aime: (i.aime || 0) - ((memoire.animaux[i.id] || 'pasaime') !== 'pasaime' ? 1 : 0) })),", '          idees: sansMaVoix(idees),'],
])

// 4. La page.
raccorder('Ideaforces.vue', [
  // Le titre du document passe par `useHead` de la page Nuxt ; la connexion et
  // les adresses du site, par le routeur.
  ["  emits: ['naviguer', 'connexion'],", "  emits: ['naviguer', 'connexion', 'titre'],"],
  ["handler(t) { document.title = t; }", "handler(t) { this.$emit('titre', t); }"],
  ["location.href = LIENS.novagouv;", "this.$emit('naviguer', LIENS.novagouv);"],
  ["    jeton: { type: String, default: '' },",
    "    jeton: { type: String, default: '' },\n    // Renouvelle le jeton d'accès (rend le nouveau, ou une chaîne vide).\n    rafraichir: { type: Function, default: null },\n    // Vrai : le formulaire s'ouvre d'emblée (lien « Proposer une idée » du site).\n    ouvrirFormulaire: { type: Boolean, default: false },"],
  ["creerServices(this.mode, this.api, () => this.jeton);", "creerServices(this.mode, this.api, () => this.jeton, () => this.rafraichir?.());"],
  ["    jeton() { this.charger(); },", "    jeton() { this.charger(); },\n    pret(oui) { if (oui && this.ouvrirFormulaire) this.proposer(); },\n    ouvrirFormulaire(oui) { if (oui && this.pret) this.proposer(); },"],
  // La synthèse d'une idée est publique, et non gardée dans ce navigateur.
  ["synthese: syntheses[i.id] || '',", "synthese: syntheses[i.id] || i.synthese || '',"],
  // Le serveur donne les défis citoyens, ceux du membre compris.
  ["      const miens = idees.filter(", "      const miens = this.mode === 'api' ? [] : idees.filter("],
  // Une région où personne n'a voté n'a pas « 0 % d'avis favorables ».
  ['filter((r) => r.regions).map((r) =>', 'filter((r) => r.regions?.[region]?.[0]).map((r) =>'],
  // Le générateur de la maquette n'exporte que la première constante d'une ligne.
  ['import { COLONNES_DRAPEAUX, DRAPEAUX }', 'import { COLONNES_DRAPEAUX, LIGNES_DRAPEAUX, DRAPEAUX }'],
  // Un commentaire se signale par son identifiant.
  ["signaler({ titre: c.texte })", "signaler({ id: c.id, titre: c.texte })", 2],
  // L'agent ne se montre que si le serveur l'a ; la personne sait où va son texte.
  ['v-if="AGENT_ACTIF && !agent.pret && !formulaire.corrige" class="agent"', 'v-if="agentOuvert && !agent.pret && !formulaire.corrige" class="agent"'],
  ['v-if="AGENT_ACTIF && !agent.pret && !formulaire.corrige" class="ou-seul"', 'v-if="agentOuvert && !agent.pret && !formulaire.corrige" class="ou-seul"'],
  ['<label><b>Racontez. L’agent remplit la fiche.</b>', '<label><b>Racontez. L’agent remplit la fiche.</b><small>Votre texte passe par un service d’intelligence artificielle.</small>'],
  ["    // L'institution confirmée, si elle correspond", "    agentOuvert() { return AGENT_ACTIF && (this.mode === 'demo' || !!this.contenu.agent); },\n    // L'institution confirmée, si elle correspond"],
])

console.log(`Ideaforces installé dans app/ideaforces (${listes.defis.length} défis, ${listes.themes.length} thèmes, ${listes.pays.length} pays).`)
