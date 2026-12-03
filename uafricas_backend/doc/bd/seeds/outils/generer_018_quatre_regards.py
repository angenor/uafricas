#!/usr/bin/env python3
"""
Génère le seed 018 (« Quatre regards, un mot », feature 026).

    python3 -I uafricas_backend/doc/bd/seeds/outils/generer_018_quatre_regards.py

Entrées :
  - quatre_regards.json, à côté de ce script : mots, explications, langues,
    photos (chemin sous uafricas_frontend/public) et textes alternatifs NEUTRES ;
  - les catalogues de la médiathèque (medias-jeu et medias-afripulse), pour le
    crédit de chaque photo (auteur, licence, page source).

Sorties, dans uafricas_backend/doc/bd/seeds/ :
  - 018_jeu_quatre_regards.sql : les épreuves, idempotent (clé naturelle = le mot) ;
  - 018_jeu_quatre_regards.tsv : fichier source → nom opaque, lu par le .sh ;
  - le script 018_jeu_quatre_regards.sh est écrit à la main, il ne change pas.

Garanties (le script échoue sinon) :
  - chaque photo existe et a un crédit complet dans son catalogue ;
  - aucun texte alternatif ne contient le mot ;
  - le mot normalisé fait de 3 à 12 lettres A–Z ;
  - les noms servis sont opaques (uuid5 sur un espace PROPRE à ce seed : une
    photo déjà servie par le seed 014 n'a pas le même nom ici, sa correction
    passée ne trahit donc pas ce mot) ;
  - la réserve est tirée avec une graine fixe (le mot) : relancer le script
    produit exactement le même fichier.

Les 80 photos ont été relues en planches-contact (aucune ne montre le mot
écrit) : les épreuves sont semées `jouable` avec `mot_absent_confirme`.
"""
import json
import random
import unicodedata
import uuid
from pathlib import Path

ICI = Path(__file__).resolve().parent
RACINE = ICI.parents[4]
PUBLIC = RACINE / 'uafricas_frontend/public'
SORTIE_SQL = ICI.parent / '018_jeu_quatre_regards.sql'
SORTIE_TSV = ICI.parent / '018_jeu_quatre_regards.tsv'

ESPACE = uuid.UUID('b3c0e6a1-5d27-4f8e-9c44-2a6f0d81e7b5')
DOSSIER_SERVI = '/uploads/jeu/images'
ENONCE = "Qu'ont-ils en commun ?"
INTRUS = 4
POOL_INTRUS = 'EEAAISTNRULODCMP'  # le même que services::jeu_mot


def normaliser(mot: str) -> str:
    return ''.join(c for c in unicodedata.normalize('NFD', mot.upper()) if 'A' <= c <= 'Z')


def sql(t):
    return 'NULL' if t is None else "'" + str(t).replace("'", "''") + "'"


def tableau(v, typ='text'):
    return 'ARRAY[' + ', '.join(sql(x) if typ == 'text' else str(x) for x in v) + f']::{typ}[]'


def reserve(mot_norme: str):
    """Même construction que services::jeu_mot::construire_reserve."""
    rng = random.Random('quatre-regards:' + mot_norme)
    elements = [(c, i) for i, c in enumerate(mot_norme)]
    elements += [(rng.choice(POOL_INTRUS), None) for _ in range(INTRUS)]
    rng.shuffle(elements)
    solution = [0] * len(mot_norme)
    for rang, (_, pos) in enumerate(elements):
        if pos is not None:
            solution[pos] = rang + 1
    return [c for c, _ in elements], solution


def charger_catalogues():
    cats = {}
    for dossier in ('medias-jeu', 'medias-afripulse'):
        for m in json.loads((PUBLIC / dossier / 'catalogue.json').read_text(encoding='utf-8')):
            cats[f"{dossier}/{m['fichier']}"] = m
    return cats


def main():
    cats = charger_catalogues()
    mots = json.loads((ICI / 'quatre_regards.json').read_text(encoding='utf-8'))
    lignes, tsv, vus = [], [], set()

    for e in mots:
        norme = normaliser(e['mot'])
        assert 3 <= len(norme) <= 12, f"{e['mot']} : 3 à 12 lettres"
        assert norme not in vus, f"{e['mot']} : en double"
        vus.add(norme)
        assert len(e['photos']) == 4, f"{e['mot']} : quatre photos"
        assert bool(e.get('langue')) == bool(e.get('traduction')), f"{e['mot']} : langue sans traduction"

        urls, alts, credits, sources = [], [], [], []
        for fichier, alt in e['photos']:
            assert (PUBLIC / fichier).is_file(), f'{fichier} introuvable'
            m = cats.get(fichier)
            assert m and m.get('auteur') and m.get('licence'), f'{fichier} : crédit absent du catalogue'
            assert norme not in normaliser(alt), f"{e['mot']} : le texte alternatif donne le mot"
            nom = f'{uuid.uuid5(ESPACE, fichier)}.jpg'
            if (fichier, nom) not in tsv:
                tsv.append((fichier, nom))
            urls.append(f'{DOSSIER_SERVI}/{nom}')
            alts.append(alt)
            credits.append(f"{m['auteur'].strip().rstrip('.')} · {m['licence']}"[:300])
            sources.append(m.get('url_source') or '')

        lettres, solution = reserve(norme)
        lignes.append('    (' + ', '.join([
            sql(e['mot']), sql(e.get('langue')), sql(e.get('traduction')),
            tableau(lettres), tableau(solution, 'smallint'),
            tableau(urls), tableau(alts), tableau(credits), tableau(sources),
            sql(e['explication']), str(int(e['difficulte'])), sql(e['theme']),
        ]) + ')')

    entete = f"""-- ============================================================================
--  Seed 018 — « Quatre regards, un mot » (feature 026) : {len(lignes)} épreuves
-- ============================================================================
--  GÉNÉRÉ par seeds/outils/generer_018_quatre_regards.py depuis
--  seeds/outils/quatre_regards.json : ne pas modifier à la main.
--
--  Suppose la migration 51. Copier d'abord les photos :
--    uafricas_backend/doc/bd/seeds/018_jeu_quatre_regards.sh <conteneur du backend>
--
--  Idempotent : une épreuve « mot » déjà présente (même mot) n'est pas recréée.
--  Les photos ont été relues : aucune ne montre le mot écrit.
-- ============================================================================

BEGIN;

INSERT INTO jeu.epreuve (module_code, enonce, type_reponse, propositions, solution, mot, mot_langue,
                         mot_traduction, photos_url, photos_alt, photos_credit, photos_source,
                         explication, difficulte, theme, origine, etat, mot_absent_confirme)
SELECT 'regards', {sql(ENONCE)}, 'mot', v.reserve, v.solution, v.mot, v.langue,
       v.traduction, v.urls, v.alts, v.credits, v.sources,
       v.explication, v.difficulte, v.theme, 'saisie', 'jouable', TRUE
  FROM (VALUES
"""
    pied = """
  ) AS v(mot, langue, traduction, reserve, solution, urls, alts, credits, sources,
         explication, difficulte, theme)
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve e
                    WHERE e.type_reponse = 'mot' AND e.mot = v.mot);

COMMIT;
"""
    SORTIE_SQL.write_text(entete + ',\n'.join(lignes) + pied, encoding='utf-8')
    SORTIE_TSV.write_text(''.join(f'{a}\t{b}\n' for a, b in tsv), encoding='utf-8')
    print(f'{len(lignes)} épreuves, {len(tsv)} photos → {SORTIE_SQL.name}, {SORTIE_TSV.name}')


if __name__ == '__main__':
    main()
