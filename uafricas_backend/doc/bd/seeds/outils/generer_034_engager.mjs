#!/usr/bin/env node
/**
 * Génère `seeds/034_engager_fil.sql` depuis `engager_dossier.json`, relevé
 * paragraphe par paragraphe du dossier « Engager sur le fil d'actualités »
 * (27/12/2026). Les textes viennent du dossier ; ce script ajoute la page où
 * mène chaque bouton, où « Vérifier » cherche, et les chiffres du jour.
 *
 *   node doc/bd/seeds/outils/generer_034_engager.mjs      (depuis uafricas_backend)
 *
 * Il s'arrête si un bouton n'a pas d'adresse, si un jour du calendrier ne
 * retrouve pas sa question, ou si un compte attendu manque.
 */
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const ICI = dirname(fileURLToPath(import.meta.url))
const APP = join(ICI, '../../../../../uafricas_frontend/app')
const dossier = JSON.parse(readFileSync(join(ICI, 'engager_dossier.json'), 'utf8'))
const arreter = (m) => { console.error(`Arrêt : ${m}`); process.exit(1) }

// ── Applications, pages des boutons ────────────────────────────────────────

const FACT = '/universite/gouvernance/factcheck'
const IDEE = '/universite/gouvernance/ideaforces'
const GOOD = '/universite/gouvernance/goodways'
const EV = '/evenements/liste'
const HUM = '/bibliotheque/humaine'
const LIV = '/bibliotheque/numerique'

/** id du menu, phrase et bouton de l'illustration, page par défaut, boutons qui mènent ailleurs. */
const APPS = {
  'AfroLang': ['afrolang', 'Un mot de votre mère peut traverser le monde.', 'Entendre une langue', '/afrolang#/langues', {
    'Reprendre, un mot à la fois': '/afrolang#/dictionnaire', 'Lui apprendre un mot': '/afrolang#/dictionnaire', 'Garder une voix': '/afrolang#/transmettre',
    'Voir le lexique': '/afrolang/lexique', 'Chercher ce mot': '/afrolang/lexique', 'Écouter ou prêter ma voix': '/afrolang#/transmettre', 'Trouver mes cousins': '/afrolang#/alliances' }],
  'Codimoi': ['codimoi', 'Ce que les anciens savaient dire en une phrase.', 'Garder un proverbe', '/codi-moi', {
    'Ouvrir le coffre familial': '/codi-moi/coffre', 'Écrire la première page': '/codi-moi/temps', 'Chercher mon proverbe': '/codi-moi/bibliotheque',
    'Voir par pays': '/codi-moi/bibliotheque', 'Comparer': '/codi-moi/bibliotheque' }],
  'Afroculture': ['afroculture', 'La fête a une adresse près de chez vous.', 'Voir les centres', '/centres', {}],
  'Rootstree': ['rootstree', 'Trois prénoms, et l’arbre commence.', 'Planter mon arbre', '/arbre-genealogique', {}],
  'Afroconnect': ['africonnect', 'Quelqu’un vous cherche peut-être ce soir.', 'Retrouver un proche', '/retrouve-amis/nouveau', {
    'Laisser une trace': '/retrouve-amis/mon-profil', 'Regarder les avis': '/retrouve-amis', 'Chercher mon école': '/retrouve-amis', 'Lire les avis': '/retrouve-amis' }],
  'Afripulse': ['afripulse', 'Votre prochain voyage est en Afrique.', 'Choisir un pays', '/afripulse/partir', {
    'Composer trois jours': '/afripulse/composer', 'Composer un voyage': '/afripulse/composer', 'Faire connaître une activité': '/afripulse/contribuer',
    'Donner mon avis': '/afripulse/contribuer', 'Ajouter ce lieu': '/afripulse/contribuer', 'Suivre une route de la mémoire': '/afripulse/racines',
    'Voir les lieux de mémoire': '/afripulse/racines', 'Suivre les routes': '/afripulse/racines', 'Ouvrir l’agenda': '/afripulse/agenda' }],
  'AfroZmarket': ['afrozmarket', 'Ce que votre voisin produit, vous le cherchez.', 'Voir les filières', '/marche-africain', {
    'Chercher plus près': '/marche-africain/annonces', 'Donner ou troquer': '/marche-africain/annonces?publier=1', 'Voir qui achète': '/marche-africain/guichet',
    'Trouver un vendeur': '/marche-africain/annonces', 'Publier une annonce': '/marche-africain/annonces?publier=1', 'L’aider à vendre': '/marche-africain/annonces?publier=1',
    'Dire ce que je cherche': '/marche-africain/annonces?publier=1', 'Chercher un acheteur': '/marche-africain/guichet', 'Chercher un produit': '/marche-africain/annonces' }],
  'Afrodiapertise': ['diapertise', 'Quatre semaines peuvent changer un hôpital.', 'Offrir mon savoir', '/afrodiapertise/offrir', {
    'Faire un premier pas': '/afrodiapertise/experts', 'Trouver un expert': '/afrodiapertise/experts', 'Voir les experts': '/afrodiapertise/experts',
    'Voir les congés sabbatiques': '/afrodiapertise/conges', 'Voir les besoins': '/afrodiapertise/travail', 'Construire mon pont': '/afrodiapertise/pont', 'Chercher mon métier': '/afrodiapertise/expertises' }],
  'Afrofactcheck': ['factcheck', 'Vrai ou faux ? Regardez de plus près.', 'Vérifier', `${FACT}?vue=liste`, {
    'Jouer en famille': `${FACT}?vue=duel`, 'Jouer dix questions': `${FACT}?vue=jeu&jeu=perles`, 'Me tester': `${FACT}?vue=jeu&jeu=perles`, 'Voir mon pays': `${FACT}?vue=pays` }],
  'Ideaforces': ['ideaforces', 'Une phrase suffit pour planter une idée.', 'Proposer', `${IDEE}?proposer=1`, {
    'Choisir un défi': `${IDEE}/sujets`, 'Chercher le défi': `${IDEE}/sujets`, 'Lire les idées': `${IDEE}/idees`, 'Voir la carte': `${IDEE}/carte` }],
  'Goodways': ['goodways', 'Ce qui marche ici peut servir ailleurs.', 'Raconter un geste', `${GOOD}?vue=raconter`, {
    'Vérifier': `${GOOD}?vue=carte`, 'Lire l’exemple de Djenné': `${GOOD}?pratique=djenne`, 'Comparer les impacts': `${GOOD}?vue=liste` }],
  'Africalive': ['africalive', 'Ici, les applications prennent vie.', 'Voir les directs', EV, {
    'Proposer un direct': `${EV}?proposer=1`, 'Venir en parler': `${EV}?proposer=1`, 'Annoncer mon événement': `${EV}?proposer=1`, 'Proposer une fête': `${EV}?proposer=1`, 'L’annoncer': `${EV}?proposer=1`,
    'Trouver mon sujet': '/evenements/themes', 'Choisir un sujet': '/evenements/themes', 'Chercher mon thème': '/evenements/themes', 'Montrer ma solution': '/evenements/videos?publier=1', 'Voir les vidéos': '/evenements/videos' }],
  'Humantech': ['humantech', 'Ce soir, un ancien raconte.', 'Poser ma question', `${HUM}/rencontrer`, {
    'Lui trouver un auditeur': `${HUM}/transmettre`, 'Inscrire un aîné': `${HUM}/transmettre`, 'Transmettre mon métier': `${HUM}/transmettre`, 'Devenir bibliothèque vivante': `${HUM}/transmettre`,
    'Raconter ce que j’ai vécu': `${HUM}/enregistrer`, 'Chercher ce métier': `${HUM}/annuaire`, 'Voir la carte': `${HUM}/annuaire` }],
  'Librafrica': ['librafrica', 'Étude, recherche, mémoire, thèse : donnez-y accès.', 'Partager mon travail', LIV, {
    'Partager mon travail': `${LIV}?deposer=1`, 'Donner accès à mon travail': `${LIV}?deposer=1`, 'Le rendre utile': `${LIV}?deposer=1`, 'Rapprocher mon étude': `${LIV}?deposer=1`, 'Déposer mon texte': `${LIV}?deposer=1` }],
  'Muniversa': ['muniversa', 'Se former, gratuitement, à tout âge.', 'Voir les formations', '/universite/formations', {
    'Voir les facultés': '/universite/facultes', 'Voir les {facultes} facultés': '/universite/facultes', 'Chercher mon domaine': '/universite/facultes' }],
  'Africans International': ['africans_international', 'Inventé ici. Faites-le savoir partout.', 'Faire connaître', '/africantives?publier=1', {
    'Voir les innovations': '/africantives', 'Trouver un partenaire': '/africantives', 'Vérifier': '/africantives', 'Chercher par thème': '/africantives', 'Lire les 10 projets': '/africanphonie' }],
  'Vidafrica': ['vidafrica', 'Chantez-la, et comprenez-la enfin.', 'Voir une vidéo', '/vidafrica', {
    'La faire entendre': '/vidafrica?proposer=1', 'Proposer une chanson': '/vidafrica?proposer=1', 'Proposer une vidéo': '/vidafrica?proposer=1', 'Partager ce son': '/vidafrica?proposer=1', 'Partager cette chanson': '/vidafrica?proposer=1' }],
}

/** « Vérifier » : où chercher, dans l'ordre du dossier. `null` = on répond d'un bouton, puis on va voir. */
const RECHERCHES = {
  'AfroLang': ['langue', null, 'langue_danger', 'peuple'],
  'Codimoi': ['proverbe', 'codimoi_pays', null],
  'Afroculture': ['centre', null, null],
  'Rootstree': [null, null, null],
  'Afroconnect': [null, 'ecole', null],
  'Afripulse': ['lieu', null, 'fete', 'memoire'],
  'AfroZmarket': ['production', 'acheteur', 'annonce'],
  'Afrodiapertise': ['expertise', 'expert_ville', null],
  'Afrofactcheck': ['factcheck', 'factcheck_pays', null],
  'Ideaforces': ['defi', 'idee', 'idee_pays'],
  'Goodways': ['goodways_pays', null, null],
  'Africalive': ['theme', 'video_africalive', null],
  'Humantech': ['sujet_humantech', 'humantech_pays', null],
  'Librafrica': ['livre', 'livre', 'livre'],
  'Muniversa': ['faculte_pays', 'faculte', 'formation'],
  'Africans International': ['initiative_pays', 'initiative', null],
  'Vidafrica': ['video_langue', 'video', null],
}

/** « Quelle question après quelle image ? » : un bout du texte de la question. */
const IMAGES = {
  'Vendez-vous quelque chose qui plairait': ['marche'],
  'prénom de vos quatre grands-parents': ['famille'],
  'Connaissez-vous un ancien dont les histoires': ['aine'],
  'Votre enfant parle-t-il votre langue maternelle': ['ecole'],
  'Sauriez-vous où l’emmener': ['plat'],
  'un lieu magnifique que personne': ['monument'],
  'un objet que vous souhaitez conserver': ['objet'],
  'un objet historique à faire connaître': ['village'],
  'déjà vu danser une danse': ['danse'],
  'classe d’école primaire': ['groupe'],
  'Avez-vous perdu un ami': ['depart'],
  'un métier que peu de jeunes': ['artisan'],
  'fait la queue une journée entière': ['rue'],
  'qui fait du bien sans que personne': ['entraide'],
  'partagé une information sur l’Afrique avant': ['choc'],
  'un rapport qui dort dans un tiroir': ['livre'],
  'Votre diplôme vous sert-il': ['diplome'],
  'réparé, bricolé ou inventé': ['invention'],
  'dont vous ne comprenez pas les paroles': ['chanson'],
  'Votre métier pourrait-il servir': ['chantier'],
  'que les gens vous demandent toujours de montrer': ['tuto'],
}

// ── Chiffres : lus en base, jamais en dur ──────────────────────────────────

const COMPTES = [
  [/81 langues/g, '{langues_danger} langues'], [/75 alliances/g, '{alliances} alliances'], [/420 défis/g, '{defis} défis'],
  [/408 expertises/g, '{expertises} expertises'], [/les 101 sujets/g, 'les {sujets_afro} sujets'], [/118 thèmes/g, '{themes} thèmes'],
  [/252 sujets/g, '{sujets_humantech} sujets'], [/14 facultés/g, '{facultes} facultés'], [/22 lieux de mémoire/g, '{lieux_memoire} lieux de mémoire'],
  [/produit dans 5 pays et acheté par 41/g, 'produit dans {the_producteurs} pays et acheté par {the_acheteurs}'],
  // « Quatre villes » vieillirait au cinquième centre.
  [/Quatre villes ont le leur\./g, '{centres} villes ont le leur.'], [/Quatre villes ont leur centre\. Laquelle sera la cinquième \?/g, '{centres} villes ont leur centre. Laquelle sera la prochaine ?'],
  // Nom de la plateforme (décision du 21/12/2026).
  [/Africans World/g, 'AfricanS'],
]
/** Chiffres du dossier, puis espaces insécables de la typographie française. */
const texte = (t) => {
  let r = t.trim()
  for (const [de, vers] of COMPTES) r = r.replace(de, vers)
  return r.replace(/ ([?!:;»])/g, '\u00A0$1').replace(/« /g, '«\u00A0')
}
const nu = (t) => t.replace(/\u00A0/g, ' ').trim()

// ── Lecture du dossier ─────────────────────────────────────────────────────

const VERSIONS = {
  'Pour les trois profils': ['pour_tous'], 'Continent': ['continent'], 'Diaspora': ['diaspora'], 'Afrodescendant': ['afrodescendant'],
  'Afrodescendant, question propre': ['afrodescendant'], 'Continent et diaspora': ['continent', 'diaspora'],
  'Diaspora et afrodescendant': ['diaspora', 'afrodescendant'], 'Continent et afrodescendant': ['continent', 'afrodescendant'],
}
const couper = (s) => { const i = s.indexOf(' : '); return i < 0 ? arreter(`« : » absent dans ${s}`) : [s.slice(0, i), s.slice(i + 3)] }

const questions = []
/** Texte d'origine → question, pour le calendrier. */
const parTexte = new Map()
const compteur = {}
function ajouter(app, format, q, origines) {
  const [id, , , defaut, pages] = APPS[app]
  const n = (compteur[`${id}-${format}`] = (compteur[`${id}-${format}`] ?? 0) + 1)
  const bouton = q.bouton ?? APPS[app][2]
  q = { cle: `${id}-${format}-${String(n).padStart(2, '0')}`, application: id, format, reponses: [], sujets: [], forte: false, ...q, bouton: texte(bouton) }
  q.lien = pages[nu(q.bouton)] ?? defaut
  questions.push(q)
  for (const o of origines) parTexte.set(`${app}|${format}|${o}`, q)
}

for (const app of Object.keys(APPS)) ajouter(app, 'illustrer', { pour_tous: texte(APPS[app][1]) }, [])
for (const l of dossier) {
  if (!APPS[l.app] || !l.sec) continue
  if (l.ligne && ['Les questions qui touchent juste', 'Autres invitations', 'Vérifier'].includes(l.sec)) {
    if (l.ligne[0][0].startsWith('Question, selon')) continue
    const verifier = l.sec === 'Vérifier'
    const q = { forte: l.sec === 'Les questions qui touchent juste', bouton: l.ligne[2][0] }
    const origines = []
    for (const v of l.ligne[0]) {
      const [qui, t] = couper(v)
      for (const champ of VERSIONS[qui] ?? arreter(`profil inconnu : ${qui}`)) q[champ] = texte(t)
      origines.push(t)
    }
    q.reponses = l.ligne[1].map((r) => { const [choix, mot] = couper(r); return { choix: texte(choix), mot: texte(mot) } })
    if (verifier) q.recherche = RECHERCHES[l.app][compteur[`${APPS[l.app][0]}-verifier`] ?? 0]
    else for (const [bout, sujets] of Object.entries(IMAGES)) if (origines.some((o) => o.includes(bout) || o.toLowerCase().includes(bout.toLowerCase()))) q.sujets = sujets
    ajouter(l.app, verifier ? 'verifier' : 'inviter', q, origines)
  }
  else if (l.texte && l.sec === 'Voter') {
    const [question, choix] = l.texte.split(/\s{2,}/)
    if (!choix) arreter(`vote sans choix : ${l.texte}`)
    ajouter(l.app, 'voter', { pour_tous: texte(question), reponses: choix.split(' · ').map((c) => ({ choix: texte(c) })) }, [question])
  }
  else if (l.texte && l.sec === 'Donner un mot') ajouter(l.app, 'mot', { pour_tous: texte(l.texte) }, [l.texte])
  else if (l.texte && l.sec === 'Accroches courtes') ajouter(l.app, 'illustrer', { pour_tous: texte(l.texte) }, [l.texte])
}
for (const bout of Object.keys(IMAGES)) if (!questions.some((q) => [q.pour_tous, q.continent, q.diaspora, q.afrodescendant].some((t) => t && nu(t).toLowerCase().includes(bout.toLowerCase())))) arreter(`image sans question : ${bout}`)

// ── Un mois de fil, et les grands rendez-vous ──────────────────────────────

const FORMATS = { 'Inviter': 'inviter', 'Vérifier': 'verifier', 'Voter': 'voter', 'Illustrer': 'illustrer', 'Donner un mot': 'mot' }
let rang = 0
for (const l of dossier) {
  if (l.app !== 'Un mois de fil, prêt à lancer' || !l.ligne || l.ligne[0][0] === 'Jour') continue
  const [, [app], [format], [contenu]] = l.ligne
  const t = contenu.replace(/^Carte illustrée, avec : /, '')
  const q = parTexte.get(`${app}|${FORMATS[format]}|${t}`) ?? arreter(`jour ${rang + 1} introuvable : ${app}, ${format}, ${t}`)
  q.rang_mois = ++rang
}
if (rang !== 28) arreter(`${rang} jours au lieu de 28`)
const MOIS = ['janvier', 'février', 'mars', 'avril', 'mai', 'juin', 'juillet', 'août', 'septembre', 'octobre', 'novembre', 'décembre']
for (const l of dossier) {
  if (l.app !== 'Les grands rendez-vous de l’année' || !l.ligne || l.ligne[0][0] === 'Date') continue
  const [[date], [nom], [app], [question]] = l.ligne
  const [, jour, mois] = /^(\d+)\S* (\S+)$/.exec(date) ?? arreter(`date : ${date}`)
  ajouter(app, 'mot', { pour_tous: texte(question), journee: `${String(MOIS.indexOf(mois) + 1).padStart(2, '0')}-${jour.padStart(2, '0')}`, journee_nom: texte(nom) }, [])
}

// ── Listes tenues par les pages ────────────────────────────────────────────

const tmp = mkdtempSync(join(tmpdir(), 'engager-'))
const listes = []
try {
  for (const d of ['afrodiapertise', 'humantech', 'afripulse', 'ideaforces', 'afrolang']) cpSync(join(APP, d), join(tmp, d), { recursive: true, filter: (s) => !/\.(vue|png|jpg|webp|svg|css)$/.test(s) })
  writeFileSync(join(tmp, 'package.json'), '{"type":"module"}')
  const lire = (f) => import(pathToFileURL(join(tmp, f)).href)
  const { TOUTES_EXPERTISES } = await lire('afrodiapertise/expertises.js')
  const { GROUPES_SUJETS } = await lire('humantech/sujets.js')
  const { AGENDA } = await lire('afripulse/agenda.js')
  const { MEMOIRE } = await lire('afripulse/memoire.js')
  const { PAYS } = await lire('afripulse/pays.js')
  const { SUJETS_PAR_THEME } = await lire('ideaforces/sujets.js')
  for (const x of TOUTES_EXPERTISES) listes.push(['expertise', x.nom, '/afrodiapertise/expertises'])
  for (const g of GROUPES_SUJETS) for (const s of g.sujets) listes.push(['sujet_humantech', s, `${HUM}/annuaire`])
  for (const f of AGENDA) listes.push(['fete', `${f.nom}, ${f.ville}, ${PAYS[f.pays].nom}`, '/afripulse/agenda'])
  for (const m of MEMOIRE) {
    const nom = m.nom ?? PAYS[m.pays].sites.find((s) => s.id === m.site)?.nom ?? arreter(`lieu de mémoire sans nom : ${JSON.stringify(m)}`)
    listes.push(['memoire', `${nom}, ${PAYS[m.pays].nom}`, '/afripulse/racines'])
  }
  for (const [iso, p] of Object.entries(PAYS)) for (const s of p.sites ?? []) listes.push(['lieu', `${s.nom}, ${[s.ville, p.nom].filter(Boolean).join(', ')}`, `/afripulse/pays/${iso}/sites/${s.id}`])
  for (const s of Object.values(SUJETS_PAR_THEME).flat()) listes.push(['defi', s[0], `${IDEE}/sujets`])
  // `alliances.js` dépend de Vue par `langues.js` : on lit la liste des peuples dans le texte.
  const src = readFileSync(join(APP, 'afrolang/alliances.js'), 'utf8')
  const bloc = (nom) => new Function(`return ${src.slice(src.indexOf('=', src.indexOf(`const ${nom} =`)) + 1).split(/;\r?\n/)[0]}`)()
  const PEUPLES = bloc('PEUPLES'); const ALLIANCES = bloc('ALLIANCES')
  const noms = Array.isArray(PEUPLES) ? PEUPLES.map((p) => (Array.isArray(p) ? p[1] ?? p[0] : p.nom)) : Object.entries(PEUPLES).map(([k, p]) => (Array.isArray(p) ? p[0] : p.nom ?? k))
  for (const n of noms) listes.push(['peuple', n, '/afrolang#/alliances'])
  listes.alliances = ALLIANCES.length
  const themes = JSON.parse(readFileSync(join(APP, 'i18n/locales/fr/themes.json'), 'utf8'))
  const ids = [...readFileSync(join(APP, '../../uafricas_backend/src/constants/themes_africalive.rs'), 'utf8').split('];')[0].matchAll(/^\s+"([a-z_]+)",/gm)].map((m) => m[1])
  const nomTheme = (id) => Object.values(themes).flatMap((v) => (v && typeof v === 'object' ? [v[id]] : [])).find((v) => typeof v === 'string') ?? themes[id] ?? arreter(`thème sans nom : ${id}`)
  for (const id of ids) listes.push(['theme', nomTheme(id), `/evenements/videos?theme=${id}`])
}
finally { rmSync(tmp, { recursive: true, force: true }) }

// ── SQL ────────────────────────────────────────────────────────────────────

const s = (v) => (v == null ? 'NULL' : `'${String(v).replace(/'/g, "''")}'`)
const CHAMPS = ['cle', 'application', 'format', 'pour_tous', 'continent', 'diaspora', 'afrodescendant', 'reponses', 'bouton', 'lien', 'recherche', 'sujets', 'forte', 'rang_mois', 'journee', 'journee_nom']
const ligne = (q) => `(${CHAMPS.map((c) => c === 'reponses' ? `${s(JSON.stringify(q.reponses))}::jsonb` : c === 'sujets' ? `${s(`{${q.sujets.join(',')}}`)}::text[]` : c === 'forte' ? String(q.forte) : c === 'rang_mois' ? q.rang_mois ?? 'NULL' : s(q[c])).join(', ')})`
const uniques = [...new Map(listes.map((l) => [`${l[0]}|${l[1]}`, l])).values()]
const nombre = (f) => questions.filter((q) => q.format === f).length

writeFileSync(join(ICI, '../034_engager_fil.sql'), `-- GÉNÉRÉ par outils/generer_034_engager.mjs depuis outils/engager_dossier.json. Ne pas modifier à la main.
-- « Engager sur le fil » : ${nombre('inviter')} invitations et ${nombre('verifier')} vérifications (chacune jusqu'à trois versions),
-- ${nombre('voter')} votes, ${nombre('mot')} mots à donner (dont ${questions.filter((q) => q.journee).length} grands rendez-vous), ${nombre('illustrer')} cartes illustrées.
-- Suppose la migration 104. Rejouable : une question revue par l'équipe n'est pas réécrite ;
-- \`actif\` n'est jamais touché. Les listes sont remplacées.
BEGIN;
UPDATE social.question_fil SET rang_mois = NULL WHERE modifie_par IS NULL;
INSERT INTO social.question_fil (${CHAMPS.join(', ')}) VALUES
${questions.map(ligne).join(',\n')}
ON CONFLICT (cle) DO UPDATE SET ${CHAMPS.slice(1).map((c) => `${c} = EXCLUDED.${c}`).join(', ')}, updated_at = NOW()
 WHERE question_fil.modifie_par IS NULL;
DELETE FROM social.question_fil_liste;
INSERT INTO social.question_fil_liste (recherche, libelle, lien) VALUES
${uniques.map((l) => `(${l.map(s).join(', ')})`).join(',\n')},
('alliances', ${s(String(listes.alliances))}, '/afrolang#/alliances');
COMMIT;
`)
console.log(Object.fromEntries(['inviter', 'verifier', 'voter', 'mot', 'illustrer'].map((f) => [f, nombre(f)])), 'versions invitées', questions.filter((q) => q.format === 'inviter').reduce((n, q) => n + new Set([q.pour_tous, q.continent, q.diaspora, q.afrodescendant].filter(Boolean)).size, 0), 'à vérifier', questions.filter((q) => q.format === 'verifier').reduce((n, q) => n + new Set([q.pour_tous, q.continent, q.diaspora, q.afrodescendant].filter(Boolean)).size, 0))
console.log('listes', uniques.reduce((o, l) => ({ ...o, [l[0]]: (o[l[0]] ?? 0) + 1 }), {}), 'alliances', listes.alliances)
console.log('chiffres restés en dur :', questions.flatMap((q) => [q.pour_tous, q.continent, q.diaspora, q.afrodescendant].filter((t) => t && /\d/.test(t))))
