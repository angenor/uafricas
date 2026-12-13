#!/usr/bin/env python3
"""Génère seeds/024_zlecaf_institutions.sql depuis zlecaf_institutions.json.

Les institutions publiques du commerce (ministère ou direction du commerce,
chambre de commerce nationale) de chaque pays, pour que l'annuaire
d'AfroZMarket ne s'ouvre pas vide. Chaque fiche :
  - naît `publie`, `origine = 'publique'`, avec la page officielle qui l'atteste
    (`source_url`) : l'écran dit « Fiche publique, d'après le site officiel » ;
  - n'a que des contacts lus sur une source officielle (jamais de mémoire) ;
  - est rattachée au premier compte administrateur (la colonne `cree_par` est
    obligatoire) : c'est l'équipe qui la tient tant que l'organisation ne l'a
    pas reprise.

Le générateur REFUSE : un type autre que autorite_commerce / chambre_commerce,
un code pays hors des 54 pays semés par le seed 022, une fiche sans contact,
une source qui n'est pas une URL http(s), un doublon (pays, type, nom).

Usage :
    python3 generer_024_zlecaf_institutions.py
"""
from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ICI = Path(__file__).resolve().parent
SOURCE = ICI / 'zlecaf_institutions.json'
CIBLE = ICI.parent / '024_zlecaf_institutions.sql'
SEED_FILIERES = ICI.parent / '022_zlecaf_filieres.sql'

TYPES = {'autorite_commerce', 'chambre_commerce'}
URL = re.compile(r'^https?://\S+$')


def pays_connus() -> set[str]:
    texte = SEED_FILIERES.read_text(encoding='utf-8')
    return set(re.findall(r"\('([A-Z]{2})'", texte))


def lit(v: str | None) -> str:
    if v is None or str(v).strip() == '':
        return 'NULL'
    return "'" + str(v).strip().replace("'", "''") + "'"


def main() -> int:
    donnees = json.loads(SOURCE.read_text(encoding='utf-8'))
    entrees = donnees['entrees']
    connus = pays_connus()
    erreurs: list[str] = []
    vus: set[tuple[str, str, str]] = set()

    for e in entrees:
        cle = (e['iso2'], e['type_acteur'], e['nom'].strip())
        ou = f"{e['iso2']} {e['type_acteur']}"
        if e['type_acteur'] not in TYPES:
            erreurs.append(f'{ou} : type inconnu')
        if e['iso2'] not in connus:
            erreurs.append(f'{ou} : pays hors du seed 022')
        if not any((e.get(c) or '').strip() for c in ('site_web', 'telephone', 'email')):
            erreurs.append(f'{ou} : aucun contact')
        for c in ('site_web', 'source_url'):
            if e.get(c) and not URL.match(e[c]):
                erreurs.append(f'{ou} : {c} invalide')
        if not e.get('source_url'):
            erreurs.append(f'{ou} : source manquante')
        if not e.get('description', '').strip():
            erreurs.append(f'{ou} : description vide')
        if cle in vus:
            erreurs.append(f'{ou} : doublon')
        vus.add(cle)

    if erreurs:
        print('\n'.join(erreurs), file=sys.stderr)
        return 1

    entrees.sort(key=lambda e: (e['iso2'], e['type_acteur']))
    lignes = [
        '-- ════════════════════════════════════════════════════════════════════════════',
        "-- Seed 024 — AfroZMarket : institutions publiques du commerce, par pays",
        '-- ════════════════════════════════════════════════════════════════════════════',
        '-- GÉNÉRÉ par seeds/outils/generer_024_zlecaf_institutions.py depuis',
        '-- zlecaf_institutions.json : ne pas modifier à la main.',
        f"-- {len(entrees)} fiches (ministère ou direction du commerce, chambre de commerce)",
        f"-- sur {len({e['iso2'] for e in entrees})} pays, relevées le {donnees['releve_le']} sur les sites officiels.",
        "-- Les pays ou institutions sans contact officiel vérifiable sont listés dans le",
        "-- JSON (`manquants`) : rien n'y est écrit de mémoire.",
        '--',
        "-- Suppose les migrations 56 et 62 et le seed 022. Idempotent : une fiche",
        "-- publique déjà présente (pays, type, nom) n'est pas réécrite ; le back-office",
        "-- et l'organisation qui la reprend ont le dernier mot.",
        '--',
        '-- Application :',
        '--   docker exec -i uafricas_postgres psql -U uafricas -d africans_db < 024_zlecaf_institutions.sql',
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
        "        RAISE EXCEPTION 'Seed 024 : aucun compte administrateur pour tenir les fiches publiques';",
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
    print(f'{CIBLE.name} : {len(entrees)} fiches')
    return 0


if __name__ == '__main__':
    sys.exit(main())
