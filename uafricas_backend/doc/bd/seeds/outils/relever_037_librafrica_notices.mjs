/**
 * Relève les notices des thèses et mémoires qui parlent d'un pays, et écrit
 * `037_librafrica_notices.sql` (étape 11 de Librafrica).
 *
 *   node seeds/outils/relever_037_librafrica_notices.mjs <theses.jsonl.gz>
 *
 * Le fichier « theses-soutenues.jsonl.gz » vient de data.gouv.fr (jeu « Thèses
 * soutenues en France depuis 1985 »). Ne pas interroger theses.fr pays par
 * pays : le site ferme vite la porte, et ce fichier est fait pour cela.
 *
 * NOTICES SEULEMENT : titre, auteur, année, établissement, lien. Aucun fichier
 * n'est demandé, aucun résumé n'est recopié.
 *
 * Conditions vérifiées le 2026-12-29 :
 *   - theses.fr (ABES) : Licence Ouverte Etalab 2.0, source à citer ;
 *   - HAL et DUMAS (CCSD) : métadonnées en CC0.
 * DICAMES, Papyrus, Archipel, ORBi et AJOL ne sont PAS moissonnés : leurs
 * notices ne se lisent qu'une par une, quand un auteur donne le lien de son
 * propre travail (`services/librafrica_notices.rs`).
 *
 * Le pays se déduit du titre, jamais du résumé ni de la nationalité.
 */
import fs from 'node:fs'
import { createHash } from 'node:crypto'
import { createInterface } from 'node:readline'
import { createGunzip } from 'node:zlib'
import { fileURLToPath } from 'node:url'

const PAR_PAYS = 400
/** Code, mots cherchés, mots qui doivent être dans le titre, et ce qui trompe. */
const PAYS = {
  AO: 'Angola', BF: 'Burkina Faso|Burkina', BI: 'Burundi', BJ: 'Bénin', BW: 'Botswana', CD: 'République démocratique du Congo|RDC|RD Congo|Zaïre|Kinshasa',
  CF: 'Centrafrique|République centrafricaine', CG: 'Congo-Brazzaville|République du Congo|Congo Brazzaville', CI: 'Côte d’Ivoire', CM: 'Cameroun', CV: 'Cap-Vert|Cabo Verde',
  DJ: 'Djibouti', DZ: 'Algérie', EG: 'Égypte', ER: 'Érythrée', ET: 'Éthiopie', GA: 'Gabon', GH: 'Ghana', GM: 'Gambie', GN: 'République de Guinée|Guinée Conakry|Guinée',
  GQ: 'Guinée équatoriale', GW: 'Guinée-Bissau|Guinée Bissau', KE: 'Kenya', KM: 'Comores', LR: 'Liberia|Libéria', LS: 'Lesotho', LY: 'Libye', MA: 'Maroc', MG: 'Madagascar',
  ML: 'Mali', MR: 'Mauritanie', MU: 'île Maurice', MW: 'Malawi', MZ: 'Mozambique', NA: 'Namibie', NE: 'Niger', NG: 'Nigeria|Nigéria', RW: 'Rwanda', SC: 'Seychelles',
  SD: 'Soudan', SL: 'Sierra Leone', SN: 'Sénégal', SO: 'Somalie', SS: 'Soudan du Sud|Sud-Soudan', ST: 'São Tomé|Sao Tomé', SZ: 'Eswatini|Swaziland', TD: 'Tchad', TG: 'Togo',
  TN: 'Tunisie', TZ: 'Tanzanie', UG: 'Ouganda', ZA: 'Afrique du Sud', ZM: 'Zambie', ZW: 'Zimbabwe',
  HT: 'Haïti', GP: 'Guadeloupe', MQ: 'Martinique', GF: 'Guyane', RE: 'La Réunion|île de la Réunion',
}
const TROMPE = {
  AO: /capoeira angola/g,
  GN: /golfe de guin|nouvelle[- ]guin|guinee equatoriale|guinee[- ]bissau|guinee portugaise|guinee espagnole/g,
  NE: /(delta|fleuve|bassin|boucle|vallee|riviere)( interieur| central| moyen| superieur)? du (moyen |haut |fleuve )?niger/g,
  SD: /soudan (du sud|francais|occidental)|sud[- ]soudan/g, EG: /egypte (antique|ancienne|pharaonique|ptolemaique|romaine|greco-romaine|byzantine)|ancienne egypte/g,
  GF: /guyane (britannique|hollandaise)/g, RE: /la reunion (de|des|du|d'|publique)/g, TD: /lac tchad/g, CD: /congo[- ]brazzaville/g,
}
const net = s => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().replace(/[’‘`]/g, '\'').replace(/\s+/g, ' ').trim()
const parle = (code, titre) => {
  let x = net(titre)
  if (TROMPE[code]) x = x.replace(TROMPE[code], ' ')
  return PAYS[code].split('|').some(m => new RegExp(`(^|[^a-z])${net(m).replace(/[-/]/g, '[- ]')}($|[^a-z])`).test(x))
}
/** Une demande à la fois, puis une pause. Les réponses sont gardées : un relevé interrompu reprend. */
const CACHE = process.env.CACHE || 'cache-notices'
fs.mkdirSync(CACHE, { recursive: true })
const pause = ms => new Promise(r => setTimeout(r, ms))
const lire = async (base, p) => {
  const url = `${base}?${new URLSearchParams(p)}`
  const garde = `${CACHE}/${createHash('sha1').update(url).digest('hex')}.json`
  if (fs.existsSync(garde)) return JSON.parse(fs.readFileSync(garde, 'utf8'))
  for (let i = 0; ; i++) {
    await pause(2000 + i * 30000)
    try {
      const r = await fetch(url, { headers: { 'User-Agent': 'Librafrica/1.0 (notices)' }, signal: AbortSignal.timeout(90000) })
      if (!r.ok) throw new Error(`${r.status}`)
      const v = await r.json()
      fs.writeFileSync(garde, JSON.stringify(v))
      return v
    }
    catch (e) { console.log('nouvel essai', i + 1, p.q, e.cause?.code ?? e.message); if (i === 5) throw e }
  }
}
/** Titres rendus en une ligne ; un titre provisoire n'est pas une notice. */
const propre = s => (s ?? '').replace(/<[^>]*>/g, '').replace(/˸/g, ':').replace(/''([^']+(?:'[^']+)*)''/g, '« $1 »').replace(/''/g, "'").replace(/\s+/g, ' ').trim()
const notices = new Map()
const vus = new Map()
function garder(n, code) {
  n.titre = propre(n.titre); n.auteurs = propre(n.auteurs)
  if (!n.titre || n.titre.length > 500 || !n.auteurs || n.auteurs.length > 300 || !n.annee || /titre provisoire/i.test(n.titre) || !parle(code, n.titre)) return false
  const cle = `${net(n.titre).replace(/[^a-z0-9]/g, '').slice(0, 80)}|${net(n.auteurs).split(/[ ,]/).pop()}`
  const deja = notices.get(vus.get(cle) ?? n.lien)
  if (deja) { if (!deja.pays.includes(code)) deja.pays.push(code); return false }
  vus.set(cle, n.lien); notices.set(n.lien, { ...n, pays: [code] })
  return true
}
// Les thèses : tout le fichier, une ligne à la fois.
const trouvees = Object.fromEntries(Object.keys(PAYS).map(c => [c, []]))
const indice = new RegExp(Object.values(PAYS).join('|').split('|').map(m => net(m).split(/[^a-z]/).sort((a, b) => b.length - a.length)[0]).join('|'))
for await (const l of createInterface({ input: fs.createReadStream(process.argv[2]).pipe(createGunzip()), crlfDelay: Infinity })) {
  if (!l.trim()) continue
  const x = JSON.parse(l)
  const titre = x.titres?.fr ?? Object.values(x.titres ?? {})[0] ?? ''
  if (x.status !== 'soutenue' || !/^\d{4}[0-9A-Z]{4,16}$/.test(x.nnt ?? '') || !indice.test(net(titre))) continue
  for (const c in PAYS) {
    if (!parle(c, titre)) continue
    trouvees[c].push({ source: 'theses.fr', lien: `https://theses.fr/${x.nnt}`, titre, auteurs: (x.auteurs ?? [x.auteur]).map(a => `${a?.prenom ?? ''} ${a?.nom ?? ''}`.trim()).join(', '),
      annee: Number(x.date_soutenance?.slice(0, 4)) || null, type: 'doctorat', etablissement: propre(x.etablissements_soutenance?.[0]?.nom).slice(0, 200) || null })
  }
}
// Les mémoires et les thèses de HAL, puis les plus récents d'abord.
const compte = {}
for (const c of Object.keys(PAYS)) {
  for (const mot of PAYS[c].split('|')) {
    const h = await lire('https://api.archives-ouvertes.fr/search/', { q: `title_t:"${mot}"`, fq: 'docType_s:(THESE OR MEM)', rows: 1000, sort: 'producedDateY_i desc', fl: 'halId_s,title_s,authFullName_s,producedDateY_i,docType_s,authorityInstitution_s' })
    for (const x of h.response?.docs ?? []) {
      const these = x.docType_s === 'THESE'
      trouvees[c].push({ source: these ? 'HAL' : 'DUMAS', lien: these ? `https://theses.hal.science/${x.halId_s}` : `https://dumas.ccsd.cnrs.fr/${x.halId_s}`, titre: x.title_s?.find(s => parle(c, s)) ?? '', auteurs: (x.authFullName_s ?? []).join(', '),
        annee: x.producedDateY_i, type: these ? 'doctorat' : 'master', etablissement: propre(x.authorityInstitution_s?.[0]).replace(/, FRA$/, '').slice(0, 200) || null })
    }
  }
  let n = 0
  for (const x of trouvees[c].sort((a, b) => (b.annee ?? 0) - (a.annee ?? 0))) if (n < PAR_PAYS) n += garder(x, c)
  compte[c] = `${n}/${trouvees[c].length}`
}

const q = s => (s === null || s === undefined ? 'NULL' : `'${String(s).replace(/'/g, '\'\'')}'`)
const liste = [...notices.values()].filter(n => n.annee >= 1900 && n.annee <= 2026).sort((a, b) => a.pays[0].localeCompare(b.pays[0]) || b.annee - a.annee || a.lien.localeCompare(b.lien))
const lots = []
for (let i = 0; i < liste.length; i += 500) {
  lots.push(`INSERT INTO media_content.librafrica_notice (source, lien, titre, auteurs, annee, type_cle, etablissement, pays) VALUES\n${liste.slice(i, i + 500).map(n =>
    `(${q(n.source)},${q(n.lien)},${q(n.titre)},${q(n.auteurs)},${n.annee},${q(n.type)},${q(n.etablissement)},'{${n.pays.join(',')}}')`).join(',\n')}\nON CONFLICT (lien) DO NOTHING;`)
}
const sortie = fileURLToPath(new URL('../037_librafrica_notices.sql', import.meta.url))
fs.writeFileSync(sortie, `-- 037 : Librafrica, notices relevées sur theses.fr et HAL (GÉNÉRÉ par outils/relever_037_librafrica_notices.mjs)
-- Relevé du ${new Date().toISOString().slice(0, 10)}. Titre, auteur, année, établissement et lien : aucun fichier, aucun résumé.
-- Sources : theses.fr, Agence bibliographique de l'enseignement supérieur (Licence Ouverte 2.0) ; HAL et DUMAS, CCSD (CC0).
-- Rien de tout cela ne paraît : une notice n'est proposée qu'à son auteur. Rejouable. Suppose la migration 114.
BEGIN;
${lots.join('\n')}
COMMIT;
`)
console.log(liste.length, 'notices', (fs.statSync(sortie).size / 1e6).toFixed(1), 'Mo', JSON.stringify(compte))
