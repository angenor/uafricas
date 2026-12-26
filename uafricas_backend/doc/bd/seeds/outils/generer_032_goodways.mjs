#!/usr/bin/env node
/**
 * Génère seeds/032_goodways.sql depuis goodways.json (les 58 bonnes pratiques de
 * la livraison du 25/12/2026) et la liste des crédits photo du site.
 *
 *   node seeds/outils/generer_032_goodways.mjs
 *
 * Refuse : code en double, thème inconnu, pratique sans limite, sans source
 * https, sans quatre étapes, sans crédit ou dont la photo manque sur le site,
 * et un arbre vide. L'origine de l'idée peut être un autre pays que celui de la fiche.
 */
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const ICI = dirname(fileURLToPath(import.meta.url))
const SITE = join(ICI, '../../../../../uafricas_frontend/public/goodways')
/** Les 20 thèmes, et la catégorie historique (CHECK de la migration 72) où le fil et le back-office les rangent. */
const THEMES = {
  sante: 'sante', alim: 'sante', ecole: 'education', agri: 'environnement', eau: 'environnement',
  corruption: 'transparence', argent: 'transparence', services: 'service_public_exemplaire', paix: 'civisme',
  infra: 'innovation_sociale', environnement: 'environnement', dechets: 'environnement', emploi: 'innovation_sociale',
  numerique: 'innovation_sociale', valeurs: 'civisme', femmes: 'solidarite', savoirs: 'education',
  tourisme: 'innovation_sociale', retour: 'solidarite', afro: 'solidarite',
}
const pratiques = JSON.parse(readFileSync(join(ICI, 'goodways.json'), 'utf8'))

const erreurs = []
const vus = new Set()
for (const p of pratiques) {
  const non = m => erreurs.push(`${p.id} : ${m}`)
  if (!/^[a-z]{2,40}$/.test(p.id)) non('code inattendu')
  if (vus.has(p.id)) non('code en double')
  vus.add(p.id)
  if (!p.themes.length || p.themes.some(t => !THEMES[t])) non('thème inconnu')
  if (!/^[a-z]{2}$/.test(p.pays)) non('code pays')
  if (![1, 2, 3].includes(p.niveau_preuve)) non('niveau de preuve')
  if (!p.limite?.trim()) non('sans limite')
  if (!/^https:\/\//.test(p.lien ?? '')) non('sans source https')
  if (p.etapes.length !== 4) non('il faut quatre étapes')
  if (!p.image_credit?.trim()) non('photo sans crédit')
  if (!p.arbre.length || p.arbre.some(a => !/^[a-z]{2}$/.test(a.pays) || !a.lieu?.trim())) non('arbre incomplet (l’origine, puis les reprises)')
  for (const t of [480, 1000]) if (!existsSync(join(SITE, 'photos', `${p.photo}-${t}.webp`))) non(`photo ${t} px absente`)
}
for (const t of Object.keys(THEMES)) if (!pratiques.some(p => p.themes.includes(t))) erreurs.push(`thème sans pratique : ${t}`)
if (erreurs.length) {
  console.error(erreurs.join('\n'))
  process.exit(1)
}

const s = v => (v === null || v === undefined || v === '' ? 'NULL' : `'${String(v).replace(/'/g, '\'\'')}'`)
const t = l => `ARRAY[${l.map(s).join(', ')}]::TEXT[]`
const lignes = pratiques.map(p => `  (${[
  s(p.id), s(p.titre), s(p.pays), s(p.lieu), p.afrodescendants, t(p.themes), s(THEMES[p.themes[0]]), p.niveau_preuve,
  s(p.chiffre), s(p.legende), s(p.recit), t(p.etapes), s(p.limite), s(p.source), s(p.lien),
  s(`/goodways/photos/${p.photo}-1000.webp`), s(p.image_alt), s(p.image_credit), s(p.photo_position),
  `${s(JSON.stringify(p.arbre))}::JSONB`, s(p.voyage), s(p.jeu.fuite), s(p.jeu.solution), s(p.bravo_a), s(p.bravo_pour), s(p.bravo_merci),
].join(', ')})`)
const COLONNES = `code, titre, pays, lieu, afrodescendant, themes, categorie, niveau_preuve, chiffre, legende, recit, etapes, limite,
     source_nom, source_lien, photo, photo_alt, photo_credit, photo_position, arbre, voyage, fuite, solution, bravo_a, bravo_pour, bravo_merci`
const COPIEES = ['titre', 'pays_id', 'territoire_iso', 'ville_quartier_zone', 'description_generale', 'details_problematique', 'categorie_probleme',
  'afrodescendant', 'themes', 'niveau_preuve', 'chiffre', 'legende', 'etapes', 'limite', 'source_nom', 'source_lien', 'photo', 'photo_alt',
  'photo_credit', 'photo_position', 'arbre', 'voyage', 'fuite', 'solution', 'bravo_a', 'bravo_pour', 'bravo_merci']

writeFileSync(join(ICI, '../032_goodways.sql'), `-- ════════════════════════════════════════════════════════════════════════════
-- Seed 032 — Goodways : les ${pratiques.length} bonnes pratiques de départ, dans ${Object.keys(THEMES).length} thèmes
-- ════════════════════════════════════════════════════════════════════════════
-- GÉNÉRÉ par seeds/outils/generer_032_goodways.mjs depuis goodways.json : ne
-- pas modifier à la main.
--
-- Photos créditées servies par le site (public/goodways/photos, 480 et
-- 1 000 px) : aucun script de copie, mais redéployer le frontend.
--
-- Suppose la migration 101. Rejouable : une pratique est reconnue par son code,
-- donc jamais en double. Une fiche relue au back-office (relu_par renseigné),
-- suspendue ou supprimée n'est pas réécrite : l'équipe a le dernier mot.
--
-- Application :
--   docker exec -i uafricas_postgres psql -U uafricas -d africans_db < 032_goodways.sql

BEGIN;

CREATE TEMP TABLE goodways_import (
    rang SERIAL, code TEXT, titre TEXT, pays TEXT, lieu TEXT, afrodescendant BOOLEAN, themes TEXT[], categorie TEXT, niveau_preuve SMALLINT,
    chiffre TEXT, legende TEXT, recit TEXT, etapes TEXT[], limite TEXT, source_nom TEXT, source_lien TEXT,
    photo TEXT, photo_alt TEXT, photo_credit TEXT, photo_position TEXT, arbre JSONB, voyage TEXT,
    fuite TEXT, solution TEXT, bravo_a TEXT, bravo_pour TEXT, bravo_merci TEXT
) ON COMMIT DROP;

INSERT INTO goodways_import
    (${COLONNES}) VALUES
${lignes.join(',\n')};

DO $$
DECLARE
    v_admin UUID;
    v_pays  TEXT;
BEGIN
    SELECT u.id INTO v_admin
      FROM iam.utilisateur u
      JOIN iam.utilisateur_role ur ON ur.utilisateur_id = u.id
      JOIN iam.role r ON r.id = ur.role_id
     WHERE r.nom IN ('Super Administrateur', 'Administrateur') AND u.deleted_at IS NULL
     ORDER BY u.created_at
     LIMIT 1;
    IF v_admin IS NULL THEN
        RAISE EXCEPTION 'Seed 032 : aucun administrateur pour tenir les pratiques';
    END IF;

    SELECT string_agg(DISTINCT i.pays, ', ') INTO v_pays
      FROM goodways_import i
     WHERE i.pays NOT IN ('gp', 'mq', 'gf', 're') AND NOT EXISTS (SELECT 1 FROM shared.pays p WHERE LOWER(p.code_iso2) = i.pays);
    IF v_pays IS NOT NULL THEN
        RAISE EXCEPTION 'Seed 032 : pays absents de shared.pays : %', v_pays;
    END IF;

    INSERT INTO governance.bad_habit AS b
        (code, slug, origine, type_pratique, etat, cree_par, created_at,
         ${COPIEES.join(', ')})
    SELECT i.code, 'goodways-' || i.code, 'africans', 'bonne', 'publie', v_admin, NOW() - i.rang * INTERVAL '1 second',
           i.titre, (SELECT p.id FROM shared.pays p WHERE LOWER(p.code_iso2) = CASE WHEN i.pays IN ('gp', 'mq', 'gf', 're') THEN 'fr' ELSE i.pays END ORDER BY p.id LIMIT 1),
           CASE WHEN i.pays IN ('gp', 'mq', 'gf', 're') THEN i.pays END, i.lieu,
           i.recit, array_to_string(i.etapes, E'\\n'), i.categorie,
           i.afrodescendant, i.themes, i.niveau_preuve, i.chiffre, i.legende, i.etapes, i.limite, i.source_nom, i.source_lien,
           i.photo, i.photo_alt, i.photo_credit, i.photo_position, i.arbre, i.voyage, i.fuite, i.solution,
           i.bravo_a, i.bravo_pour, i.bravo_merci
      FROM goodways_import i
    ON CONFLICT (code) WHERE code IS NOT NULL DO UPDATE SET
        ${COPIEES.map(c => `${c} = EXCLUDED.${c}`).join(',\n        ')},
        updated_at = NOW()
     WHERE b.origine = 'africans' AND b.relu_par IS NULL AND b.deleted_at IS NULL AND b.etat = 'publie';
END $$;

COMMIT;
`)
writeFileSync(join(SITE, 'LICENCES.md'), `# Photos de Goodways

Généré par \`generer_032_goodways.mjs\`. Le crédit s'affiche sur chaque fiche.

| Fichier | Crédit |
|---|---|
${pratiques.map(p => `| ${p.photo} | ${p.image_credit} |`).join('\n')}
`)
console.log(`${pratiques.length} pratiques, ${Object.keys(THEMES).length} thèmes → seeds/032_goodways.sql`)
