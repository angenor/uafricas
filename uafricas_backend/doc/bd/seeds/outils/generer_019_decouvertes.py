#!/usr/bin/env python3
"""
Génère le seed 019 (« Les Découvertes », feature 028).

    python3 -I uafricas_backend/doc/bd/seeds/outils/generer_019_decouvertes.py

Entrée : decouvertes.json, à côté de ce script (faits vérifiés : voir
specs/028-decouvertes/research.md, R5). Sortie : seeds/019_jeu_decouvertes.sql.

Garanties (le script échoue sinon) :
  - 4 à 6 étapes, au moins une source, un SVG présent dans
    uafricas_frontend/public/images/jeu/decouvertes/<slug>.svg avec un groupe
    `data-n` par étape ;
  - le titre et l'objet ne nomment pas l'auteur (FR-005) ;
  - 3 épreuves (choix, ordre, carte), la bonne réponse du choix et l'ordre
    STOCKÉS MÉLANGÉS (graine fixe : relancer le script produit le même fichier).

Idempotent : découverte par slug, étape par (découverte, ordre), épreuve par
(découverte, type de réponse) ; personnalité et pays résolus par leur clé
naturelle, aucun UUID en dur.
"""
import json
import random
import re
from pathlib import Path

ICI = Path(__file__).resolve().parent
RACINE = ICI.parents[4]
SVG = RACINE / 'uafricas_frontend/public/images/jeu/decouvertes'
SORTIE = ICI.parent / '019_jeu_decouvertes.sql'


def sql(t):
    return 'NULL' if t is None else "'" + str(t).replace("'", "''") + "'"


def tableau(v, typ='text'):
    if not v:
        return f"'{{}}'::{typ}[]"
    return 'ARRAY[' + ', '.join(sql(x) if typ == 'text' else str(x) for x in v) + f']::{typ}[]'


def main():
    data = json.loads((ICI / 'decouvertes.json').read_text(encoding='utf-8'))
    blocs = []
    for d in data:
        slug = d['slug']
        rng = random.Random('decouverte:' + slug)
        assert re.fullmatch(r'[a-z0-9-]+', slug), slug
        assert 4 <= len(d['etapes']) <= 6, f'{slug} : 4 à 6 étapes'
        assert d['sources'], f'{slug} : au moins une source'
        nom = d['auteur'].split(',')[0].split(' selon')[0]
        # Aucun nom propre de l'auteur avant la révélation (FR-005). Un auteur
        # collectif (un peuple, une ville) peut, lui, être nommé dans le récit.
        noms = [] if d.get('auteur_collectif') else [m for m in re.split(r"[\s,']+", d['auteur'])
                if m[:1].isupper() and len(m) > 3 and m not in ('Les', 'Auteur', 'Selon')]
        avant = ' '.join([d['titre'], d['objet'], d['accroche']]
                         + [f"{e['titre']} {e['texte']} {e['description_schema']}" for e in d['etapes']])
        for n in noms:
            assert n not in avant, f'{slug} : « {n} » apparaît avant la révélation'
        fichier = SVG / f'{slug}.svg'
        assert fichier.is_file(), f'{fichier} manquant'
        contenu = fichier.read_text(encoding='utf-8')
        for k in range(1, len(d['etapes']) + 1):
            assert f'data-n="{k}"' in contenu, f'{slug}.svg : groupe data-n="{k}" absent'

        sources_t = [s[0] for s in d['sources']]
        sources_u = [s[1] for s in d['sources']]
        perso = (f"(SELECT id FROM country_profile.personnalite_connue WHERE nom_complet = {sql(d['personnalite'])} "
                 f"AND deleted_at IS NULL LIMIT 1)") if d.get('personnalite') else 'NULL'
        pays = f"(SELECT id FROM shared.pays WHERE upper(code_iso2) = {sql(d['pays_iso'])})"
        b = [f"-- {d['titre']} ({slug})",
             f"""INSERT INTO jeu.decouverte (slug, titre, objet, accroche, domaine, epoque, annee_tri, pays_id, auteur,
                             personnalite_id, revelation, schema_url, schema_alt, sources_titres,
                             sources_urls, etat)
VALUES ({sql(slug)}, {sql(d['titre'])}, {sql(d['objet'])}, {sql(d['accroche'])}, {sql(d['domaine'])},
        {sql(d['epoque'])}, {int(d['annee_tri'])}, {pays}, {sql(d['auteur'])}, {perso},
        {sql(d['revelation'])}, {sql(f'/images/jeu/decouvertes/{slug}.svg')}, {sql(d['schema_alt'])},
        {tableau(sources_t)}, {tableau(sources_u)}, 'publiee')
ON CONFLICT (slug) DO NOTHING;"""]
        ref = f"(SELECT id FROM jeu.decouverte WHERE slug = {sql(slug)})"
        for k, e in enumerate(d['etapes'], start=1):
            b.append(f"""INSERT INTO jeu.etape_decouverte (decouverte_id, ordre, titre, texte, description_schema)
VALUES ({ref}, {k}, {sql(e['titre'])}, {sql(e['texte'])}, {sql(e['description_schema'])})
ON CONFLICT (decouverte_id, ordre) DO NOTHING;""")

        ep = d['epreuves']
        # Choix : la bonne réponse à un rang tiré, jamais toujours la première.
        props = list(ep['choix']['propositions'])
        bonne_txt = props[ep['choix']['bonne'] - 1]
        rng.shuffle(props)
        bonne = props.index(bonne_txt) + 1
        # Ordre : éléments STOCKÉS mélangés ; solution = rangs dans l'ordre attendu.
        attendus = ep['ordre']['elements']
        assert 3 <= len(attendus) <= 6, f'{slug} : ordre de 3 à 6 éléments'
        stocke = list(attendus)
        while stocke == attendus:
            rng.shuffle(stocke)
        solution = [stocke.index(x) + 1 for x in attendus]

        commun = (f"'decouvertes', 'saisie', 'jouable', {sql(d['domaine'])}, {pays}, {ref}")
        b.append(f"""INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, bonne_reponse, explication, difficulte)
SELECT {commun}, 'choix', {sql(ep['choix']['enonce'])}, {tableau(props)}, {bonne},
       {sql(ep['choix']['explication'])}, 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = {ref} AND type_reponse = 'choix');""")
        b.append(f"""INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, solution, explication, difficulte)
SELECT {commun}, 'ordre', {sql(ep['ordre']['enonce'])}, {tableau(stocke)}, {tableau(solution, 'smallint')},
       {sql(ep['ordre']['explication'])}, 2
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = {ref} AND type_reponse = 'ordre');""")
        b.append(f"""INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, decouverte_id,
                         type_reponse, enonce, propositions, reponse_pays_id, explication, difficulte)
SELECT {commun}, 'carte', {sql(ep['carte']['enonce'])}, '{{}}'::text[], {pays},
       {sql(ep['carte']['explication'])}, 1
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve WHERE decouverte_id = {ref} AND type_reponse = 'carte');""")
        blocs.append('\n'.join(b))

    entete = f"""-- ============================================================================
--  Seed 019 — Les Découvertes (feature 028) : {len(data)} découvertes
-- ============================================================================
--  GÉNÉRÉ par seeds/outils/generer_019_decouvertes.py depuis
--  seeds/outils/decouvertes.json : ne pas modifier à la main.
--  Faits vérifiés : specs/028-decouvertes/research.md (R5).
--  Suppose la migration 53. Schémas : uafricas_frontend/public/images/jeu/decouvertes/.
--  Idempotent.
-- ============================================================================

BEGIN;

"""
    SORTIE.write_text(entete + '\n\n'.join(blocs) + '\n\nCOMMIT;\n', encoding='utf-8')
    print(f'{len(data)} découvertes → {SORTIE.name}')


if __name__ == '__main__':
    main()
