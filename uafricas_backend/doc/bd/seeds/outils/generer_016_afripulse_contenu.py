#!/usr/bin/env python3
"""Génère le seed 016 : sites, recettes et personnalités des 55 fiches pays.

Source de vérité : `afripulse_contenu.json` (à côté de ce script), un objet par
pays, textes rédigés pour UAfricas et photos libres de Wikimedia Commons.

    python3 -I uafricas_backend/doc/bd/seeds/outils/generer_016_afripulse_contenu.py

depuis la racine du dépôt. Le script :
  1. télécharge chaque photo Commons absente (vignette 1280 px, 800 px pour un
     portrait), la convertit en JPEG par `sips` (macOS) dans `uafricas_frontend/public/medias-afripulse/`, et relève son
     auteur, sa licence et sa page dans l'API Commons ;
  2. écrit `medias-afripulse/catalogue.json` et `LICENCES.md` ;
  3. écrit `seeds/016_afripulse_contenu.{sql,tsv}`.

Une photo déjà référencée par `medias-jeu/catalogue.json` (`"catalogue": …`)
est reprise avec son crédit, sans téléchargement. Rejouable : un fichier déjà
téléchargé n'est pas retéléchargé, mais son crédit est relu.

Licences admises : domaine public, CC0, CC BY, CC BY-SA. Tout le reste arrête
le script.
"""
import html
import json
import re
import subprocess
import sys
import time
import urllib.parse
import urllib.error
import urllib.request
import uuid
from pathlib import Path

RACINE = Path(__file__).resolve().parents[5]
OUTILS = Path(__file__).resolve().parent
SEEDS = OUTILS.parent
CONTENU = OUTILS / 'afripulse_contenu.json'
MEDIAS_JEU = RACINE / 'uafricas_frontend/public/medias-jeu'
MEDIAS = RACINE / 'uafricas_frontend/public/medias-afripulse'
DOSSIER_SERVI = '/uploads/opportunite-afrique/photos'
ESPACE = uuid.UUID('7c1f0e2a-5d43-4b8e-9a61-3e2d8b5f4c17')
AGENT = 'uafricas-seed/1.0 (contenu libre des fiches pays)'

CAT_JEU = {m['fichier']: m for m in json.loads((MEDIAS_JEU / 'catalogue.json').read_text(encoding='utf-8'))}

SOUS_TYPES = {'plage', 'monument', 'relief_naturel', 'parc_naturel', 'mosquee', 'eglise', 'pont',
              'mer_riviere', 'site_naturel', 'immeuble_edifice'}
DOMAINES = {'politique', 'artiste_musicien', 'artiste_autre', 'sportif', 'entrepreneur',
            'scientifique', 'militaire_historique'}

# Objets DÉJÀ en base (seeds 98 et 015) qui n'ont pas de photo, ou une photo
# factice (`test-jeu-*.jpg`) : on leur donne une vraie photo de la médiathèque.
PHOTOS_EXISTANTS = [
    ('site', 'SN', 'Île de Gorée', 'sites/sn-ile-de-goree.jpg'),
    ('site', 'SN', 'Lac Rose (Retba)', 'sites/sn-lac-retba.jpg'),
    ('site', 'ML', 'Grande mosquée de Djenné', 'sites/ml-mosquee-djenne.jpg'),
    ('site', 'ML', 'Tombouctou', 'sites/ml-tombouctou-djingareyber.jpg'),
    ('site', 'ZW', 'Grand Zimbabwe', 'sites/zw-grand-zimbabwe.jpg'),
    ('site', 'ET', 'Églises rupestres de Lalibela', 'sites/et-lalibela.jpg'),
    ('site', 'CM', 'Mont Cameroun', 'sites/cm-mont-cameroun.jpg'),
    ('site', 'CI', 'Basilique Notre-Dame de la Paix', 'sites/ci-basilique-yamoussoukro.jpg'),
    ('site', 'ZA', 'Montagne de la Table', 'sites/za-table-mountain.jpg'),
    ('recette', 'SN', 'Thiéboudienne', 'culture/thieboudienne.jpg'),
    ('recette', 'CI', 'Attiéké poisson braisé', 'culture/attieke.jpg'),
]
# Une photo existante n'est remplacée que si elle est absente ou factice.
FACTICES = ("'/uploads/opportunite-afrique/photos/test-jeu-site.jpg', "
            "'/uploads/opportunite-afrique/photos/test-jeu-plat.jpg', "
            "'/uploads/opportunite-afrique/photos/introuvable.jpg'")


def sql(t):
    return 'NULL' if t is None else "'" + str(t).replace("'", "''") + "'"


def sql_tab(liste):
    return 'ARRAY[' + ', '.join(sql(x) for x in liste) + ']::text[]' if liste else "'{}'::text[]"


def slug(t: str) -> str:
    import unicodedata
    t = unicodedata.normalize('NFKD', t).encode('ascii', 'ignore').decode().lower()
    return re.sub(r'[^a-z0-9]+', '-', t).strip('-')[:60]


def sans_html(t: str) -> str:
    t = re.sub(r'<[^>]+>', ' ', t or '')
    return re.sub(r'\s+', ' ', html.unescape(t)).strip()


def licence_admise(l: str) -> bool:
    l = l.lower()
    if any(x in l for x in ('nc', 'nd', 'fair use', 'non-commercial', 'noderiv')):
        return False
    return l.startswith(('cc by', 'cc0', 'cc-by')) or 'public domain' in l or 'domaine public' in l or l in ('pd', 'cc0')


def api_commons(fichier: str, largeur: int) -> dict:
    titre = fichier if fichier.startswith('File:') else 'File:' + fichier
    q = urllib.parse.urlencode({'action': 'query', 'format': 'json', 'prop': 'imageinfo',
                                'iiprop': 'url|size|extmetadata', 'iiurlwidth': largeur, 'titles': titre})
    req = urllib.request.Request('https://commons.wikimedia.org/w/api.php?' + q, headers={'User-Agent': AGENT})
    for essai in range(6):
        try:
            with urllib.request.urlopen(req, timeout=30) as r:
                page = next(iter(json.load(r)['query']['pages'].values()))
            break
        except urllib.error.HTTPError as e:
            if e.code != 429 or essai == 5:
                raise
            time.sleep(10 * (essai + 1))   # limite de débit de Wikimedia
    time.sleep(1)
    if 'imageinfo' not in page:
        raise ValueError(f'Fichier Commons introuvable : {titre}')
    ii = page['imageinfo'][0]
    meta = ii.get('extmetadata', {})
    licence = sans_html(meta.get('LicenseShortName', {}).get('value', ''))
    if not licence_admise(licence):
        raise ValueError(f'Licence refusée ({licence!r}) : {titre}')
    if licence.lower() in ('public domain', 'pd'):
        licence = 'Domaine public'
    auteur = sans_html(meta.get('Artist', {}).get('value', '')) or 'Auteur inconnu'
    if len(auteur) > 120:
        auteur = auteur[:117] + '…'
    return {'url': ii.get('thumburl') or ii['url'], 'largeur': ii['width'], 'auteur': auteur,
            'licence': licence, 'page': ii['descriptionurl']}


def telecharger(url: str, chemin: Path):
    req = urllib.request.Request(url, headers={'User-Agent': AGENT})
    for essai in range(4):
        try:
            with urllib.request.urlopen(req, timeout=60) as r:
                donnees = r.read()
            break
        except urllib.error.HTTPError as e:
            if e.code != 429 or essai == 3:
                raise
            time.sleep(10 * (essai + 1))
    if not donnees.startswith((b'\xff\xd8', b'\x89PNG', b'II*', b'MM\x00*')):
        raise ValueError(f'Pas une image JPEG/PNG/TIFF : {url}')
    chemin.parent.mkdir(parents=True, exist_ok=True)
    chemin.write_bytes(donnees)


CATALOGUE_SORTIE = []


def recadrer(chemin: Path, fractions):
    """Recadre en place : [gauche, haut, droite, bas] en fractions de l'image.
    Sert quand un portrait montre plusieurs personnes ; la licence (BY-SA)
    oblige à signaler la modification, d'où « (recadrée) » dans le crédit."""
    from PIL import Image
    im = Image.open(chemin)
    l, h, r, b = fractions
    im.crop((int(l * im.width), int(h * im.height), int(r * im.width), int(b * im.height))).save(chemin, quality=82)


def photo(entree: dict, dossier: str, iso: str, nom: str, titre: str):
    """Rend (chemin relatif depuis public/, crédit, page source) ou None."""
    if entree.get('catalogue'):
        m = CAT_JEU[entree['catalogue']]
        return ('medias-jeu/' + m['fichier'], f"Photo : {m['auteur']} · {m['licence']}", m['url_source'])
    fichier = entree.get('commons_file')
    if not fichier:
        return None
    largeur = 800 if dossier == 'portraits' else 1280
    info = api_commons(fichier, largeur)
    if info['largeur'] < 640:
        raise ValueError(f'Image trop petite ({info["largeur"]} px) : {fichier}')
    rel = f'{dossier}/{iso.lower()}-{slug(nom)}.jpg'
    cible = MEDIAS / rel
    if not cible.exists():
        brut = cible.with_suffix('.brut')
        telecharger(info['url'], brut)
        # JPEG qualité 78, plus grand côté borné : le dépôt garde ~200 Ko par photo.
        subprocess.run(['sips', '-s', 'format', 'jpeg', '-s', 'formatOptions', '78',
                        '-Z', str(largeur), str(brut), '--out', str(cible)],
                       check=True, capture_output=True)
        brut.unlink()
        if entree.get('recadrage'):
            recadrer(cible, entree['recadrage'])
        time.sleep(0.4)
    CATALOGUE_SORTIE.append({'fichier': rel, 'titre_fr': titre, 'pays_iso2': iso, 'auteur': info['auteur'],
                             'licence': info['licence'], 'url_source': info['page']})
    modif = ' (recadrée)' if entree.get('recadrage') else ''
    return ('medias-afripulse/' + rel, f"Photo : {info['auteur']} · {info['licence']}{modif}", info['page'])


def servi(rel_public: str) -> str:
    return f'{DOSSIER_SERVI}/{uuid.uuid5(ESPACE, rel_public)}.jpg'


def fiche(iso: str) -> str:
    return (f"(SELECT f.id FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id "
            f"WHERE UPPER(p.code_iso2) = '{iso}' LIMIT 1)")


def main():
    pays = json.loads(CONTENU.read_text(encoding='utf-8'))
    copies = {}   # chemin public → nom servi
    sql_l = []
    n = {'sites': 0, 'recettes': 0, 'personnalites': 0, 'photos': 0, 'sans_photo': []}

    def noter(p):
        if p:
            copies[p[0]] = servi(p[0]).rsplit('/', 1)[1]
            n['photos'] += 1

    for bloc in pays:
        iso = bloc['pays'].upper()
        sql_l.append(f'\n-- ── {iso} ──')
        for s in bloc.get('sites', []):
            assert s['sous_type'] in SOUS_TYPES, (iso, s['nom'], s['sous_type'])
            p = photo(s, 'sites', iso, s['nom'], s['nom'])
            noter(p)
            if not p:
                n['sans_photo'].append(f'{iso} site {s["nom"]}')
            sql_l.append(
                "INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude,\n"
                "       categorie, sous_type, image_url, credit_photo, source_photo_url, site_web_url)\n"
                f"SELECT {fiche(iso)}, {sql(s['nom'])}, {sql(s['description'])}, {sql(s.get('ville'))},\n"
                f"       {s.get('latitude') if s.get('latitude') is not None else 'NULL'}, "
                f"{s.get('longitude') if s.get('longitude') is not None else 'NULL'},\n"
                f"       'emblematique', '{s['sous_type']}', {sql(servi(p[0]) if p else None)}, "
                f"{sql(p[1] if p else None)}, {sql(p[2] if p else None)}, {sql(s.get('reference_url'))}\n"
                f" WHERE {fiche(iso)} IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique x\n"
                f"   WHERE x.fiche_pays_id = {fiche(iso)} AND x.nom = {sql(s['nom'])} AND x.deleted_at IS NULL);")
            n['sites'] += 1
        r = bloc.get('recette')
        if r:
            p = photo(r, 'plats', iso, r['titre'], r['titre'])
            noter(p)
            if not p:
                n['sans_photo'].append(f'{iso} recette {r["titre"]}')
            assert len(r['etapes_preparation']) <= 10
            sql_l.append(
                "INSERT INTO country_profile.recette_culinaire (fiche_pays_id, titre, territoires_consommation, histoire,\n"
                "       ingredients, etapes_preparation, images, credit_photo, source_photo_url, cree_par)\n"
                f"SELECT {fiche(iso)}, {sql(r['titre'])}, {sql(r.get('territoires_consommation'))}, {sql(r.get('histoire'))},\n"
                f"       {sql_tab(r['ingredients'])},\n       {sql_tab(r['etapes_preparation'])},\n"
                f"       {sql_tab([servi(p[0])] if p else [])}, {sql(p[1] if p else None)}, {sql(p[2] if p else None)}, auteur.id\n"
                f"  FROM auteur WHERE {fiche(iso)} IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.recette_culinaire x\n"
                f"   WHERE x.fiche_pays_id = {fiche(iso)} AND x.titre = {sql(r['titre'])} AND x.deleted_at IS NULL);")
            n['recettes'] += 1
        for pe in bloc.get('personnalites', []):
            assert pe['domaine'] in DOMAINES, (iso, pe['nom_complet'], pe['domaine'])
            p = photo(pe, 'portraits', iso, pe['nom_complet'], pe['nom_complet'])
            noter(p)
            sql_l.append(
                "INSERT INTO country_profile.personnalite_connue (fiche_pays_id, nom_complet, domaine, biographie_courte,\n"
                "       annee_naissance, annee_deces, portrait_url, credit_photo, source_photo_url, lien_reference, cree_par)\n"
                f"SELECT {fiche(iso)}, {sql(pe['nom_complet'])}, '{pe['domaine']}', {sql(pe['biographie_courte'])},\n"
                f"       {pe.get('annee_naissance') or 'NULL'}, {pe.get('annee_deces') or 'NULL'},\n"
                f"       {sql(servi(p[0]) if p else None)}, {sql(p[1] if p else None)}, {sql(p[2] if p else None)}, "
                f"{sql(pe.get('lien_reference'))}, auteur.id\n"
                f"  FROM auteur WHERE {fiche(iso)} IS NOT NULL AND NOT EXISTS (SELECT 1 FROM country_profile.personnalite_connue x\n"
                f"   WHERE x.fiche_pays_id = {fiche(iso)} AND x.nom_complet = {sql(pe['nom_complet'])} AND x.deleted_at IS NULL);")
            n['personnalites'] += 1

    sql_l.append('\n-- ── Vraies photos pour les objets déjà en base (absentes ou factices) ──')
    for genre, iso, nom, cat in PHOTOS_EXISTANTS:
        p = photo({'catalogue': cat}, '', iso, nom, nom)
        noter(p)
        if genre == 'site':
            sql_l.append(
                f"UPDATE country_profile.site_touristique SET image_url = {sql(servi(p[0]))}, credit_photo = {sql(p[1])},\n"
                f"       source_photo_url = {sql(p[2])}\n"
                f" WHERE fiche_pays_id = {fiche(iso)} AND nom = {sql(nom)} AND deleted_at IS NULL\n"
                f"   AND (image_url IS NULL OR image_url IN ({FACTICES}));")
        else:
            sql_l.append(
                f"UPDATE country_profile.recette_culinaire SET images = ARRAY[{sql(servi(p[0]))}], credit_photo = {sql(p[1])},\n"
                f"       source_photo_url = {sql(p[2])}\n"
                f" WHERE fiche_pays_id = {fiche(iso)} AND titre = {sql(nom)} AND deleted_at IS NULL\n"
                f"   AND (cardinality(images) = 0 OR images[1] IN ({FACTICES}));")

    sql_l.append("""
-- ── Épreuves photo déjà dérivées d'une photo factice ──
-- L'empreinte d'une source ne compte pas sa photo : l'épreuve dérivée de
-- `test-jeu-site.jpg` resterait servie avec l'image factice. Une épreuve photo
-- dérivée SANS crédit, dont la source porte désormais une photo créditée, prend
-- cette photo (nom opaque) et son crédit.
UPDATE jeu.epreuve e
   SET media_url = st.image_url, media_credit = st.credit_photo, media_source_url = st.source_photo_url
  FROM country_profile.site_touristique st
 WHERE e.type_source = 'site_touristique' AND e.source_id = st.id AND e.forme = 'photo_site'
   AND e.origine = 'derivee' AND e.media_credit IS NULL
   AND st.credit_photo IS NOT NULL AND st.image_url IS NOT NULL;
UPDATE jeu.epreuve e
   SET media_url = rc.images[1], media_credit = rc.credit_photo, media_source_url = rc.source_photo_url
  FROM country_profile.recette_culinaire rc
 WHERE e.type_source = 'recette_culinaire' AND e.source_id = rc.id AND e.forme = 'photo_recette'
   AND e.origine = 'derivee' AND e.media_credit IS NULL
   AND rc.credit_photo IS NOT NULL AND cardinality(rc.images) > 0;""")

    entete = f"""-- ============================================================================
--  CONTENU — fiches pays : sites, recettes et personnalités des 55 pays (Lot A)
-- ============================================================================
--
--  GÉNÉRÉ par seeds/outils/generer_016_afripulse_contenu.py depuis
--  seeds/outils/afripulse_contenu.json : ne pas éditer à la main.
--
--  {n['sites']} sites, {n['recettes']} recettes, {n['personnalites']} personnalités ; textes rédigés pour
--  UAfricas, photos libres de Wikimedia Commons (domaine public, CC0, CC BY,
--  CC BY-SA) créditées objet par objet (credit_photo, migration 49) et listées
--  dans uafricas_frontend/public/medias-afripulse/LICENCES.md.
--
--  Ordre d'application (production comme local), après la migration 49 :
--    1. uafricas_backend/doc/bd/seeds/016_afripulse_contenu.sh <conteneur du backend>
--    2. ./deploy.sh migrate uafricas_backend/doc/bd/seeds/016_afripulse_contenu.sql
--       (local : docker exec -i uafricas_postgres psql -U uafricas -d africans_db \\
--                  -v ON_ERROR_STOP=1 < …/016_afripulse_contenu.sql)
--    3. Back-office : dériver les épreuves Afripulse, puis les revoir.
--
--  Idempotent, aucun UUID en dur : fiche résolue par code ISO2, objet par son
--  nom. Une photo déjà posée n'est jamais remplacée, sauf si elle est factice.
--  Auteur des recettes et personnalités : le plus ancien administrateur.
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
    RAISE EXCEPTION 'Aucun administrateur : impossible d''attribuer recettes et personnalités';
  END IF;
END $$;
"""
    (SEEDS / '016_afripulse_contenu.sql').write_text(entete + '\n'.join(sql_l) + '\n\nCOMMIT;\n', encoding='utf-8')
    (SEEDS / '016_afripulse_contenu.tsv').write_text(
        ''.join(f'{src}\t{nom}\n' for src, nom in sorted(copies.items())), encoding='utf-8')

    MEDIAS.mkdir(parents=True, exist_ok=True)
    CATALOGUE_SORTIE.sort(key=lambda m: m['fichier'])
    (MEDIAS / 'catalogue.json').write_text(json.dumps(CATALOGUE_SORTIE, ensure_ascii=False, indent=1) + '\n', encoding='utf-8')
    lignes = ['# Licences des photos des fiches pays', '',
              'Photos de Wikimedia Commons, réutilisées selon leur licence. Le crédit est stocké avec chaque',
              'objet (`credit_photo`, `source_photo_url`) et affiché sous la photo. Généré par',
              '`uafricas_backend/doc/bd/seeds/outils/generer_016_afripulse_contenu.py`.', '',
              '| Fichier | Sujet | Auteur | Licence | Source |', '|---|---|---|---|---|']
    for m in CATALOGUE_SORTIE:
        lignes.append(f"| `{m['fichier']}` | {m['titre_fr']} | {m['auteur'].replace('|', '/')} | {m['licence']} | {m['url_source']} |")
    (MEDIAS / 'LICENCES.md').write_text('\n'.join(lignes) + '\n', encoding='utf-8')

    print(f"{n['sites']} sites, {n['recettes']} recettes, {n['personnalites']} personnalités, {n['photos']} photos")
    for x in n['sans_photo']:
        print('  sans photo :', x)


if __name__ == '__main__':
    try:
        main()
    except (ValueError, KeyError, AssertionError) as e:
        sys.exit(f'Arrêt : {e!r}')
