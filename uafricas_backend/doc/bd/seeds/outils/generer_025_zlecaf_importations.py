#!/usr/bin/env python3
"""
Génère seeds/025_zlecaf_importations.sql depuis zlecaf_importations.json
(produit par extraire_025_importations_oec.py).

Le SQL :
  - ajoute les filières d'importation absentes (céréales, médicaments…) ;
  - REMPLACE, pour chaque pays du fichier, ses importations semées : les
    chiffres sont une mesure, pas une saisie éditoriale, un nouveau relevé
    efface donc l'ancien ;
  - refuse tout code pays ou slug de filière inconnu (le bloc DO échoue).
Suppose la migration 64 et le seed 022.

Usage : python3 generer_025_zlecaf_importations.py
"""
import json
import os

ICI = os.path.dirname(os.path.abspath(__file__))
SORTIE = os.path.join(ICI, "..", "025_zlecaf_importations.sql")


def q(s):
    return "'" + str(s).replace("'", "''") + "'"


def main():
    d = json.load(open(os.path.join(ICI, "zlecaf_importations.json")))
    l = []
    l.append("-- " + "═" * 76)
    l.append("-- Seed 025 — AfroZMarket : ce que chaque pays achète au reste de l'Afrique")
    l.append("-- " + "═" * 76)
    l.append("-- GÉNÉRÉ par seeds/outils/generer_025_zlecaf_importations.py : ne pas modifier")
    l.append("-- à la main. Suppose la migration 64 et le seed 022. Rejouable.")
    l.append("--")
    l.append(f"-- Source : {d['source']}, période {d['periode']}, relevé le {d['releve_le']}.")
    l.append("-- Importations dont l'exportateur est un pays d'Afrique, moyenne annuelle,")
    l.append("-- rangées en filières (table SH → filière dans extraire_025_importations_oec.py).")
    l.append("")
    l.append("BEGIN;")
    l.append("")
    l.append("INSERT INTO marketplace.filiere (slug, nom, famille, icone) VALUES")
    nf = d["nouvelles_filieres"]
    l.append(",\n".join(f"    ({q(k)}, {q(v['nom'])}, {q(v['famille'])}, {q(v['icone'])})" for k, v in nf.items()))
    l.append("ON CONFLICT (slug) DO NOTHING;")
    l.append("")
    l.append("CREATE TEMP TABLE _import (iso2 CHAR(2), slug TEXT, rang SMALLINT, valeur NUMERIC, fournisseurs JSONB) ON COMMIT DROP;")
    l.append("INSERT INTO _import VALUES")
    rangs = []
    for iso2, p in d["pays"].items():
        for i, imp in enumerate(p["importations"], 1):
            rangs.append(f"    ({q(iso2)}, {q(imp['filiere'])}, {i}, {imp['valeur_musd']}, {q(json.dumps(imp['fournisseurs']))}::jsonb)")
    l.append(",\n".join(rangs) + ";")
    l.append("")
    l.append("DO $$")
    l.append("DECLARE inconnu TEXT;")
    l.append("BEGIN")
    l.append("    SELECT string_agg(DISTINCT i.iso2, ', ') INTO inconnu FROM _import i")
    l.append("    LEFT JOIN shared.pays p ON p.code_iso2 = i.iso2 WHERE p.id IS NULL;")
    l.append("    IF inconnu IS NOT NULL THEN RAISE EXCEPTION 'Pays inconnus : %', inconnu; END IF;")
    l.append("    SELECT string_agg(DISTINCT i.slug, ', ') INTO inconnu FROM _import i")
    l.append("    LEFT JOIN marketplace.filiere f ON f.slug = i.slug WHERE f.id IS NULL;")
    l.append("    IF inconnu IS NOT NULL THEN RAISE EXCEPTION 'Filières inconnues : %', inconnu; END IF;")
    l.append("    SELECT string_agg(DISTINCT e->>'iso3', ', ') INTO inconnu")
    l.append("    FROM _import i, jsonb_array_elements(i.fournisseurs) e")
    l.append("    LEFT JOIN shared.pays p ON p.code_iso3 = e->>'iso3' WHERE p.id IS NULL;")
    l.append("    IF inconnu IS NOT NULL THEN RAISE EXCEPTION 'Fournisseurs inconnus : %', inconnu; END IF;")
    l.append("END $$;")
    l.append("")
    l.append("DELETE FROM marketplace.importation_pays ip USING shared.pays p")
    l.append("WHERE p.id = ip.pays_id AND p.code_iso2 IN (SELECT DISTINCT iso2 FROM _import);")
    l.append("")
    l.append("INSERT INTO marketplace.importation_pays (pays_id, filiere_id, rang, valeur_musd, periode, fournisseurs)")
    l.append(f"SELECT p.id, f.id, i.rang, i.valeur, {q(d['periode'])}, i.fournisseurs")
    l.append("FROM _import i")
    l.append("JOIN shared.pays p ON p.code_iso2 = i.iso2")
    l.append("JOIN marketplace.filiere f ON f.slug = i.slug;")
    l.append("")
    l.append("COMMIT;")
    open(SORTIE, "w").write("\n".join(l) + "\n")
    print(f"{len(rangs)} importations, {len(d['pays'])} pays → {SORTIE}")


if __name__ == "__main__":
    main()
