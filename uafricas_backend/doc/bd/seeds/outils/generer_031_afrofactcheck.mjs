#!/usr/bin/env node
/**
 * Génère seeds/031_afrofactcheck.sql depuis afrofactcheck.json (les 527 jeux de
 * la livraison du 23/12/2026, `phrase_mot` découpée comme dans la maquette).
 *
 *   node seeds/outils/generer_031_afrofactcheck.mjs
 *
 * Refuse : code en double, thème ou portée inconnus, jeu vérifié sans réponse
 * ou sans source https, morceaux incohérents, photo absente du site.
 */
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const ICI = dirname(fileURLToPath(import.meta.url))
const PHOTOS = join(ICI, '../../../../../uafricas_frontend/public/afrofactcheck/photos')
const THEMES = ['Histoire', 'Santé', 'Sciences', 'Éducation', 'Économie', 'Gouvernance', 'Cultures', 'Climat', 'Découvertes', 'Inventeurs', 'Métiers', 'Préjugés']
const VERDICTS = { vrai: 'vrai', faux: 'faux', nuance: 'partiellement_vrai' }
const jeux = JSON.parse(readFileSync(join(ICI, 'afrofactcheck.json'), 'utf8'))

const erreurs = []
const vus = new Set()
const photo = nom => (nom ? nom.replace(/_/g, '-') : null)
for (const j of jeux) {
  const non = m => erreurs.push(`${j.id} : ${m}`)
  if (!/^afc-[0-9a-f]{10}$/.test(j.id)) non('code inattendu')
  if (vus.has(j.id)) non('code en double')
  vus.add(j.id)
  if (!THEMES.includes(j.theme)) non(`thème inconnu « ${j.theme} »`)
  if (!['continent', 'pays', 'afrodescendants'].includes(j.portee)) non('portée inconnue')
  if (j.portee === 'pays' && !j.pays.length) non('portée « pays » sans pays')
  if (j.pays.some(p => !/^[a-z]{2}$/.test(p))) non('code pays')
  if (!VERDICTS[j.verdict]) non('verdict inconnu')
  if (j.verifie && (!j.reponse?.trim() || !/^https:\/\//.test(j.lien ?? ''))) non('vérifié sans réponse ou sans source https')
  if (j.morceaux && (j.verdict !== 'faux' || !j.mot_juste || !j.morceaux[j.morceau_faux])) non('« mot qui ment » incohérent')
  for (const p of [j.photo, j.photo_reponse]) if (p && !existsSync(join(PHOTOS, `${photo(p)}.webp`))) non(`photo absente : ${p}`)
}
if (erreurs.length) {
  console.error(erreurs.join('\n'))
  process.exit(1)
}

const s = v => (v === null || v === undefined || v === '' ? 'NULL' : `'${String(v).replace(/'/g, '\'\'')}'`)
const t = l => (l ? `ARRAY[${l.map(s).join(', ')}]::TEXT[]` : 'NULL::TEXT[]')
const lignes = jeux.map(j => `  (${[
  s(j.id), s(j.portee), s(j.theme), j.pays.length ? t(j.pays) : '\'{}\'::TEXT[]', s(j.phrase), s(VERDICTS[j.verdict]),
  s(j.reponse), s(j.detail), s(j.source), s(j.lien), t(j.morceaux), j.morceaux ? j.morceau_faux : 'NULL', j.morceaux ? s(j.mot_juste) : 'NULL',
  s(photo(j.photo)), s(photo(j.photo_reponse)), j.verifie, j.source_a_remplacer,
].join(', ')})`)
const verifies = jeux.filter(j => j.verifie).length

writeFileSync(join(ICI, '../031_afrofactcheck.sql'), `-- ════════════════════════════════════════════════════════════════════════════
-- Seed 031 — Afrofactcheck : les ${jeux.length} jeux de la liste
-- ════════════════════════════════════════════════════════════════════════════
-- GÉNÉRÉ par seeds/outils/generer_031_afrofactcheck.mjs depuis
-- afrofactcheck.json : ne pas modifier à la main.
--
-- ${verifies} jeux vérifiés sur leur source (le 23 puis le 24/12/2026) naissent publiés ; les ${jeux.length - verifies} autres restent
-- « brouillon », invisibles du public, jusqu'à leur vérification sur
-- /admin/factcheck/sujets.
--
-- Suppose la migration 97. Rejouable : un jeu est reconnu par son code, donc
-- jamais en double. Un jeu relu au back-office (verifie_par renseigné),
-- suspendu ou supprimé n'est pas réécrit : l'équipe a le dernier mot.
--
-- Application :
--   docker exec -i uafricas_postgres psql -U uafricas -d africans_db < 031_afrofactcheck.sql

BEGIN;

CREATE TEMP TABLE jeu_import (
    code TEXT, portee TEXT, theme TEXT, pays_iso TEXT[], phrase TEXT, verdict TEXT, reponse TEXT, detail TEXT,
    source_nom TEXT, source_lien TEXT, morceaux TEXT[], morceau_faux SMALLINT, mot_juste TEXT,
    photo TEXT, photo_reponse TEXT, verifie BOOLEAN, source_a_remplacer BOOLEAN
) ON COMMIT DROP;

INSERT INTO jeu_import VALUES
${lignes.join(',\n')};

DO $$
DECLARE
    v_admin UUID;
BEGIN
    SELECT u.id INTO v_admin
      FROM iam.utilisateur u
      JOIN iam.utilisateur_role ur ON ur.utilisateur_id = u.id
      JOIN iam.role r ON r.id = ur.role_id
     WHERE r.nom IN ('Super Administrateur', 'Administrateur') AND u.deleted_at IS NULL
     ORDER BY u.created_at
     LIMIT 1;
    IF v_admin IS NULL THEN
        RAISE EXCEPTION 'Seed 031 : aucun administrateur pour tenir les jeux';
    END IF;

    INSERT INTO governance.factcheck AS f
        (code, origine, portee, theme, pays_iso, pays_id, contenu, verdict, reponse, detail, source_nom, source_lien,
         morceaux, morceau_faux, mot_juste, photo, photo_reponse, source_a_remplacer, verifie_le, etat, cree_par, search_vector)
    SELECT i.code, 'africans', i.portee, i.theme, i.pays_iso,
           (SELECT p.id FROM shared.pays p WHERE LOWER(p.code_iso2) = i.pays_iso[1]),
           i.phrase, i.verdict, i.reponse, i.detail, i.source_nom, i.source_lien,
           i.morceaux, i.morceau_faux, i.mot_juste, i.photo, i.photo_reponse, i.source_a_remplacer,
           CASE WHEN i.verifie THEN TIMESTAMPTZ '2026-12-23 12:00+00' END,
           CASE WHEN i.verifie THEN 'publie' ELSE 'brouillon' END,
           v_admin, to_tsvector('french', i.phrase)
      FROM jeu_import i
    ON CONFLICT (code) WHERE code IS NOT NULL DO UPDATE SET
        portee = EXCLUDED.portee, theme = EXCLUDED.theme, pays_iso = EXCLUDED.pays_iso, pays_id = EXCLUDED.pays_id,
        contenu = EXCLUDED.contenu, verdict = EXCLUDED.verdict, reponse = EXCLUDED.reponse, detail = EXCLUDED.detail,
        source_nom = EXCLUDED.source_nom, source_lien = EXCLUDED.source_lien, morceaux = EXCLUDED.morceaux,
        morceau_faux = EXCLUDED.morceau_faux, mot_juste = EXCLUDED.mot_juste, photo = EXCLUDED.photo,
        photo_reponse = EXCLUDED.photo_reponse, source_a_remplacer = EXCLUDED.source_a_remplacer,
        verifie_le = EXCLUDED.verifie_le, etat = EXCLUDED.etat, search_vector = EXCLUDED.search_vector,
        updated_at = NOW()
     WHERE f.verifie_par IS NULL AND f.deleted_at IS NULL AND f.etat IN ('brouillon', 'publie');
END $$;

COMMIT;
`)
console.log(`${jeux.length} jeux, dont ${verifies} vérifiés → seeds/031_afrofactcheck.sql`)
