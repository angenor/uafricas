#!/usr/bin/env python3
"""Génère seeds/027_zlecaf_annuaire.sql depuis zlecaf_annuaire_complement.json.

Complète l'annuaire public d'AfroZMarket semé par le seed 024 :
  - l'organisme national de normalisation de chaque pays (`normes_controle`) ;
  - le comité ou point focal national de la ZLECAf quand il a sa propre page
    et un contact (`autorite_commerce`) ;
  - les ministères et chambres de commerce que le relevé 024 n'avait pas
    trouvés.

Mêmes règles que le seed 024 : contacts lus sur une page officielle
(`source_url`), fiches nées `publie` et `origine = 'publique'`, tenues par le
premier administrateur jusqu'à ce que l'organisation les revendique.

Le générateur REFUSE : un type hors autorite_commerce / chambre_commerce /
normes_controle, un pays hors du seed 022, une fiche sans contact ni source,
une description vide, un doublon (pays, type, nom) dans ce fichier OU avec le
seed 024, plus d'un organisme de normalisation par pays.

Usage :
    python3 generer_027_zlecaf_annuaire.py
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ICI = Path(__file__).resolve().parent
SOURCE = ICI / 'zlecaf_annuaire_complement.json'
SOURCE_024 = ICI / 'zlecaf_institutions.json'
CIBLE = ICI.parent / '027_zlecaf_annuaire.sql'
SEED_FILIERES = ICI.parent / '022_zlecaf_filieres.sql'

TYPES = {'autorite_commerce', 'chambre_commerce', 'normes_controle'}
URL = re.compile(r'^https?://\S+$')
EMAIL = re.compile(r'^[^@\s]+@[^@\s]+\.[a-z]{2,}$', re.I)


def pays_connus() -> set[str]:
    return set(re.findall(r"\('([A-Z]{2})'", SEED_FILIERES.read_text(encoding='utf-8')))


def lit(v: str | None) -> str:
    if v is None or str(v).strip() == '':
        return 'NULL'
    return "'" + str(v).strip().replace("'", "''") + "'"


def cle(e: dict) -> tuple[str, str, str]:
    return (e['iso2'], e['type_acteur'], e['nom'].strip().casefold())


def main() -> int:
    donnees = json.loads(SOURCE.read_text(encoding='utf-8'))
    entrees = donnees['entrees']
    deja = {cle(e) for e in json.loads(SOURCE_024.read_text(encoding='utf-8'))['entrees']}
    connus = pays_connus()
    erreurs: list[str] = []
    vus: set[tuple[str, str, str]] = set()
    normes: dict[str, int] = {}

    for e in entrees:
        ou = f"{e.get('iso2')} {e.get('type_acteur')} « {e.get('nom')} »"
        if e['type_acteur'] not in TYPES:
            erreurs.append(f'{ou} : type inconnu')
        if e['iso2'] not in connus:
            erreurs.append(f'{ou} : pays hors du seed 022')
        if not any((e.get(c) or '').strip() for c in ('site_web', 'telephone', 'email')):
            erreurs.append(f'{ou} : aucun contact')
        for c in ('site_web', 'source_url'):
            if e.get(c) and not URL.match(e[c]):
                erreurs.append(f'{ou} : {c} invalide')
        if e.get('email') and not EMAIL.match(e['email'].strip()):
            erreurs.append(f'{ou} : e-mail invalide')
        if not e.get('source_url'):
            erreurs.append(f'{ou} : source manquante')
        if not (e.get('description') or '').strip():
            erreurs.append(f'{ou} : description vide')
        if cle(e) in vus:
            erreurs.append(f'{ou} : doublon')
        if cle(e) in deja:
            erreurs.append(f'{ou} : déjà dans le seed 024')
        vus.add(cle(e))
        if e['type_acteur'] == 'normes_controle':
            normes[e['iso2']] = normes.get(e['iso2'], 0) + 1
    erreurs += [f'{p} : {n} organismes de normalisation' for p, n in normes.items() if n > 1]

    if erreurs:
        print('\n'.join(erreurs), file=sys.stderr)
        return 1

    entrees.sort(key=lambda e: (e['iso2'], e['type_acteur'], e['nom']))
    par_type: dict[str, int] = {}
    for e in entrees:
        par_type[e['type_acteur']] = par_type.get(e['type_acteur'], 0) + 1
    detail = ', '.join(f'{n} {t}' for t, n in sorted(par_type.items()))
    lignes = [
        '-- ════════════════════════════════════════════════════════════════════════════',
        "-- Seed 027 — AfroZMarket : normalisation, points focaux ZLECAf, institutions manquantes",
        '-- ════════════════════════════════════════════════════════════════════════════',
        '-- GÉNÉRÉ par seeds/outils/generer_027_zlecaf_annuaire.py depuis',
        '-- zlecaf_annuaire_complement.json : ne pas modifier à la main.',
        f"-- {len(entrees)} fiches ({detail}) sur {len({e['iso2'] for e in entrees})} pays,",
        f"-- relevées le {donnees['releve_le']} ; contacts lus sur la page officielle citée en source.",
        "-- Ce qui reste introuvable est listé dans le JSON (`manquants`).",
        '--',
        "-- Suppose les migrations 56 et 62 et les seeds 022 et 024. Idempotent : une",
        "-- fiche publique déjà présente (pays, type, nom) n'est pas réécrite.",
        '--',
        '-- Application :',
        '--   docker exec -i uafricas_postgres psql -U uafricas -d africans_db < 027_zlecaf_annuaire.sql',
        '',
        'BEGIN;',
        '',
        'DO $$',
        'DECLARE',
        '    v_admin UUID;',
        'BEGIN',
        '    SELECT u.id INTO v_admin',
        '      FROM iam.utilisateur u',
        '      JOIN iam.utilisateur_role ur ON ur.utilisateur_id = u.id',
        '      JOIN iam.role r ON r.id = ur.role_id',
        "     WHERE r.nom IN ('Super Administrateur', 'Administrateur') AND u.deleted_at IS NULL",
        '     ORDER BY u.created_at',
        '     LIMIT 1;',
        '    IF v_admin IS NULL THEN',
        "        RAISE EXCEPTION 'Seed 027 : aucun compte administrateur pour tenir les fiches publiques';",
        '    END IF;',
        '',
    ]
    for e in entrees:
        lignes += [
            f"    -- {e['iso2']} · {e['type_acteur']}",
            '    INSERT INTO marketplace.acteur_zlecaf',
            '        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,',
            '         etat, origine, source_url, cree_par)',
            f"    SELECT {lit(e['type_acteur'])}, {lit(e['nom'])},",
            f"           {lit(e['description'])},",
            f"           'national', p.id, {lit(e.get('ville'))}, {lit(e.get('telephone'))}, {lit(e.get('email'))}, {lit(e.get('site_web'))},",
            f"           'publie', 'publique', {lit(e['source_url'])}, v_admin",
            f"      FROM shared.pays p WHERE p.code_iso2 = '{e['iso2']}'",
            "    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;",
            '',
        ]
    lignes += ['END $$;', '', 'COMMIT;', '']
    CIBLE.write_text('\n'.join(lignes), encoding='utf-8')
    print(f'{CIBLE.name} : {len(entrees)} fiches ({detail})')
    return 0


if __name__ == '__main__':
    sys.exit(main())
