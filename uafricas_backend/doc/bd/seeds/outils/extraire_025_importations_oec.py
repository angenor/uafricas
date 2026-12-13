#!/usr/bin/env python3
"""
Extrait, pour chaque pays d'Afrique, ce qu'il ACHÈTE AU RESTE DE L'AFRIQUE,
rangé dans les filières d'AfroZMarket : sortie `zlecaf_importations.json`,
lue ensuite par `generer_025_zlecaf_importations.py`.

Source : base BACI du CEPII (flux bilatéraux harmonisés, licence ouverte
Etalab 2.0), servie par l'API publique de l'Observatoire de la complexité
économique (OEC), nomenclature SH 2022, années 2022 à 2024.

  - importations d'un pays dont l'exportateur est un pays d'Afrique ;
  - valeurs en dollars courants, MOYENNE ANNUELLE sur les trois ans (lisse
    les à-coups d'une année) ;
  - chaque position SH à 4 chiffres est rangée dans une filière par la table
    `FILIERES` ci-dessous ; une position absente de la table est ignorée
    (bijoux, meubles, jouets… : pas des filières de la ZLECAf) ;
  - on garde toutes les filières qui pèsent au moins 0,1 million de dollars
    par an, classées : la page pays montre les premières, le guichet et les
    pages filières se servent de toutes (« le Maroc achète-t-il du cacao ? ») ;
  - pour chacune, les 3 premiers fournisseurs africains et leur part (une
    part arrondie à 0 % n'est pas gardée).

Usage (depuis ce dossier) :
  python3 extraire_025_importations_oec.py --cache /chemin/vers/cache --pays pays.txt
`pays.txt` : une ligne `ISO2|ISO3` par pays, tirée de la base :
  select distinct code_iso2||'|'||code_iso3 from marketplace.filiere_pays
  join shared.pays p on p.id = pays_id;
Les réponses de l'API sont gardées dans le cache : un rejeu ne retélécharge
rien. Le téléchargement passe par curl (l'API refuse le client de urllib).
"""
import argparse
import collections
import json
import os
import subprocess
import sys
import time

API = ("https://api-v2.oec.world/tesseract/data.jsonrecords?cube=trade_i_baci_a_22"
       "&drilldowns=Exporter+Country,HS4&measures=Trade+Value"
       "&include=Importer+Country:af{iso3};Exporter+Continent:af;Year:2022,2023,2024")
ANNEES = 3
PERIODE = "2022-2024"
SEUIL_MUSD = 0.1

# Filières ajoutées pour les importations : elles n'existent pas encore côté
# exportations (seed 022). slug → (nom, famille, icône FontAwesome).
NOUVELLES_FILIERES = {
    "cereales":                ("Céréales et farines",                       "agriculture", "wheat-awn"),
    "oleagineux":              ("Huiles et graines oléagineuses",            "agriculture", "bottle-droplet"),
    "agroalimentaire":         ("Produits alimentaires transformés",         "agriculture", "jar"),
    "boissons":                ("Boissons",                                  "agriculture", "wine-bottle"),
    "electricite":             ("Électricité",                               "energie",     "plug"),
    "fer-acier":               ("Fer, acier et ouvrages",                    "industrie",   "industry"),
    "medicaments":             ("Médicaments et produits de santé",          "industrie",   "pills"),
    "plastiques":              ("Plastiques et emballages",                  "industrie",   "box"),
    "chimie":                  ("Produits chimiques",                        "industrie",   "flask"),
    "hygiene-cosmetiques":     ("Savons, cosmétiques et hygiène",            "industrie",   "pump-soap"),
    "papier":                  ("Papier, carton et imprimés",                "industrie",   "scroll"),
    "machines":                ("Machines et équipements",                   "industrie",   "gears"),
    "materiaux-construction":  ("Verre, céramique et matériaux de construction", "industrie", "trowel-bricks"),
}

def plage(a, b):
    return [f"{i:04d}" for i in range(a, b + 1)]

def chapitre(c):
    return [f"{c:02d}{i:02d}" for i in range(1, 100)]

# Position SH à 4 chiffres → filière. L'ordre compte : une position déjà
# attribuée n'est pas réécrite par un chapitre entier posé plus bas.
REGLES = [
    # Agriculture et forêt
    ("agrumes", ["0805"]), ("anacarde", ["0801"]), ("banane", ["0803"]),
    ("arachide", ["1202", "1508"]), ("cacao", plage(1801, 1805)),
    ("cafe", ["0901", "2101"]), ("the", ["0902"]), ("vanille", ["0905"]),
    ("girofle", ["0907"]), ("caoutchouc", ["4001"]), ("coton", plage(5201, 5203)),
    ("fleurs-coupees", ["0603"]), ("gommes-resines", ["1301"]),
    ("huile-d-olive", ["1509", "1510"]), ("huile-de-palme", ["1511", "1513"]),
    ("soja", ["1201", "1507", "2304"]), ("sucre", ["1701", "1703"]),
    ("tabac", plage(2401, 2403)), ("bois", chapitre(44)),
    ("cereales", chapitre(10) + plage(1101, 1109) + ["2302"]),
    ("oleagineux", plage(1204, 1208) + ["1512", "1514", "1515", "1516", "1518", "2305", "2306"]),
    ("fruits-legumes", chapitre(7) + chapitre(8)),
    ("boissons", chapitre(22)),
    # Pêche et élevage
    ("peche", plage(301, 308) + ["1604", "1605"]),
    ("betail", plage(101, 106) + plage(201, 210) + ["1601", "1602"]),
    ("cuir", plage(4101, 4115)), ("laine", plage(5101, 5105)),
    ("agroalimentaire", chapitre(4) + ["1517", "1704", "1806"] + chapitre(19) + chapitre(20)
                        + chapitre(21) + ["2309"]),
    # Énergie et mines
    ("petrole", ["2709", "2710", "2712", "2713"]), ("gaz-naturel", ["2711"]),
    ("charbon", plage(2701, 2704)), ("electricite", ["2716"]),
    ("bauxite", ["2606"]), ("chrome", ["2610"]), ("cobalt", ["2605", "8105"]),
    ("cuivre", ["2603"] + chapitre(74)), ("diamant", ["7102"]), ("etain", ["2609"] + chapitre(80)),
    ("fer", ["2601"]), ("graphite", ["2504"]), ("manganese", ["2602"]),
    ("nickel", ["2604"] + chapitre(75)), ("or", ["7108"]), ("phosphate", ["2510", "2809"]),
    ("pierres-precieuses", ["7103"]), ("platine", ["7110"]), ("sel", ["2501"]),
    ("titane", ["2614"]), ("uranium", ["2612", "2844"]), ("zinc", ["2608"] + chapitre(79)),
    # Industrie
    ("aluminium", chapitre(76)), ("automobile", plage(8701, 8716)), ("ciment", ["2523"]),
    ("engrais", plage(3101, 3105) + ["2814"]),
    ("materiel-electrique", ["8544"] + plage(8501, 8504) + plage(8535, 8538)),
    ("fer-acier", chapitre(72) + chapitre(73)), ("medicaments", chapitre(30)),
    ("plastiques", chapitre(39)),
    ("chimie", chapitre(28) + chapitre(29) + chapitre(32) + chapitre(38)),
    ("hygiene-cosmetiques", chapitre(33) + chapitre(34) + ["9619"]),
    ("papier", chapitre(48) + chapitre(49)),
    ("materiaux-construction", chapitre(68) + chapitre(69) + chapitre(70)),
    ("textile-habillement", [c for n in range(50, 64) for c in chapitre(n)] + chapitre(64)),
    ("machines", chapitre(84) + chapitre(85) + chapitre(90)),
]

TABLE = {}
for slug, codes in REGLES:
    for code in codes:
        TABLE.setdefault(code, slug)


def telecharger(iso3, chemin):
    if os.path.exists(chemin) and os.path.getsize(chemin) > 0:
        return
    for _ in range(3):
        r = subprocess.run(["curl", "-s", "-m", "120", "-o", chemin, "-w", "%{http_code}",
                            API.format(iso3=iso3.lower())], capture_output=True, text=True)
        if r.stdout == "200":
            return
        time.sleep(5)
    sys.exit(f"téléchargement refusé pour {iso3}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--cache", required=True)
    ap.add_argument("--pays", required=True)
    ap.add_argument("--sortie", default=os.path.join(os.path.dirname(__file__), "zlecaf_importations.json"))
    a = ap.parse_args()
    os.makedirs(a.cache, exist_ok=True)

    resultat = {}
    for ligne in open(a.pays):
        if not ligne.strip():
            continue
        iso2, iso3 = ligne.strip().split("|")
        chemin = os.path.join(a.cache, f"{iso2}.raw.json")
        telecharger(iso3, chemin)
        lignes = json.load(open(chemin))["data"]

        total = 0.0
        par_filiere = collections.Counter()
        fournisseurs = collections.defaultdict(collections.Counter)
        for r in lignes:
            v = r["Trade Value"] / ANNEES
            total += v
            slug = TABLE.get(str(r["HS4 ID"])[-4:])
            if not slug:
                continue
            origine = r["Exporter Country ID"][2:].upper()  # « afciv » → « CIV »
            par_filiere[slug] += v
            fournisseurs[slug][origine] += v

        retenues = []
        for slug, v in par_filiere.most_common():
            if v / 1e6 < SEUIL_MUSD:
                break
            tops = fournisseurs[slug].most_common(3)
            retenues.append({
                "filiere": slug,
                "valeur_musd": round(v / 1e6, 1),
                "fournisseurs": [{"iso3": o, "part": round(100 * x / v)} for o, x in tops
                                 if round(100 * x / v) >= 1],
            })
        resultat[iso2] = {"total_afrique_musd": round(total / 1e6, 1), "importations": retenues}

    sortie = {
        "source": "BACI (CEPII), via l'API de l'OEC (oec.world), nomenclature SH 2022",
        "periode": PERIODE,
        "releve_le": time.strftime("%Y-%m-%d"),
        "nouvelles_filieres": {k: {"nom": n, "famille": f, "icone": i}
                               for k, (n, f, i) in NOUVELLES_FILIERES.items()},
        "pays": dict(sorted(resultat.items())),
    }
    json.dump(sortie, open(a.sortie, "w"), ensure_ascii=False, indent=1)
    print(f"{len(resultat)} pays → {a.sortie}")


if __name__ == "__main__":
    main()
