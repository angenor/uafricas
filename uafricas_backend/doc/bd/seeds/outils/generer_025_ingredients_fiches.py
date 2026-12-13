#!/usr/bin/env python3
"""Génère seeds/025_jeu_ingredients_fiches.sql : les fiches des ingrédients
d'« En cuisine » (migration 65).

Sources :
  - seeds/outils/ingredients_fiches.json : textes rédigés pour UAfricas ;
  - uafricas_frontend/public/medias-cuisine/catalogue.json : photos libres de
    Wikimedia Commons, réencodées sans métadonnées, avec auteur et licence.

Le générateur refuse une fiche sans photo, une photo sans auteur ou licence,
un code pays inconnu et un ingrédient absent du seed 021.

    python3 generer_025_ingredients_fiches.py
"""
import json
import sys
from pathlib import Path

ICI = Path(__file__).resolve().parent
RACINE = ICI.parents[4]
FICHES = ICI / 'ingredients_fiches.json'
CUISINE = ICI / 'cuisine.json'
CATALOGUE = RACINE / 'uafricas_frontend/public/medias-cuisine/catalogue.json'
SORTIE = ICI.parent / '025_jeu_ingredients_fiches.sql'

LICENCES = {'Public domain', 'CC0', 'CC BY 2.0', 'CC BY 3.0', 'CC BY 4.0',
            'CC BY-SA 2.0', 'CC BY-SA 3.0', 'CC BY-SA 4.0'}
ISO_AFRIQUE = set(
    'DZ AO BJ BW BF BI CV CM CF TD KM CG CD CI DJ EG GQ ER SZ ET GA GM GH GN GW KE LS LR LY MG '
    'MW ML MR MU MA MZ NA NE NG RW ST SN SC SL SO ZA SS SD TZ TG TN UG EH ZM ZW'.split())


def sql(t):
    return 'NULL' if t is None else "'" + str(t).replace("'", "''") + "'"


def tableau(valeurs):
    return 'ARRAY[' + ', '.join(sql(v) for v in valeurs) + ']::text[]'


def main():
    fiches = json.loads(FICHES.read_text())['ingredients']
    catalogue = json.loads(CATALOGUE.read_text())
    connus = {i[0] for i in json.loads(CUISINE.read_text())['ingredients']}

    erreurs = []
    for slug, f in fiches.items():
        if slug not in connus:
            erreurs.append(f'{slug} : absent du seed 021')
        photo = catalogue.get(slug)
        if not photo:
            erreurs.append(f'{slug} : pas de photo dans le catalogue')
        elif not photo.get('auteur') or photo.get('licence') not in LICENCES:
            erreurs.append(f'{slug} : crédit ou licence manquant ({photo.get("licence")})')
        for iso in f['producteurs']:
            if iso not in ISO_AFRIQUE:
                erreurs.append(f'{slug} : code pays inconnu {iso}')
        for champ in ('climat', 'proprietes', 'usages'):
            if not f.get(champ, '').strip():
                erreurs.append(f'{slug} : {champ} vide')
    manquants = connus - set(fiches)
    if manquants:
        erreurs.append('ingrédients sans fiche : ' + ', '.join(sorted(manquants)))
    if erreurs:
        sys.exit('Refusé :\n  ' + '\n  '.join(erreurs))

    blocs = []
    for slug, f in fiches.items():
        p = catalogue[slug]
        credit = f"{p['auteur']} · {p['licence']}"
        blocs.append(
            f"UPDATE jeu.ingredient SET\n"
            f"       photo_url = {sql('/medias-cuisine/' + p['fichier'])}, credit_photo = {sql(credit)},\n"
            f"       source_photo_url = {sql(p['source'])}, nom_scientifique = {sql(f['nom_scientifique'])},\n"
            f"       noms_locaux = {tableau(f['noms_locaux'])}, climat = {sql(f['climat'])},\n"
            f"       producteurs = {tableau(f['producteurs'])}, proprietes = {sql(f['proprietes'])},\n"
            f"       usages = {sql(f['usages'])}, sources = {tableau(f['sources'])}, updated_at = NOW()\n"
            f" WHERE slug = {sql(slug)};"
        )

    entete = f"""-- ============================================================================
--  CONTENU — En cuisine : fiches des {len(fiches)} ingrédients
-- ============================================================================
--
--  GÉNÉRÉ par seeds/outils/generer_025_ingredients_fiches.py depuis
--  seeds/outils/ingredients_fiches.json et
--  uafricas_frontend/public/medias-cuisine/catalogue.json : ne pas éditer à
--  la main.
--
--  Textes rédigés pour UAfricas (producteurs d'après FAOSTAT) ; photos libres
--  de Wikimedia Commons (domaine public, CC0, CC BY, CC BY-SA), créditées une
--  à une et servies par le frontend sous /medias-cuisine/ : aucun script de
--  copie, mais le frontend doit être redéployé.
--
--  Suppose la migration 65 et le seed 021. Rejouable : chaque fiche est
--  réécrite depuis le JSON (le back-office ne les modifie pas).
-- ============================================================================

BEGIN;

DO $$ BEGIN
  IF (SELECT count(*) FROM jeu.ingredient) = 0 THEN
    RAISE EXCEPTION 'Aucun ingrédient : appliquer d''abord le seed 021';
  END IF;
END $$;
"""
    pied = f"""
DO $$
DECLARE n INT;
BEGIN
  SELECT count(*) INTO n FROM jeu.ingredient WHERE photo_url IS NOT NULL;
  RAISE NOTICE '% ingrédient(s) avec fiche et photo', n;
END $$;

COMMIT;
"""
    SORTIE.write_text(entete + '\n' + '\n\n'.join(blocs) + '\n' + pied)
    print(f'{len(fiches)} fiches → {SORTIE.relative_to(RACINE)}')


if __name__ == '__main__':
    main()
