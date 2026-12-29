/**
 * Génère les seeds d'AfroZmarket v2 :
 *   040 — organisations ajoutées, opérateurs « à valider », routes signalées par la presse ;
 *   041 — ce que chaque pays achète au monde entier (à côté de ses achats en Afrique).
 * Usage : node generer_040_afrozmarket.mjs
 */
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const ici = path.dirname(fileURLToPath(import.meta.url))
const lire = f => JSON.parse(fs.readFileSync(path.join(ici, f), 'utf8'))
const t = v => (v ? `'${String(v).replaceAll("'", "''")}'` : 'NULL')
const d = lire('afrozmarket_v2.json')
const entete = (n, titre, notes) => `-- ════════════════════════════════════════════════════════════════════════════
-- Seed ${n} — AfroZmarket v2 : ${titre}
-- ════════════════════════════════════════════════════════════════════════════
-- GÉNÉRÉ par seeds/outils/generer_040_afrozmarket.mjs : ne pas modifier à la main.
${notes.map(l => `-- ${l}`).join('\n')}

BEGIN;
`
const verifier = (c, m) => { if (!c) throw new Error(m) }
d.institutions.forEach(i => verifier(i.type && i.nom && /^https?:/.test(i.source) && i.description.length >= 20, `Fiche incomplète : ${i.nom}`))

fs.writeFileSync(path.join(ici, '../040_afrozmarket.sql'), `${entete('040', 'organisations, opérateurs, routes signalées', [
  `${d.institutions.length} fiches publiques, ${d.operateurs.length} opérateurs (aucun n'est validé : l'équipe valide pays par pays),`,
  `${d.routes.length} frontières signalées par la presse le ${d.releve_le}, montrées « à confirmer ».`,
  'Suppose la migration 120 et les seeds 022, 024 et 027. Idempotent : rien de présent n\'est réécrit.'])}
DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM iam.utilisateur u JOIN iam.utilisateur_role ur ON ur.utilisateur_id = u.id JOIN iam.role r ON r.id = ur.role_id
                    WHERE r.nom IN ('Super Administrateur', 'Administrateur') AND u.deleted_at IS NULL) THEN
        RAISE EXCEPTION 'Seed 040 : aucun compte administrateur pour tenir les fiches publiques';
    END IF;
END $$;

INSERT INTO marketplace.acteur_zlecaf
    (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web, etat, origine, source_url, cree_par)
SELECT v.type_acteur, v.nom, v.description, 'national', p.id, v.ville, v.telephone, v.email, v.site, 'publie', 'publique', v.source,
       (SELECT u.id FROM iam.utilisateur u JOIN iam.utilisateur_role ur ON ur.utilisateur_id = u.id JOIN iam.role r ON r.id = ur.role_id
         WHERE r.nom IN ('Super Administrateur', 'Administrateur') AND u.deleted_at IS NULL ORDER BY u.created_at LIMIT 1)
  FROM (VALUES
${d.institutions.map(i => `    (${[t(i.iso.toUpperCase()), t(i.type), t(i.nom), t(i.description), t(i.ville), t(i.tel), t(i.mail), t(i.site), t(i.source)].join(', ')})`).join(',\n')}
  ) AS v (iso, type_acteur, nom, description, ville, telephone, email, site, source)
  JOIN shared.pays p ON p.code_iso2 = v.iso
ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

INSERT INTO marketplace.operateur (nom, genre, pays, nb_pays, source_url) VALUES
${d.operateurs.map(o => `    (${t(o.nom)}, ${t(o.genre)}, ARRAY[${o.pays.map(t).join(', ')}]::TEXT[], ${o.nb_pays ?? 'NULL'}, ${t(o.source)})`).join(',\n')}
ON CONFLICT (nom) DO NOTHING;

INSERT INTO marketplace.route_presse (cle, etat, texte, source_url, releve_le) VALUES
${d.routes.map(r => `    (${t(r.cle)}, ${t(r.etat)}, ${t(r.texte)}, ${t(r.source)}, '${d.releve_le}')`).join(',\n')}
ON CONFLICT (cle) DO NOTHING;

COMMIT;
`)

const m = lire('zlecaf_importations_monde.json')
const lignes = Object.entries(m.pays).flatMap(([c, l]) => l.map(z => `    ('${c}', '${z.filiere}', ${z.valeur_musd}, ${z.part_afrique}, '${JSON.stringify(z.fournisseurs)}')`))
fs.writeFileSync(path.join(ici, '../041_afrozmarket_monde.sql'), `${entete('041', 'achats au monde entier', [
  `${lignes.length} lignes sur ${Object.keys(m.pays).length} pays, moyenne annuelle ${m.periode}, relevé du ${m.releve_le}.`,
  `Source : ${m.source}. Même période et mêmes règles que le seed 025.`,
  'Suppose la migration 120 et le seed 025. Au rejeu, les lignes sont remplacées : ce sont des chiffres.'])}
CREATE TEMP TABLE azm_monde (iso CHAR(2), slug TEXT, valeur NUMERIC, part NUMERIC, fournisseurs JSONB) ON COMMIT DROP;
INSERT INTO azm_monde VALUES
${lignes.join(',\n')};

DO $$
DECLARE v_absent TEXT;
BEGIN
    SELECT string_agg(DISTINCT a.slug, ', ') INTO v_absent FROM azm_monde a LEFT JOIN marketplace.filiere f ON f.slug = a.slug WHERE f.id IS NULL;
    IF v_absent IS NOT NULL THEN RAISE EXCEPTION 'Seed 041 : filières inconnues : %', v_absent; END IF;
END $$;

DELETE FROM marketplace.importation_monde;
INSERT INTO marketplace.importation_monde (pays_id, filiere_id, valeur_musd, part_afrique, periode, fournisseurs)
SELECT p.id, f.id, a.valeur, a.part, '${m.periode}', a.fournisseurs
  FROM azm_monde a JOIN shared.pays p ON p.code_iso2 = a.iso JOIN marketplace.filiere f ON f.slug = a.slug;

COMMIT;
`)
console.log(`040 : ${d.institutions.length} + ${d.operateurs.length} + ${d.routes.length} ; 041 : ${lignes.length} lignes`)
