#!/usr/bin/env node
// Génère seeds/028_afrolang_inventaire.sql depuis :
//   afrolang_inventaire.json          2 299 langues (Glottolog CC BY 4.0, noms français CLDR),
//                                     fichier `donnees/a-importer/inventaire-langues.json`
//                                     de la maquette AfroLang (18/12/2026)
//   afrolang_correspondance_noms.csv  décision pour chacun des 312 noms du site
//
// Écrit en Node (et non en Python comme les autres générateurs) : il tourne sur
// la même machine que `scripts/afrolang-integrer.mjs`.
//
// Le générateur REFUSE : un code en double, un glottocode en double, un nom ou
// une famille trop longs pour la migration 78, une zone inconnue, un code pays
// qui n'est pas ISO2, un cas de correspondance inconnu, un code de la
// correspondance absent de l'inventaire.
//
// Usage, depuis n'importe où :
//   node uafricas_backend/doc/bd/seeds/outils/generer_028_afrolang_inventaire.mjs
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'

const ICI = import.meta.dirname
const SORTIE = join(ICI, '..', '028_afrolang_inventaire.sql')
const DATE_SOURCE = '2026-12-18'
const CAS = ['ok', 'doublon', 'variante', 'groupe', 'plusieurs', 'ambigu', 'peuple', 'lieu', 'famille']
// Cas dont l'unique code EST la langue de la salle.
const RATTACHABLES = ['ok', 'doublon', 'variante']

const erreurs = []
const refuser = (m) => erreurs.push(m)

// ── Lecture ─────────────────────────────────────────────────────────────────
const inventaire = JSON.parse(readFileSync(join(ICI, 'afrolang_inventaire.json'), 'utf8'))

function lireCsv(texte) {
  const lignes = []
  let ligne = [], champ = '', guillemets = false
  for (let i = 0; i < texte.length; i++) {
    const c = texte[i]
    if (guillemets) {
      if (c === '"') { if (texte[i + 1] === '"') { champ += '"'; i++ } else guillemets = false }
      else champ += c
    } else if (c === '"') guillemets = true
    else if (c === ',') { ligne.push(champ); champ = '' }
    else if (c === '\n') { ligne.push(champ.replace(/\r$/, '')); lignes.push(ligne); ligne = []; champ = '' }
    else champ += c
  }
  if (champ || ligne.length) { ligne.push(champ); lignes.push(ligne) }
  return lignes.filter((l) => l.some((x) => x.trim()))
}
const [entete, ...correspondance] = lireCsv(readFileSync(join(ICI, 'afrolang_correspondance_noms.csv'), 'utf8').replace(/^\uFEFF/, ''))
if (entete[0] !== 'Nom actuel sur le site' || entete[3] !== 'Codes') refuser(`En-tête inattendu : ${entete.join(' | ')}`)

// ── Contrôles ───────────────────────────────────────────────────────────────
const codes = new Set(), glottos = new Set()
for (const l of inventaire) {
  if (!l.code || l.code.length > 12) refuser(`Code illisible : ${l.code}`)
  if (codes.has(l.code)) refuser(`Code en double : ${l.code}`)
  if (glottos.has(l.glottocode)) refuser(`Glottocode en double : ${l.glottocode}`)
  codes.add(l.code); glottos.add(l.glottocode)
  if (!l.nom?.trim() || l.nom.length > 160 || (l.nom_international || '').length > 160) refuser(`Nom trop long ou vide : ${l.code}`)
  if (!l.famille || l.famille.length > 80) refuser(`Famille illisible : ${l.code}`)
  if (!['afrique', 'diaspora'].includes(l.zone)) refuser(`Zone inconnue : ${l.code} ${l.zone}`)
  if (l.iso && !/^[a-z]{3}$/.test(l.iso)) refuser(`ISO 639-3 illisible : ${l.code} ${l.iso}`)
  for (const p of l.pays) if (!/^[A-Z]{2}$/.test(p)) refuser(`Pays illisible : ${l.code} ${p}`)
  if (l.transmission != null && !(l.transmission >= 0 && l.transmission <= 4)) refuser(`Transmission : ${l.code}`)
  if (l.documentation != null && !(l.documentation >= 0 && l.documentation <= 3)) refuser(`Documentation : ${l.code}`)
  for (const a of l.autres_noms) if (a.length > 160) refuser(`Autre nom trop long : ${l.code}`)
}
const noms = new Set()
const decisions = correspondance.map(([nom, cas, decision, codesTexte, , remarque]) => {
  const liste = (codesTexte || '').split(/\s+/).filter(Boolean)
  if (!nom?.trim() || nom.length > 160) refuser(`Nom du site illisible : ${nom}`)
  if (noms.has(nom)) refuser(`Nom du site en double : ${nom}`)
  noms.add(nom)
  if (!CAS.includes(cas)) refuser(`Cas inconnu pour ${nom} : ${cas}`)
  for (const c of liste) if (!codes.has(c)) refuser(`Code ${c} de « ${nom} » absent de l'inventaire`)
  return { nom, cas, decision: decision || '', codes: liste, remarque: remarque || '' }
})
if (decisions.length !== 312) refuser(`312 noms attendus, ${decisions.length} trouvés`)

if (erreurs.length) {
  console.error(erreurs.join('\n'))
  process.exit(1)
}

// ── SQL ─────────────────────────────────────────────────────────────────────
const q = (v) => (v == null || v === '' ? 'NULL' : `'${String(v).replace(/'/g, "''")}'`)
const n = (v) => (v == null ? 'NULL' : String(v))
const tableau = (l) => (l.length ? `ARRAY[${l.map(q).join(', ')}]::varchar(12)[]` : `'{}'::varchar(12)[]`)
function paquets(lignes, taille = 400) {
  const r = []
  for (let i = 0; i < lignes.length; i += taille) r.push(lignes.slice(i, i + taille))
  return r
}

const morceaux = []
morceaux.push(`-- ============================================================================
-- 028 : inventaire des langues d'AfroLang — FICHIER GÉNÉRÉ, ne pas modifier à la main
-- ============================================================================
-- Généré par seeds/outils/generer_028_afrolang_inventaire.mjs depuis
-- afrolang_inventaire.json (${inventaire.length} langues) et afrolang_correspondance_noms.csv
-- (${decisions.length} noms du site), maquette AfroLang du 18/12/2026.
--
-- Source : Glottolog (https://glottolog.org), CC BY 4.0 ; noms français Unicode CLDR.
-- Mention à garder visible sur la page. À faire relire par un linguiste :
-- regroupements, noms français proches du nom international, états de transmission
-- (études d'années différentes). Aucun nombre de locuteurs : il n'a ni source ni date.
--
-- Au rejeu : une langue est MISE À JOUR depuis le fichier (il fait foi tant
-- qu'aucun écran ne corrige l'inventaire) ; noms et pays s'ajoutent sans
-- doublon ; une salle déjà rattachée ne l'est pas une seconde fois.
--
-- Suppose la migration 78. Application :
--   docker exec -i uafricas_postgres psql -U uafricas -d africans_db < 028_afrolang_inventaire.sql
-- ============================================================================

\\set ON_ERROR_STOP on
BEGIN;
`)

// Langues
for (const lot of paquets(inventaire)) {
  morceaux.push(`INSERT INTO afrolang.langue
    (code, iso639_3, glottocode, nom, nom_international, famille, zone, latitude, longitude,
     transmission, documentation, langue_des_signes, source_url, source_date)
VALUES
${lot.map((l) => `  (${q(l.code)}, ${q(l.iso)}, ${q(l.glottocode)}, ${q(l.nom)}, ${q(l.nom_international || l.nom)}, ${q(l.famille)}, ${q(l.zone)}, ${n(l.latitude)}, ${n(l.longitude)}, ${n(l.transmission)}, ${n(l.documentation)}, ${l.signes ? 'TRUE' : 'FALSE'}, ${q(`https://glottolog.org/resource/languoid/id/${l.glottocode}`)}, DATE '${DATE_SOURCE}')`).join(',\n')}
ON CONFLICT (code) DO UPDATE SET
    iso639_3 = EXCLUDED.iso639_3, glottocode = EXCLUDED.glottocode, nom = EXCLUDED.nom,
    nom_international = EXCLUDED.nom_international, famille = EXCLUDED.famille, zone = EXCLUDED.zone,
    latitude = EXCLUDED.latitude, longitude = EXCLUDED.longitude, transmission = EXCLUDED.transmission,
    documentation = EXCLUDED.documentation, langue_des_signes = EXCLUDED.langue_des_signes,
    source_url = EXCLUDED.source_url, source_date = EXCLUDED.source_date;
`)
}

// Noms : français, international, autres noms, puis anciens noms du site.
const lignesNoms = []
for (const l of inventaire) {
  lignesNoms.push([l.code, l.nom, 'francais'])
  if (l.nom_international && l.nom_international !== l.nom) lignesNoms.push([l.code, l.nom_international, 'international'])
  for (const a of l.autres_noms) lignesNoms.push([l.code, a, 'autre'])
}
for (const d of decisions) if (RATTACHABLES.includes(d.cas) && d.codes.length === 1) lignesNoms.push([d.codes[0], d.nom, 'ancien_site'])
for (const lot of paquets(lignesNoms, 600)) {
  morceaux.push(`INSERT INTO afrolang.nom_langue (code, nom, origine)
VALUES
${lot.map(([c, nom, o]) => `  (${q(c)}, ${q(nom)}, ${q(o)})`).join(',\n')}
ON CONFLICT (code, nom_norm) DO NOTHING;
`)
}

// Pays
const lignesPays = inventaire.flatMap((l) => l.pays.map((p) => [l.code, p]))
for (const lot of paquets(lignesPays, 800)) {
  morceaux.push(`INSERT INTO afrolang.langue_pays (code, pays_iso2)
VALUES
${lot.map(([c, p]) => `  (${q(c)}, ${q(p)})`).join(',\n')}
ON CONFLICT DO NOTHING;
`)
}

// Correspondance
morceaux.push(`INSERT INTO afrolang.correspondance_nom (nom, cas, decision, codes, remarque)
VALUES
${decisions.map((d) => `  (${q(d.nom)}, ${q(d.cas)}, ${q(d.decision)}, ${tableau(d.codes)}, ${q(d.remarque)})`).join(',\n')}
ON CONFLICT (nom) DO UPDATE SET
    cas = EXCLUDED.cas, decision = EXCLUDED.decision, codes = EXCLUDED.codes, remarque = EXCLUDED.remarque;
`)

// Rattachement des salles : la règle vit dans la migration 78
// (`afrolang.rattacher_salles_inventaire`), partagée avec le test. Rien n'est
// supprimé ni désactivé.
morceaux.push(`-- ── Rattachement des salles existantes (règle : migration 78) ───────────────
SELECT afrolang.rattacher_salles_inventaire() AS salles_traitees;

DO $$
DECLARE
  v_total INT; v_ratt INT; v_hors INT; v_reste INT;
BEGIN
  SELECT COUNT(*), COUNT(langue_inventaire),
         COUNT(*) FILTER (WHERE inventaire_cas IS NOT NULL AND langue_inventaire IS NULL),
         COUNT(*) FILTER (WHERE inventaire_cas IS NULL)
    INTO v_total, v_ratt, v_hors, v_reste
    FROM afrolang.salle WHERE deleted_at IS NULL;
  RAISE NOTICE 'Inventaire AfroLang : % langues, % noms.',
    (SELECT COUNT(*) FROM afrolang.langue), (SELECT COUNT(*) FROM afrolang.nom_langue);
  RAISE NOTICE 'Salles : % au total, % rattachées à une langue, % groupe/peuple/lieu/ambigu (gardées, à traiter), % sans correspondance.',
    v_total, v_ratt, v_hors, v_reste;
END $$;

COMMIT;
`)

writeFileSync(SORTIE, morceaux.join('\n'))
console.log(`${SORTIE} : ${inventaire.length} langues, ${lignesNoms.length} noms, ${lignesPays.length} pays, ${decisions.length} correspondances.`)
