#!/usr/bin/env python3
"""
Génère seeds/023_jeu_langues_alliances.sql (migration 60) depuis :
  • outils/langues_afrique.json        → « Langue d'Afrique » (pays_multiples)
  • outils/alliances_plaisanterie.json → « Alliances à plaisanterie » (choix_multiples)

Les épreuves naissent `candidate` : elles passent par la file de revue
(/admin/activites/revue) avant d'être jouées, parce que certaines listes de
pays et certaines alliances reposent sur une source unique (voir les `notes`
de chaque JSON).

Idempotent : une épreuve déjà semée (même module, même énoncé) n'est pas
réécrite au rejeu ; la revue a le dernier mot. Les codes pays sont vérifiés
contre shared.pays : le seed échoue plutôt que de semer une liste tronquée.

Usage : python3 generer_023_langues_alliances.py
"""
import json
import random
from pathlib import Path

ICI = Path(__file__).resolve().parent
SORTIE = ICI.parent / "023_jeu_langues_alliances.sql"

AFRIQUE = set(
    "dz ao bj bw bf bi cv cm cf td km cg cd ci dj eg gq er sz et ga gm gh gn gw ke ls lr ly mg mw ml "
    "mr mu ma mz na ne ng rw st sn sc sl so za ss sd tz tg tn ug zm zw eh".split()
)


def q(texte: str) -> str:
    return "'" + texte.replace("'", "''") + "'"


def tableau_texte(valeurs) -> str:
    return "ARRAY[" + ", ".join(q(v) for v in valeurs) + "]::text[]"


def de_qui(nom: str) -> str:
    """« les Sérères » → « des Sérères », « le peuple X » → « du peuple X »."""
    for article, contracte in (("les ", "des "), ("le ", "du "), ("la ", "de la "), ("l'", "de l'")):
        if nom.startswith(article):
            return contracte + nom[len(article):]
    return "de " + nom


def langues(lignes: list[str]) -> int:
    donnees = json.loads((ICI / "langues_afrique.json").read_text())
    valeurs = []
    for l in donnees["langues"]:
        requis, toleres = l["requis"], l["toleres"]
        inconnus = (set(requis) | set(toleres)) - AFRIQUE
        assert not inconnus, f"{l['slug']} : codes inconnus {inconnus}"
        assert not set(requis) & set(toleres), f"{l['slug']} : pays dans les deux listes"
        if len(requis) < 2:
            # Un seul pays requis : ce serait une question « carte » ordinaire.
            print(f"écartée : {l['slug']} (un seul pays requis)")
            continue
        difficulte = 1 if len(requis) <= 3 else 2 if len(requis) <= 8 else 3
        enonce = f"Dans quels pays d'Afrique parle-t-on {l['nom']} ?"
        valeurs.append(
            f"    -- {l['slug']} : " + " ; ".join(l["sources"]) + "\n"
            f"    ({q(enonce)}, {tableau_texte(requis)}, {tableau_texte(toleres)}, "
            f"{q(l['explication'])}, {difficulte})"
        )
    lignes += [
        "-- ── Langue d'Afrique ───────────────────────────────────────────────",
        "-- " + donnees["critere"],
        "INSERT INTO jeu.epreuve (module_code, enonce, type_reponse, propositions, pays_requis_ids,",
        "                         pays_toleres_ids, explication, difficulte, theme, origine, etat)",
        "SELECT 'langues', v.enonce, 'pays_multiples', ARRAY[]::text[],",
        "       ARRAY(SELECT p.id FROM shared.pays p WHERE LOWER(p.code_iso2) = ANY(v.requis)),",
        "       ARRAY(SELECT p.id FROM shared.pays p WHERE LOWER(p.code_iso2) = ANY(v.toleres)),",
        "       v.explication, v.difficulte, 'langues', 'saisie', 'candidate'",
        "  FROM (VALUES",
        ",\n".join(valeurs),
        "  ) AS v(enonce, requis, toleres, explication, difficulte)",
        " WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve e",
        "                    WHERE e.module_code = 'langues' AND e.enonce = v.enonce);",
        "",
    ]
    return len(valeurs)


def alliances(lignes: list[str]) -> int:
    fichier = ICI / "alliances_plaisanterie.json"
    if not fichier.exists():
        return 0
    donnees = json.loads(fichier.read_text())
    valeurs = []
    for p in donnees["peuples"]:
        allies = [a["nom"] for a in p["allies"]][:3]
        leurres = [l for l in p["leurres"] if l not in allies][: 5 - len(allies)]
        assert allies and leurres, f"{p['slug']} : il faut au moins un allié et un leurre"
        assert len(allies) + len(leurres) >= 3, f"{p['slug']} : moins de trois propositions"
        assert set(p["pays"]) <= AFRIQUE, f"{p['slug']} : pays inconnu"
        # Mélange STABLE (graine = slug) : la clé d'une proposition est son rang
        # stocké, elle ne doit pas suivre l'ordre « alliés d'abord ».
        propositions = allies + leurres
        random.Random(p["slug"]).shuffle(propositions)
        solution = sorted(propositions.index(a) + 1 for a in allies)
        enonce = f"Qui sont les alliés à plaisanterie {de_qui(p['nom'])} ?"
        sources = sorted({s for a in p["allies"] for s in a["sources"]})
        valeurs.append(
            f"    -- {p['slug']} : " + " ; ".join(sources) + "\n"
            f"    ({q(enonce)}, {tableau_texte(propositions)}, "
            f"ARRAY[{', '.join(map(str, solution))}]::smallint[], {q(p['pays'][0])}, "
            f"{q(p['explication'])}, {1 if len(allies) == 1 else 2})"
        )
    lignes += [
        "-- ── Alliances à plaisanterie ───────────────────────────────────────",
        "-- " + donnees["presentation"],
        "INSERT INTO jeu.epreuve (module_code, enonce, type_reponse, propositions, solution, pays_id,",
        "                         explication, difficulte, theme, origine, etat)",
        "SELECT 'alliances', v.enonce, 'choix_multiples', v.propositions, v.solution,",
        "       (SELECT p.id FROM shared.pays p WHERE LOWER(p.code_iso2) = v.pays),",
        "       v.explication, v.difficulte, 'societe', 'saisie', 'candidate'",
        "  FROM (VALUES",
        ",\n".join(valeurs),
        "  ) AS v(enonce, propositions, solution, pays, explication, difficulte)",
        " WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve e",
        "                    WHERE e.module_code = 'alliances' AND e.enonce = v.enonce);",
        "",
    ]
    return len(valeurs)


def main() -> None:
    lignes = [
        "-- ============================================================================",
        "-- 023 — « Langue d'Afrique » et « Alliances à plaisanterie » (migration 60)",
        "-- GÉNÉRÉ par outils/generer_023_langues_alliances.py : ne pas modifier à la main.",
        "-- Les épreuves naissent `candidate` : à revoir sur /admin/activites/revue.",
        "-- ============================================================================",
        "",
        "BEGIN;",
        "",
        "-- Les 55 pays doivent exister : sans eux, une liste serait semée tronquée.",
        "DO $$ BEGIN",
        "  IF (SELECT COUNT(*) FROM shared.pays WHERE LOWER(code_iso2) = ANY(" + tableau_texte(sorted(AFRIQUE)) + ")) <> 55 THEN",
        "    RAISE EXCEPTION 'shared.pays ne contient pas les 55 pays d''Afrique';",
        "  END IF;",
        "END $$;",
        "",
    ]
    n_langues = langues(lignes)
    n_alliances = alliances(lignes)
    lignes += ["COMMIT;", ""]
    SORTIE.write_text("\n".join(lignes))
    print(f"{SORTIE.name} : {n_langues} langues, {n_alliances} peuples")


if __name__ == "__main__":
    main()
