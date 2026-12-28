#!/usr/bin/env node
/**
 * Génère seeds/035_librafrica_titres.sql depuis librafrica_travaux.json : les 30
 * titres relevés pour la maquette librafrica-v2 (`donnees/travaux.json`, plus la
 * position, l'échelle et la forme que seule la page portait).
 *
 *   node seeds/outils/generer_035_librafrica.mjs
 *
 * Tous les titres naissent en BROUILLON, `origine = 'releve'`, sans accord : la
 * migration 105 interdit de les publier tant que leur auteur ne les a pas
 * proposés lui-même. Refuse : identifiant ou cote en double, lien non https,
 * phrase de plus de 260 caractères, minute sans limite.
 */
import { readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const ICI = dirname(fileURLToPath(import.meta.url))
const titres = JSON.parse(readFileSync(join(ICI, 'librafrica_travaux.json'), 'utf8'))

const erreurs = []
const vus = new Set()
for (const t of titres) {
  const dire = (m) => erreurs.push(`${t.id} : ${m}`)
  for (const cle of [t.id, t.cote]) { if (vus.has(cle)) dire(`« ${cle} » en double`); vus.add(cle) }
  if (!t.titre || !t.auteurs || !t.annee || !t.lieu || !t.depot) dire('titre, auteurs, année, lieu ou dépôt manquant')
  if (t.lien ? !t.lien.startsWith('https://') : t.forme !== 'papier') dire('lien https attendu (sauf papier)')
  if (t.minute && !t.limite) dire('minute sans sa limite')
  if (t.territoires[0] !== t.pays) dire('le premier territoire est celui de la cote')
  for (const v of [...Object.values(t.minute ?? {}), t.limite, ...Object.values(t.parMetier)]) {
    if (v && v.length > 260) dire('phrase de plus de 260 caractères')
  }
}
if (erreurs.length) { console.error(erreurs.join('\n')); process.exit(1) }

const q = v => (v == null ? 'NULL' : typeof v === 'number' ? String(v) : `'${String(v).replaceAll("'", "''")}'`)
const tableau = l => (l?.length ? `ARRAY[${l.map(q).join(', ')}]` : `'{}'::TEXT[]`)

const bloc = t => `
    -- ${t.cote}
    IF NOT EXISTS (SELECT 1 FROM media_content.livre WHERE cle_import = ${q(t.id)}) THEN
        SELECT media_content.librafrica_cote(${[t.pays, t.type, t.domaine, t.auteurs, t.annee].map(q).join(', ')}) INTO v_cote;
        INSERT INTO media_content.livre
            (cle_import, origine, etat, cree_par, slug, langue, info_auteur, description, type_document, acces,
             titre, titre_court, auteurs, annee, type_cle, domaine_cle, cote, forme, echelle, lieu, carte_x, carte_y,
             garde_a, depot, lien, editeur, commandee_par, projet, a_reprendre, a_refaire,
             probleme, trouve, en_faire, limite, deviner)
        SELECT ${q(t.id)}, 'releve', 'brouillon', v_admin, ${q(`librafrica-${t.id}`)}, NULL, ${q(t.auteurs)}, '', ty.nom, 'lecture_seule',
             ${q(t.titre)}, ${q(t.titreCourt)}, ${q(t.auteurs)}, ${t.annee}, ty.cle, ${q(t.domaine)}, v_cote, ${q(t.forme)}, ${q(t.echelle)}, ${q(t.lieu)}, ${q(t.carte?.[0])}, ${q(t.carte?.[1])},
             ${q(t.gardeA)}, ${q(t.depot)}, ${q(t.lien)}, ${q(t.editeur)}, ${q(t.commandeePar)}, ${q(t.projet)}, ${tableau(t.aReprendre)}, ${tableau(t.aRefaire)},
             ${q(t.minute?.probleme)}, ${q(t.minute?.trouve)}, ${q(t.minute?.enFaire)}, ${q(t.limite)}, ${t.deviner ? `${q(JSON.stringify(t.deviner))}::JSONB` : 'NULL'}
          FROM media_content.librafrica_type ty WHERE ty.cle = ${q(t.type)}
        RETURNING id INTO STRICT v_id;
        INSERT INTO media_content.livre_territoire (livre_id, code, rang) VALUES
            ${t.territoires.map((c, i) => `(v_id, ${q(c.toUpperCase())}, ${i})`).join(', ')};${Object.keys(t.parMetier).length
  ? `
        INSERT INTO media_content.livre_ligne_metier (livre_id, metier, texte) VALUES
            ${Object.entries(t.parMetier).map(([m, x]) => `(v_id, ${q(m)}, ${q(x)})`).join(',\n            ')};`
  : ''}
    END IF;
`

const sql = `-- ============================================================================
-- 035 : Librafrica, les ${titres.length} titres relevés (GÉNÉRÉ, ne pas modifier)
-- ============================================================================
-- Source : seeds/outils/librafrica_travaux.json
-- Outil  : node seeds/outils/generer_035_librafrica.mjs
--
-- Tous en BROUILLON : seul l'auteur met son travail en ligne. Rejouable : un
-- titre déjà présent, même corrigé, n'est ni réécrit ni doublé.
-- Exige un compte administrateur. Suppose la migration 105.
-- ============================================================================

DO $librafrica$
DECLARE
    v_admin UUID;
    v_id    UUID;
    v_cote  TEXT;
BEGIN
    SELECT u.id INTO v_admin
      FROM iam.utilisateur u
      JOIN iam.utilisateur_role ur ON ur.utilisateur_id = u.id
      JOIN iam.role r ON r.id = ur.role_id
     WHERE r.slug IN ('super_admin', 'admin') AND u.deleted_at IS NULL
     ORDER BY u.created_at LIMIT 1;
    IF v_admin IS NULL THEN
        RAISE EXCEPTION 'Aucun compte administrateur pour tenir les fiches';
    END IF;
${titres.map(bloc).join('')}
END $librafrica$;
`
writeFileSync(join(ICI, '../035_librafrica_titres.sql'), sql)
console.log(`${titres.length} titres écrits`)
