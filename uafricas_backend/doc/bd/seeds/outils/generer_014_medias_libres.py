#!/usr/bin/env python3
"""
Génère le seed 014 (épreuves à média libre) depuis la médiathèque du jeu.

    python3 -I uafricas_backend/doc/bd/seeds/outils/generer_014_medias_libres.py

Entrées :
  - uafricas_frontend/public/medias-jeu/catalogue.json (licence, pays, description)
  - pays_afrique.tsv, à côté de ce script (ISO2 → nom, exporté de shared.pays)

Sorties, dans uafricas_backend/doc/bd/seeds/ :
  - 014_jeu_medias_libres.sql : les épreuves (idempotent)
  - 014_jeu_medias_libres.tsv : fichier source → nom opaque, lu par le .sh
  - le script 014_jeu_medias_libres.sh est écrit à la main, il ne change pas.

Les noms de fichiers servis sont OPAQUES (uuid5 du chemin source) : le nom
d'origine (`et-lalibela.jpg`) donnerait la réponse avec la question.
Déterministe : relancer le script produit exactement les mêmes fichiers.
"""
import json
import random
import uuid
from pathlib import Path

ICI = Path(__file__).resolve().parent
RACINE = ICI.parents[4]  # dépôt
CATALOGUE = RACINE / 'uafricas_frontend/public/medias-jeu/catalogue.json'
SORTIE_SQL = ICI.parent / '014_jeu_medias_libres.sql'
SORTIE_TSV = ICI.parent / '014_jeu_medias_libres.tsv'

# Espace de noms fixe : il rend les noms opaques reproductibles.
ESPACE = uuid.UUID('6f1d2c84-3b7e-4f5a-9a51-0c2e8d7b4a19')
DOSSIER_SERVI = '/uploads/jeu/medias-libres'

PAYS = dict(l.split('\t') for l in (ICI / 'pays_afrique.tsv').read_text(encoding='utf-8').splitlines() if l.strip())
CAT = json.loads(CATALOGUE.read_text(encoding='utf-8'))
REGION = {m['pays_iso2']: m['region'] for m in CAT if m['type'] == 'drapeau'}

# Lieux qui touchent plusieurs pays : ces pays ne servent jamais de leurre, et
# la variante « carte » est omise (désigner le voisin serait compté faux).
EXCLUS = {
    'sites/zm-chutes-victoria.jpg': {'ZW'},
    'sites/mw-lac-malawi.jpg': {'MZ', 'TZ'},
    'sites/cd-rapides-fleuve-congo.jpg': {'CG'},
    'sites/tz-kilimandjaro.jpg': {'KE'},
    'sites/bw-delta-okavango.jpg': {'NA', 'AO'},
}
# Photos de faune : on demande où la photo a été prise, pas où « se trouve ce lieu ».
FAUNE = {'sites/tz-serengeti-lion.jpg', 'sites/ke-masai-mara-zebres.jpg',
         'sites/ug-bwindi-gorille.jpg', 'sites/ga-elephants-lope.jpg'}
# Les plus connus : difficulté 1.
FACILES = {'sites/eg-pyramides-gizeh.jpg', 'sites/eg-sphinx-gizeh.jpg', 'sites/tz-kilimandjaro.jpg',
           'sites/zm-chutes-victoria.jpg', 'sites/ml-mosquee-djenne.jpg', 'sites/ma-medina-fes.jpg',
           'sites/za-table-mountain.jpg', 'sites/mg-allee-baobabs.jpg'}

# Questions de culture : réponse, puis réserve de leurres.
CULTURE = {
    'culture/kora.jpg': ('Quel est cet instrument ?', 'Kora', ['Balafon', 'Ngoni', 'Mbira', 'Djembé', 'Valiha']),
    'culture/balafon.jpg': ('Quel est cet instrument ?', 'Balafon', ['Kora', 'Mbira', 'Djembé', 'Valiha', 'Tambour d\'aisselle']),
    'culture/djembe.jpg': ('Quel est cet instrument ?', 'Djembé', ['Tambour d\'aisselle', 'Balafon', 'Sabar', 'Bougarabou']),
    'culture/mbira.jpg': ('Quel est cet instrument ?', 'Mbira', ['Kora', 'Balafon', 'Valiha', 'Ngoni']),
    'culture/talking-drum.jpg': ('Quel est cet instrument ?', 'Tambour d\'aisselle (tambour parlant)', ['Djembé', 'Sabar', 'Balafon', 'Mbira']),
    'culture/attieke.jpg': ('Quel est ce plat ?', 'Attiéké', ['Fufu', 'Couscous', 'Thiéboudienne', 'Riz jollof', 'Ugali']),
    'culture/injera.jpg': ('Comment s\'appelle cette grande galette ?', 'Injera', ['Msemen', 'Chapati', 'Kisra', 'Fufu']),
    'culture/jollof.jpg': ('Quel est ce plat ?', 'Riz jollof', ['Thiéboudienne', 'Attiéké', 'Couscous', 'Mafé']),
    'culture/thieboudienne.jpg': ('Quel est ce plat ?', 'Thiéboudienne', ['Riz jollof', 'Mafé', 'Attiéké', 'Yassa']),
    'culture/kente.jpg': ('Comment s\'appelle ce tissu ?', 'Kente', ['Bogolan', 'Kanga', 'Ndop', 'Faso Dan Fani']),
    'culture/bogolan.jpg': ('Comment s\'appelle ce tissu ?', 'Bogolan', ['Kente', 'Kanga', 'Ndop', 'Faso Dan Fani']),
    'culture/masque-senoufo.jpg': ('De quel peuple vient ce masque ?', 'Sénoufo', ['Dogon', 'Baoulé', 'Fang', 'Bwa']),
}
INSTRUMENTS = ['Kora', 'Balafon', 'Djembé', 'Mbira', 'Tambour parlant']
SONS = {
    'sons/kora-metro.m4a': ('afripulse', 'Quel instrument entendez-vous ?', 'Kora', INSTRUMENTS),
    'sons/balafon-senoufo.ogg': ('afripulse', 'Quel instrument entendez-vous ?', 'Balafon', INSTRUMENTS),
    'sons/djembe-accompagnement.ogg': ('afripulse', 'Quel instrument entendez-vous ?', 'Djembé', INSTRUMENTS),
    'sons/djembe-boucle.mp3': ('afripulse', 'Quel instrument entendez-vous ?', 'Djembé', INSTRUMENTS),
    'sons/mbira.mp3': ('afripulse', 'Quel instrument entendez-vous ?', 'Mbira', INSTRUMENTS),
    'sons/talking-drum.ogg': ('afripulse', 'Quel instrument entendez-vous ?', 'Tambour parlant', INSTRUMENTS),
}
LANGUES = ['Swahili', 'Yoruba', 'Wolof', 'Lingala', 'Haoussa', 'Amharique', 'Zoulou']
for f, langue in [('sons/langue-swahili-mfalme.ogg', 'Swahili'), ('sons/langue-swahili-nyoka.ogg', 'Swahili'),
                  ('sons/langue-yoruba-oruko.ogg', 'Yoruba'), ('sons/langue-wolof-jigeen.ogg', 'Wolof'),
                  ('sons/langue-lingala-matondo.wav', 'Lingala'), ('sons/langue-lingala-nalingi-yo.wav', 'Lingala'),
                  ('sons/langue-haoussa-afirka.ogg', 'Haoussa'), ('sons/langue-amharique-question.wav', 'Amharique')]:
    SONS[f] = ('afrolang', 'Quelle langue entendez-vous ?', langue, LANGUES)
AMBIANCES = {'sons/ambiance-souks-marrakech.mp3': 'MA', 'sons/ambiance-marche-diafarabe.m4a': 'ML'}


def opaque(fichier: str) -> str:
    ext = '.mp3' if fichier.startswith('sons/') else '.jpg'
    return f'{uuid.uuid5(ESPACE, fichier)}{ext}'


def sql(t):
    return 'NULL' if t is None else "'" + str(t).replace("'", "''") + "'"


def tableau(v):
    return 'ARRAY[' + ', '.join(sql(x) for x in v) + ']::text[]'


def credit(m):
    nature = 'Son' if m['type'] == 'son' else 'Photo'
    auteur = m['auteur'].strip().rstrip('.')
    return f"{nature} : {auteur} · {m['licence']}"[:300]


def melange(rng, bonne, reserve, n=4):
    """La bonne réponse et n-1 leurres, mélangés ; renvoie (propositions, rang 1-based)."""
    leurres = [x for x in reserve if x != bonne]
    rng.shuffle(leurres)
    props = [bonne] + leurres[: n - 1]
    rng.shuffle(props)
    return props, props.index(bonne) + 1


def leurres_pays(rng, iso, exclus):
    region = REGION.get(iso)
    proches = [p for p, r in REGION.items() if r == region and p != iso and p not in exclus and p in PAYS]
    loin = [p for p in REGION if REGION[p] != region and p not in exclus and p in PAYS]
    rng.shuffle(proches)
    rng.shuffle(loin)
    return (proches + loin)[:3]


lignes = []   # (module, enonce, type, media_type, fichier, props, bonne, pays_iso, reponse_iso, explication, difficulte, theme, credit, source)
copies = []

for m in CAT:
    f = m['fichier']
    rng = random.Random(f)  # un tirage stable par fichier
    if m['type'] == 'site':
        iso = m['pays_iso2']
        exclus = EXCLUS.get(f, set())
        enonce = 'Dans quel pays a été prise cette photo ?' if f in FAUNE else 'Dans quel pays se trouve ce lieu ?'
        isos = [iso] + leurres_pays(rng, iso, exclus)
        rng.shuffle(isos)
        diff = 1 if f in FACILES else 2
        lignes.append(('afripulse', enonce, 'choix', 'image', f, [PAYS[i] for i in isos], isos.index(iso) + 1,
                       iso, None, m['description_fr'], diff, 'Sites et paysages', credit(m), m['url_source']))
        if f not in EXCLUS:
            enonce_carte = ('Désignez sur la carte le pays où a été prise cette photo.' if f in FAUNE
                            else 'Désignez sur la carte le pays de ce lieu.')
            lignes.append(('afripulse', enonce_carte, 'carte', 'image', f, [], None,
                           iso, iso, m['description_fr'], min(diff + 1, 3), 'Sites et paysages', credit(m), m['url_source']))
        copies.append(f)
    elif m['type'] == 'culture' and f in CULTURE:
        enonce, bonne, reserve = CULTURE[f]
        props, rang = melange(rng, bonne, reserve)
        lignes.append(('afripulse', enonce, 'choix', 'image', f, props, rang, m['pays_iso2'], None,
                       m['description_fr'], 3 if 'masque' in f else 2, 'Cultures', credit(m), m['url_source']))
        copies.append(f)
    elif m['type'] == 'son' and f in SONS:
        module, enonce, bonne, reserve = SONS[f]
        props, rang = melange(rng, bonne, reserve)
        lignes.append((module, enonce, 'choix', 'audio', f, props, rang, m['pays_iso2'], None,
                       m['description_fr'], 2, 'Langues' if module == 'afrolang' else 'Musiques', credit(m), m['url_source']))
        copies.append(f)
    elif m['type'] == 'son' and f in AMBIANCES:
        iso = AMBIANCES[f]
        isos = [iso] + leurres_pays(rng, iso, set())
        rng.shuffle(isos)
        lignes.append(('afripulse', 'Dans quel pays a été enregistrée cette ambiance de marché ?', 'choix', 'audio', f,
                       [PAYS[i] for i in isos], isos.index(iso) + 1, iso, None, m['description_fr'], 3,
                       'Ambiances', credit(m), m['url_source']))
        copies.append(f)

valeurs = []
for (module, enonce, typ, mtype, f, props, bonne, iso, rep_iso, expl, diff, theme, cred, src) in lignes:
    valeurs.append(
        f"    ({sql(module)}, {sql(enonce)}, {sql(typ)}, {sql(mtype)}, {sql(DOSSIER_SERVI + '/' + opaque(f))}, "
        f"{tableau(props)}, {bonne if bonne is not None else 'NULL::smallint'}, {sql(iso)}, {sql(rep_iso)}, "
        f"{sql(expl)}, {diff}, {sql(theme)}, {sql(cred)}, {sql(src)})")

entete = f"""-- ============================================================================
--  CONTENU — ÉPREUVES À MÉDIA LIBRE (photos, sons) — {len(lignes)} épreuves
-- ============================================================================
--
--  GÉNÉRÉ par seeds/outils/generer_014_medias_libres.py depuis
--  uafricas_frontend/public/medias-jeu/catalogue.json. Ne pas éditer à la main :
--  corriger le catalogue ou le générateur, puis relancer.
--
--  Médias : Wikimedia Commons, Openverse, Freesound (domaine public, CC0,
--  CC BY, CC BY-SA), licence vérifiée fichier par fichier (medias-jeu/LICENCES.md).
--  Chaque épreuve porte son crédit (migration 46), montré à la correction.
--
--  Les fichiers sont servis sous {DOSSIER_SERVI}/<uuid>.<ext> : nom OPAQUE,
--  métadonnées retirées. Les copier AVANT d'appliquer ce seed :
--
--    uafricas_backend/doc/bd/seeds/014_jeu_medias_libres.sh <dossier uploads>
--
--  Épreuves `jouable` d'emblée (faits géographiques et culturels tirés des
--  descriptions vérifiées) ; on peut en retirer depuis /admin/activites/revue.
--  Applicable en production comme en local (aucun compte, aucun UUID en dur) ;
--  idempotent : une épreuve dont le média et le type existent déjà n'est pas
--  réinsérée. Suppose la migration 46.
--
--    ./deploy.sh migrate uafricas_backend/doc/bd/seeds/014_jeu_medias_libres.sql
--    docker exec -i uafricas_postgres psql -U uafricas -d africans_db \\
--      -v ON_ERROR_STOP=1 < uafricas_backend/doc/bd/seeds/014_jeu_medias_libres.sql
-- ============================================================================

BEGIN;

INSERT INTO jeu.epreuve (module_code, enonce, type_reponse, media_type, media_url, propositions,
                         bonne_reponse, pays_id, reponse_pays_id, explication, difficulte, theme,
                         media_credit, media_source_url, origine, etat)
SELECT v.module, v.enonce, v.type_reponse, v.media_type, v.media_url, v.propositions,
       v.bonne, p.id, rp.id, v.explication, v.difficulte, v.theme,
       v.credit, v.source, 'saisie', 'jouable'
  FROM (VALUES
"""
pied = """
  ) AS v(module, enonce, type_reponse, media_type, media_url, propositions, bonne, pays_iso,
         reponse_iso, explication, difficulte, theme, credit, source)
  LEFT JOIN shared.pays p  ON upper(p.code_iso2)  = v.pays_iso
  LEFT JOIN shared.pays rp ON upper(rp.code_iso2) = v.reponse_iso
 WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve e
                    WHERE e.media_url = v.media_url AND e.type_reponse = v.type_reponse);

-- Garde : une épreuve « carte » sans pays résolu violerait ck_epreuve_pays_si_carte ;
-- un pays d'épreuve introuvable n'est pas bloquant, mais il est signalé.
DO $$
DECLARE manquants int;
BEGIN
  SELECT count(*) INTO manquants FROM jeu.epreuve
   WHERE media_url LIKE '/uploads/jeu/medias-libres/%' AND pays_id IS NULL AND theme IN ('Sites et paysages', 'Ambiances');
  IF manquants > 0 THEN
    RAISE WARNING '% épreuve(s) de lieu sans pays résolu : vérifier shared.pays.code_iso2', manquants;
  END IF;
END $$;

COMMIT;
"""
SORTIE_SQL.write_text(entete + ',\n'.join(valeurs) + pied, encoding='utf-8')
SORTIE_TSV.write_text(''.join(f'{f}\t{opaque(f)}\n' for f in sorted(set(copies))), encoding='utf-8')
print(f'{len(lignes)} épreuves, {len(set(copies))} fichiers → {SORTIE_SQL.name}, {SORTIE_TSV.name}')
