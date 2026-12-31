/**
 * Génère le seed 042 : les fiches « Sous le baobab » d'Afroconnect.
 * AUCUNE n'est vérifiée : elles attendent la relecture de l'équipe dans le back-office.
 * Usage : node generer_042_afroconnect_baobab.mjs
 */
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const ici = path.dirname(fileURLToPath(import.meta.url))
const d = JSON.parse(fs.readFileSync(path.join(ici, 'afroconnect_baobab.json'), 'utf8'))
const t = v => (v ? `'${String(v).replaceAll("'", "''")}'` : 'NULL')
const slug = s => s.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '')
const verifier = (c, m) => { if (!c) throw new Error(m) }

const fiches = [
  ...d.personnalites.map(p => {
    if (!p.source) console.warn(`Sans source, donc impubliable en l’état : ${p.nom}`)
    verifier(p.accomplissements?.length, `Personnalité incomplète : ${p.nom}`)
    return { genre: 'personnalite', decor: p.decor, slug: slug(p.nom), nom: p.nom, sous: p.role, pays: p.pays, theme: p.theme, theme2: p.theme_2, allie: p.allie, resume: p.resume, source: p.source,
      contenu: { dates: p.dates, accomplissements: p.accomplissements, heritage: p.heritage, nom_source: p.nom_source, ...(p.nuance ? { nuance: p.nuance } : {}) } }
  }),
  ...d.pratiques.map(p => {
    verifier(p.etapes?.length === 3 && p.detail?.length === 5, `Pratique incomplète : ${p.nom}`)
    const [quoi, bien, apprendre, source, nomSource] = p.detail
    return { genre: 'pratique', decor: p.decor, slug: slug(p.nom), nom: p.nom, sous: p.sous_titre, pays: p.pays, theme: p.domaine, resume: p.resume, source, contenu: { etapes: p.etapes, quoi, bien, apprendre, nom_source: nomSource } }
  }),
  ...d.lieux.map(l => ({ genre: 'lieu', decor: l.decor, slug: slug(l.nom), nom: l.nom, sous: l.ville, pays: l.pays, theme: l.type, resume: '', contenu: {} })),
]
const doubles = fiches.map(f => f.slug).filter((s, i, a) => a.indexOf(s) !== i)
verifier(!doubles.length, `Slugs en double : ${doubles}`)
verifier(fiches.every(f => f.slug.length <= 140 && f.nom.length <= 120 && (f.sous ?? '').length <= 160 && f.resume.length <= 600 && (f.source ?? '').length <= 400), 'Texte trop long')

fs.writeFileSync(path.join(ici, '../042_afroconnect_baobab.sql'), `-- ════════════════════════════════════════════════════════════
-- Seed 042 — Afroconnect : ${d.personnalites.length} personnalités, ${d.pratiques.length} pratiques, ${d.lieux.length} lieux
-- ════════════════════════════════════════════════════════════
-- GÉNÉRÉ par seeds/outils/generer_042_afroconnect_baobab.mjs : ne pas modifier à la main.
-- Fiches relues et publiées à la demande du responsable le 2026-12-31 ; elles se
-- corrigent ou se retirent sur /admin/retrouve-amis/baobab. Suppose la migration 122. Une fiche présente n'est pas réécrite.

BEGIN;
INSERT INTO retrouve_amis.baobab_fiche (genre, slug, nom, sous_titre, pays_code, theme, theme_2, allie, resume, contenu, source, decor, verifie, verifie_le) VALUES
${fiches.map(f => `    (${[t(f.genre), t(f.slug), t(f.nom), t(f.sous), t(f.pays?.toUpperCase()), t(f.theme), t(f.theme2), !!f.allie, `'${(f.resume).replaceAll("'", "''")}'`, `${t(JSON.stringify(f.contenu))}::jsonb`, t(f.source), t(f.decor), 'TRUE', 'NOW()'].join(', ')})`).join(',\n')}
ON CONFLICT (slug) DO NOTHING;
COMMIT;
`)
console.log(`${fiches.length} fiches`)
