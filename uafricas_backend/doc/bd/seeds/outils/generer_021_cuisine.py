#!/usr/bin/env python3
"""
Génère le seed 020 (« En cuisine », feature 029).

    python3 -I uafricas_backend/doc/bd/seeds/outils/generer_021_cuisine.py

Entrées : cuisine.json (ingrédients aux origines vérifiées, voir
specs/029-en-cuisine/research.md R4 ; plats) et afripulse_contenu.json (les
recettes du seed 016, seules déployées : étapes reprises pour l'épreuve d'ordre).
Sortie : seeds/021_jeu_cuisine.sql.

Garanties (le script échoue sinon) : chaque plat renvoie à une recette du seed
016, 4 à 6 ingrédients clés et 4 intrus connus du référentiel, 3 à 6 étapes
d'ordre choisies sans ambiguïté, 4 propositions distinctes au choix. Éléments
et propositions STOCKÉS MÉLANGÉS (graine fixe : même fichier à chaque fois).

Idempotent : ingrédient et plat par slug, liens par paire, épreuve par
(recette, module, type de réponse). Recette et pays par leur clé naturelle.
"""
import json
import random
from pathlib import Path

ICI = Path(__file__).resolve().parent
SORTIE = ICI.parent / '021_jeu_cuisine.sql'


def sql(t):
    return 'NULL' if t is None else "'" + str(t).replace("'", "''") + "'"


def tableau(v, typ='text'):
    if not v:
        return f"'{{}}'::{typ}[]"
    return 'ARRAY[' + ', '.join(sql(x) if typ == 'text' else str(x) for x in v) + f']::{typ}[]'


def main():
    data = json.loads((ICI / 'cuisine.json').read_text(encoding='utf-8'))
    recettes = {(x['pays'], x['recette']['titre']): x['recette']
                for x in json.loads((ICI / 'afripulse_contenu.json').read_text(encoding='utf-8'))
                if x.get('recette')}
    slugs = {i[0] for i in data['ingredients']}
    blocs = ['-- Ingrédients']
    for slug, nom, region, origine in data['ingredients']:
        blocs.append(f"INSERT INTO jeu.ingredient (slug, nom, region, origine) VALUES "
                     f"({sql(slug)}, {sql(nom)}, {sql(region)}, {sql(origine)}) ON CONFLICT (slug) DO NOTHING;")

    for p in data['plats']:
        cle = (p['pays'], p['recette'])
        assert cle in recettes, f"{p['slug']} : recette absente du seed 016 ({cle})"
        r = recettes[cle]
        assert 4 <= len(p['cles']) <= 6 and len(p['intrus']) == 4, f"{p['slug']} : 4 à 6 clés, 4 intrus"
        assert not set(p['cles']) & set(p['intrus']), f"{p['slug']} : clé et intrus mêlés"
        for s in p['cles'] + p['intrus']:
            assert s in slugs, f"{p['slug']} : ingrédient inconnu {s}"
        assert 3 <= len(p['ordre']) <= 6, f"{p['slug']} : ordre de 3 à 6 étapes"
        attendus = [r['etapes_preparation'][k - 1] for k in p['ordre']]
        ch = p['choix']
        props = [ch['bonne']] + ch['autres']
        assert len(set(props)) == 4, f"{p['slug']} : 4 propositions distinctes"

        rng = random.Random('cuisine:' + p['slug'])
        rng.shuffle(props)
        bonne = props.index(ch['bonne']) + 1
        stocke = list(attendus)
        while stocke == attendus:
            rng.shuffle(stocke)
        solution = [stocke.index(x) + 1 for x in attendus]

        recette = (f"(SELECT r.id FROM country_profile.recette_culinaire r "
                   f"JOIN country_profile.fiche_pays f ON f.id = r.fiche_pays_id "
                   f"JOIN shared.pays pa ON pa.id = f.pays_id "
                   f"WHERE r.titre = {sql(p['recette'])} AND upper(pa.code_iso2) = {sql(p['pays'])} "
                   f"AND r.deleted_at IS NULL LIMIT 1)")
        pays = f"(SELECT id FROM shared.pays WHERE upper(code_iso2) = {sql(p['pays'])})"
        plat = f"(SELECT id FROM jeu.plat WHERE slug = {sql(p['slug'])})"
        b = [f"-- {p['recette']} ({p['slug']})",
             f"""INSERT INTO jeu.plat (slug, recette_id, accroche, etat)
SELECT {sql(p['slug'])}, {recette}, {sql(p['accroche'])}, 'publie'
 WHERE {recette} IS NOT NULL
ON CONFLICT DO NOTHING;"""]
        for role, liste in (('cle', p['cles']), ('intrus', p['intrus'])):
            for s in liste:
                b.append(f"""INSERT INTO jeu.plat_ingredient (plat_id, ingredient_id, role)
SELECT {plat}, (SELECT id FROM jeu.ingredient WHERE slug = {sql(s)}), '{role}'
 WHERE {plat} IS NOT NULL
ON CONFLICT DO NOTHING;""")
        commun = f"'cuisine', 'saisie', 'jouable', 'Cuisine', {pays}, 'recette_culinaire', {recette}"
        garde = lambda t: (f" WHERE {recette} IS NOT NULL AND NOT EXISTS (SELECT 1 FROM jeu.epreuve "
                           f"WHERE module_code = 'cuisine' AND type_source = 'recette_culinaire' "
                           f"AND source_id = {recette} AND type_reponse = '{t}');")
        titre = p['recette'].split(' (')[0]
        b.append(f"""INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, solution, explication, difficulte)
SELECT {commun}, 'ordre', {sql(f'Remettez dans l’ordre la préparation : {titre}.')}, {tableau(stocke)},
       {tableau(solution, 'smallint')}, {sql('Les étapes, dans l’ordre de la recette publiée dans la fiche pays.')}, 2
{garde('ordre')}""")
        b.append(f"""INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, bonne_reponse, explication, difficulte)
SELECT {commun}, 'choix', {sql(ch['enonce'])}, {tableau(props)}, {bonne}, {sql(ch['explication'])}, 1
{garde('choix')}""")
        b.append(f"""INSERT INTO jeu.epreuve (module_code, origine, etat, theme, pays_id, type_source, source_id,
                         type_reponse, enonce, propositions, reponse_pays_id, explication, difficulte)
SELECT {commun}, 'carte', {sql(f'De quel pays vient ce plat : {titre} ?')}, '{{}}'::text[], {pays},
       {sql(f'{titre} : un plat de la fiche pays.')}, 1
{garde('carte')}""")
        blocs.append('\n'.join(b))

    entete = f"""-- ============================================================================
--  Seed 020 — En cuisine (feature 029) : {len(data['plats'])} plats, {len(data['ingredients'])} ingrédients
-- ============================================================================
--  GÉNÉRÉ par seeds/outils/generer_021_cuisine.py depuis seeds/outils/cuisine.json
--  et les recettes du seed 016 : ne pas modifier à la main.
--  Origines vérifiées : specs/029-en-cuisine/research.md (R4).
--  Suppose la migration 54 et le seed 016. Idempotent.
-- ============================================================================

BEGIN;

"""
    SORTIE.write_text(entete + '\n\n'.join(blocs) + '\n\nCOMMIT;\n', encoding='utf-8')
    print(f"{len(data['plats'])} plats, {len(data['ingredients'])} ingrédients → {SORTIE.name}")


if __name__ == '__main__':
    main()
