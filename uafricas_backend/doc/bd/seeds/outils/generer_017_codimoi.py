#!/usr/bin/env python3
"""Génère le seed 017 : proverbes et citations Codimoi.

Source de vérité : `codimoi_contenu.json` (à côté de ce script) :
    {"proverbes": [{pays, groupe_ethnique, contenu, explication, source}],
     "citations": [{auteur, pays, contenu, explication, source, source_url}]}

    python3 -I uafricas_backend/doc/bd/seeds/outils/generer_017_codimoi.py

depuis la racine du dépôt. Écrit `seeds/017_codimoi_proverbes_citations.sql`.

Les proverbes sont traditionnels (aucun droit d'auteur) et reformulés pour
UAfricas ; les citations sont courtes, attribuées et sourcées (œuvre, discours,
année : aucune citation apocryphe). Les règles des épreuves dérivées sont
vérifiées ici plutôt que découvertes à la dérivation :
  - explication de 10 à 160 caractères (forme « sens du proverbe ») ;
  - un mot de 5 lettres au moins (forme « mot manquant ») ;
  - ni le pays ni le peuple dans le texte d'un proverbe (« pays du proverbe »).
"""
import json
import re
import sys
from pathlib import Path

OUTILS = Path(__file__).resolve().parent
SEEDS = OUTILS.parent
CONTENU = OUTILS / 'codimoi_contenu.json'
# Palette des fonds de carte déjà employée par les publications Codimoi.
COULEURS = ['#8B4513', '#2D5A27', '#1E3A5F', '#6B2C5B']


def sql(t):
    return 'NULL' if t is None else "'" + str(t).replace("'", "''") + "'"


def verifier(e: dict, genre: str, noms_pays: dict) -> list:
    pb = []
    if not 10 <= len(e['explication']) <= 160:
        pb.append(f'explication de {len(e["explication"])} caractères')
    if not any(len(m) >= 5 for m in re.split(r'[^\w-]+', e['contenu'])):
        pb.append('aucun mot de 5 lettres')
    if genre == 'proverbe':
        bas = e['contenu'].lower()
        nom = noms_pays.get(e['pays'], '').lower()
        if nom and nom in bas:
            pb.append('nomme le pays')
        if e.get('groupe_ethnique') and e['groupe_ethnique'].lower() in bas:
            pb.append('nomme le peuple')
    return pb


def main():
    d = json.loads(CONTENU.read_text(encoding='utf-8'))
    noms = json.loads((OUTILS / 'noms_pays.json').read_text(encoding='utf-8')) if (OUTILS / 'noms_pays.json').exists() else {}
    erreurs, vus, lignes = [], set(), []
    for genre, cle in (('proverbe', 'proverbes'), ('citation', 'citations')):
        for i, e in enumerate(d[cle]):
            texte = re.sub(r'\s+', ' ', e['contenu']).strip()
            norm = re.sub(r'\W+', '', texte.lower())
            if norm in vus:
                erreurs.append(f'{genre} en double : {texte[:60]}')
                continue
            vus.add(norm)
            for p in verifier(e, genre, noms):
                erreurs.append(f'{genre} « {texte[:50]} » : {p}')
            couleur = COULEURS[len(lignes) % len(COULEURS)]
            pays = (f"(SELECT id FROM shared.pays WHERE code_iso2 = '{e['pays'].upper()}')" if e.get('pays') else 'NULL')
            if genre == 'proverbe':
                lignes.append(
                    "INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)\n"
                    f"SELECT 'proverbe_adage', {sql(texte)}, {sql(e['explication'])}, {pays}, {sql(e.get('groupe_ethnique'))}, "
                    f"'{couleur}', 'publie', auteur.id\n  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c "
                    f"WHERE c.contenu = {sql(texte)} AND c.deleted_at IS NULL);")
            else:
                lignes.append(
                    "INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)\n"
                    f"SELECT 'citation', {sql(texte)}, {sql(e['explication'])}, {sql(e['auteur'])}, {pays}, "
                    f"'{couleur}', 'publie', auteur.id\n  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c "
                    f"WHERE c.contenu = {sql(texte)} AND c.deleted_at IS NULL);")
    if erreurs:
        sys.exit('Arrêt :\n  ' + '\n  '.join(erreurs))

    np, nc = len(d['proverbes']), len(d['citations'])
    entete = f"""-- ============================================================================
--  CONTENU — Codimoi : {np} proverbes et {nc} citations
-- ============================================================================
--
--  GÉNÉRÉ par seeds/outils/generer_017_codimoi.py depuis
--  seeds/outils/codimoi_contenu.json : ne pas éditer à la main.
--
--  Proverbes traditionnels attribués à un peuple et à son pays principal,
--  reformulés pour UAfricas ; citations courtes, sourcées (œuvre ou discours,
--  année), aucune apocryphe. Sources dans codimoi_contenu.json.
--
--  Application (production comme local), aucune migration requise :
--    ./deploy.sh migrate uafricas_backend/doc/bd/seeds/017_codimoi_proverbes_citations.sql
--    (local : docker exec -i uafricas_postgres psql -U uafricas -d africans_db \\
--               -v ON_ERROR_STOP=1 < …/017_codimoi_proverbes_citations.sql)
--  puis, au back-office : dériver les épreuves Codimoi et les revoir.
--
--  Idempotent : une publication au texte identique n'est pas recréée.
--  Auteur : le plus ancien administrateur.
-- ============================================================================

BEGIN;

CREATE TEMP TABLE auteur ON COMMIT DROP AS
SELECT u.id FROM iam.utilisateur u
  JOIN iam.utilisateur_role ur ON ur.utilisateur_id = u.id
  JOIN iam.role r ON r.id = ur.role_id
 WHERE r.nom IN ('Super Administrateur', 'Administrateur') AND u.deleted_at IS NULL
 ORDER BY u.created_at LIMIT 1;

DO $$ BEGIN
  IF NOT EXISTS (SELECT 1 FROM auteur) THEN
    RAISE EXCEPTION 'Aucun administrateur : impossible d''attribuer les publications';
  END IF;
END $$;

"""
    (SEEDS / '017_codimoi_proverbes_citations.sql').write_text(entete + '\n\n'.join(lignes) + '\n\nCOMMIT;\n', encoding='utf-8')
    print(f'{np} proverbes, {nc} citations')


if __name__ == '__main__':
    main()
