#!/usr/bin/env python3
"""LOCAL — vitrine du jeu : une programmation crédible à la place des essais.

Jamais déployé (seeds-locaux). Suppose :
  - 91_masquer_tests_jeu.sql appliqué (les objets d'essai sont masqués) ;
  - le seed 016 appliqué (les photos des fiches pays servent aux batailles) ;
  - le backend local sur http://localhost:8080 et les comptes de test semés
    (test-admin@test.com, les 14 membres @uafricas.org de 96/99).

    python3 uafricas_backend/doc/bd/seeds-locaux/92_vitrine_jeu.py

depuis la racine du dépôt. Ce que le back-office sait créer (batailles et leurs
photos, concours, journées, Grand Quiz, match en direct) passe par SON API, en
admin de test : vignettes, premier tour et tirages sont ceux du vrai code.
Seule l'activité des membres de démonstration est écrite en SQL :
participations aux concours (photos libres de `medias-vitrine/`, réencodées
sans métadonnées par ffmpeg dans le conteneur), confrontations de vote, voix de
bataille, et les dates des concours (l'API refuse une date passée).

Idempotent : un objet déjà présent (même titre, non supprimé) est laissé tel
quel, et rien n'est recréé.
"""
from __future__ import annotations

import json
import random
import subprocess
import sys
import urllib.request
import uuid
from datetime import datetime, timedelta, timezone
from pathlib import Path

ICI = Path(__file__).resolve().parent
MEDIAS = ICI / 'medias-vitrine'
API = 'http://localhost:8080/api'
BDD = ['docker', 'exec', '-i', 'uafricas_postgres', 'psql', '-U', 'uafricas', '-d', 'africans_db',
       '-v', 'ON_ERROR_STOP=1', '-At', '-q']
CONTENEUR_BACKEND = 'uafricas_rust'
MAINTENANT = datetime.now(timezone.utc).replace(minute=0, second=0, microsecond=0)
rnd = random.Random(2026)


def sql(requete: str) -> list[list[str]]:
    r = subprocess.run(BDD + ['-F', '\t'], input=requete, capture_output=True, text=True)
    if r.returncode:
        sys.exit(f'SQL refusé : {r.stderr.strip()}\n{requete[:300]}')
    return [l.split('\t') for l in r.stdout.splitlines() if l]


def lit(t) -> str:
    return 'NULL' if t is None else "'" + str(t).replace("'", "''") + "'"


def iso(d: datetime) -> str:
    return d.strftime('%Y-%m-%dT%H:%M:%SZ')


JETON = None


def appel(methode: str, chemin: str, corps=None):
    req = urllib.request.Request(API + chemin, method=methode,
                                 data=None if corps is None else json.dumps(corps).encode(),
                                 headers={'Content-Type': 'application/json',
                                          **({'Authorization': f'Bearer {JETON}'} if JETON else {})})
    try:
        with urllib.request.urlopen(req, timeout=60) as r:
            d = json.load(r)
    except urllib.error.HTTPError as e:
        sys.exit(f'{methode} {chemin} → {e.code} : {e.read().decode()[:400]}')
    return d.get('data', d)


def ident(reponse) -> str:
    """Identifiant d'un objet créé : `{id}`, ou la vue admin `{bataille: {id}, …}`."""
    if isinstance(reponse, dict):
        if 'id' in reponse:
            return reponse['id']
        for v in reponse.values():
            if isinstance(v, dict) and 'id' in v:
                return v['id']
    if isinstance(reponse, str):
        return reponse
    sys.exit(f'Réponse sans identifiant : {str(reponse)[:300]}')


def existe(table: str, titre: str, colonne_suppr: str | None = 'deleted_at', cond: str = '') -> str | None:
    where = f"titre = {lit(titre)}" + (f" AND {colonne_suppr} IS NULL" if colonne_suppr else '') + cond
    r = sql(f'SELECT id FROM jeu.{table} WHERE {where} LIMIT 1')
    return r[0][0] if r else None


# ─────────────────────────────────────────────────────────────────────────────
#  Membres de démonstration
# ─────────────────────────────────────────────────────────────────────────────
# Pays d'origine plausible d'après le nom de famille, posé seulement s'il est
# vide : sans lui, le Championship et les voix « par pays » restent vides.
ORIGINES = {'bamba': 'CI', 'kone': 'CI', 'yao': 'CI', 'diallo': 'GN', 'ndiaye': 'SN', 'fall': 'SN', 'sow': 'SN',
            'traore': 'ML', 'toure': 'ML', 'coulibaly': 'ML', 'ndong': 'GA', 'ouedraogo': 'BF'}


def membres() -> list[dict]:
    for nom, iso2 in ORIGINES.items():
        sql(f"""UPDATE iam.utilisateur u SET pays_origine_id = p.id FROM shared.pays p
                 WHERE p.code_iso2 = '{iso2}' AND u.pays_origine_id IS NULL
                   AND u.email LIKE '%.{nom}@uafricas.org'""")
    lignes = sql("""SELECT u.id, u.prenom, u.pays_origine_id FROM iam.utilisateur u
                     WHERE u.email LIKE '%@uafricas.org' AND u.deleted_at IS NULL ORDER BY u.email""")
    return [{'id': l[0], 'prenom': l[1], 'pays': l[2] or None} for l in lignes]


# ─────────────────────────────────────────────────────────────────────────────
#  Batailles « Qui l'emporte ? » — photos reprises des fiches pays (seed 016)
# ─────────────────────────────────────────────────────────────────────────────
BATAILLES = [
    ('Merveilles naturelles', 'Quel paysage vous coupe le souffle ?', 'site_touristique',
     ['Nyiragongo', 'Tsingy de Bemaraha', 'Lacs d\'Ounianga', 'Canyon de la Fish River', 'Chutes de Karera',
      'Pico Cão Grande', 'Delta du Saloum', 'Collines de Matobo', 'Monts Simien', 'Cascade de Chamarel']),
    ('Le plat qui donne faim', 'Lequel de ces plats goûteriez-vous en premier ?', 'recette_culinaire',
     ['Koshari', 'Cachupa', 'Waakye', 'Bazin', 'Muamba de galinha', 'Dholl puri', 'Domoda', 'Brik à l\'œuf',
      'Calulu', 'Chipsi mayai']),
    ('Bâtisseurs d\'Afrique', 'Quel monument mérite le voyage ?', 'site_touristique',
     ['Palais des sultans bamouns', 'Basilique Sainte-Anne-du-Congo', 'Timgad', 'Tombeau des Askia',
      'Cercles de pierres de Wassu', 'Ancienne mosquée du Vendredi', 'Mosquée de Kong', 'Pont Faidherbe',
      'Cathédrale Sainte-Élisabeth de Malabo', 'Vieille ville de Ghadamès']),
]


def source_id(type_source: str, nom: str) -> str | None:
    if type_source == 'site_touristique':
        r = sql(f"""SELECT id FROM country_profile.site_touristique WHERE nom ILIKE {lit(nom + '%')}
                     AND deleted_at IS NULL AND image_url LIKE '/uploads/%' LIMIT 1""")
    else:
        r = sql(f"""SELECT id FROM country_profile.recette_culinaire WHERE titre ILIKE {lit(nom + '%')}
                     AND deleted_at IS NULL AND cardinality(images) > 0 LIMIT 1""")
    return r[0][0] if r else None


def batailles(mbr: list[dict]):
    for titre, question, type_source, noms in BATAILLES:
        if existe('bataille', titre):
            print(f'  bataille « {titre} » : déjà là')
            continue
        bid = ident(appel('POST', '/admin/jeu/batailles', {'titre': titre, 'question': question,
                                                            'duree_manche_heures': 24}))
        n = 0
        for nom in noms:
            sid = source_id(type_source, nom)
            if not sid:
                print(f'    ! source introuvable : {nom}')
                continue
            appel('POST', f'/admin/jeu/batailles/{bid}/photos', {'type_source': type_source, 'source_id': sid, 'libelle': nom})
            n += 1
        appel('POST', f'/admin/jeu/batailles/{bid}/publier')
        # Le premier tour s'ouvre à la lecture : on le provoque par l'API publique.
        appel('GET', f'/jeu/batailles/{bid}')
        manche = sql(f"""SELECT id, tenant_id, challenger_id FROM jeu.manche_bataille
                          WHERE bataille_id = '{bid}' AND close_at IS NULL ORDER BY numero DESC LIMIT 1""")
        voix = 0
        if manche:
            mid, tenant, challenger = manche[0]
            t = c = 0
            for m in rnd.sample(mbr, k=min(len(mbr), rnd.randint(7, 12))):
                choix = tenant if rnd.random() < 0.55 else challenger
                sql(f"""INSERT INTO jeu.voix_bataille (manche_id, utilisateur_id, photo_id, comptee, pays_id)
                        VALUES ('{mid}', '{m['id']}', '{choix}', TRUE, {lit(m['pays'])})
                        ON CONFLICT (manche_id, utilisateur_id) DO NOTHING""")
                t, c = (t + 1, c) if choix == tenant else (t, c + 1)
            sql(f"UPDATE jeu.manche_bataille SET voix_tenant = {t}, voix_challenger = {c} WHERE id = '{mid}'")
            voix = t + c
        print(f'  bataille « {titre} » : {n} photos, {voix} voix')


# ─────────────────────────────────────────────────────────────────────────────
#  Concours de photos — trois étapes du cycle
# ─────────────────────────────────────────────────────────────────────────────
CONCOURS = [
    {   # vote en cours
        'titre': 'Tissus de fête', 'prefixe': 'tissus',
        'theme': 'Kente, shweshwe, ndop, kitenge : montrez le tissu qui habille vos fêtes.',
        'appel': -12 * 24, 'vote': -2 * 24, 'fin': 5 * 24, 'votes_par_membre': 6,
        'legendes': ['Festival du kente au Ghana', 'Danse en pagnes kente', 'Le chef porté en palanquin, drapé de kente',
                     'Shweshwe bleu, motif de triangles', 'Shweshwe brun à motifs de vagues',
                     'Pagnes ndop pour une bénédiction', 'Robe en kitenge au bord de l\'eau', 'La couturière et ses kitenges'],
    },
    {   # appel ouvert
        'titre': 'Marchés d\'Afrique', 'prefixe': 'marches',
        'theme': 'Couleurs, voix, étals : le marché que vous ne quitteriez jamais.',
        'appel': -3 * 24, 'vote': 4 * 24, 'fin': 11 * 24, 'votes_par_membre': 0,
        'legendes': ['Le Merkato d\'Addis-Abeba', 'Jour de marché en pays dogon', 'Le marché d\'Andranofasika',
                     'Épices et racines à Andranofasika', 'Fête des paysans, région ashanti'],
    },
    {   # vote clos : les résultats s'établissent à la première lecture
        'titre': 'Portes et façades', 'prefixe': 'portes',
        'theme': 'Une porte raconte une ville : bois sculpté, stucs, zelliges, bleu de Sidi Bou Saïd.',
        'appel': -30 * 24, 'vote': -20 * 24, 'fin': -6 * 24, 'votes_par_membre': 9,
        'legendes': ['Vieille porte de Stone Town', 'Porte sculptée et cloutée', 'Porte de Lamu et ses stucs',
                     'Porte de mosquée au Maroc', 'Porte du palais de la Bahia', 'Porte d\'Essaouira',
                     'Bleu et blanc de Sidi Bou Saïd', 'Porte bleue cloutée, Sidi Bou Saïd'],
    },
]
REGLEMENT = ('Une photo par personne, prise par vous ou dont vous détenez les droits. Pas de visage reconnaissable '
             'sans accord. Le vote est à l\'aveugle : deux photos, une préférence, sans nom d\'auteur.')


def copier_photos(concours_id: str, fichiers: list[tuple[str, str]]):
    """Réencode les photos (sans métadonnées) vers uploads/jeu/concours/<id>/<nom>."""
    tmp = f'/tmp/vitrine-{concours_id}'
    subprocess.run(['docker', 'exec', CONTENEUR_BACKEND, 'mkdir', '-p', tmp], check=True)
    script = ['set -e', 'R=${UPLOAD_DIR:-/app/uploads}', 'case "$R" in /*) ;; *) R="/app/${R#./}" ;; esac',
              f'D="$R/jeu/concours/{concours_id}"', 'mkdir -p "$D"']
    for src, nom in fichiers:
        subprocess.run(['docker', 'cp', str(MEDIAS / src), f'{CONTENEUR_BACKEND}:{tmp}/{src}'], check=True)
        script.append(f'[ -s "$D/{nom}" ] || ffmpeg -v error -nostdin -y -i {tmp}/{src} -map_metadata -1 -q:v 3 "$D/{nom}"')
    script.append(f'rm -rf {tmp}')
    subprocess.run(['docker', 'exec', '-i', CONTENEUR_BACKEND, 'sh', '-s'], input='\n'.join(script), text=True, check=True)


def concours(mbr: list[dict]):
    for c in CONCOURS:
        if existe('concours', c['titre'], None, " AND etat <> 'annule'"):
            print(f'  concours « {c["titre"]} » : déjà là')
            continue
        futur = MAINTENANT + timedelta(days=1)
        cid = ident(appel('POST', '/admin/jeu/concours', {
            'format': 'photo', 'titre': c['titre'], 'theme': c['theme'], 'reglement': REGLEMENT,
            'appel_debut': iso(futur), 'vote_debut': iso(futur + timedelta(days=7)),
            'vote_fin': iso(futur + timedelta(days=14)), 'minimum_participations': 3, 'presentations_min': 3,
            'participations_max': 1}))
        auteurs = rnd.sample(mbr, k=len(c['legendes']))
        photos = sorted(p.name for p in MEDIAS.glob(f"{c['prefixe']}-*.jpg"))
        fichiers, parts = [], []
        for i, (src, legende, auteur) in enumerate(zip(photos, c['legendes'], auteurs)):
            nom = f'{uuid.uuid4()}.jpg'
            fichiers.append((src, nom))
            depot = MAINTENANT + timedelta(hours=c['appel'] + 6 + i * 9)
            pid = sql(f"""INSERT INTO jeu.participation (concours_id, auteur_id, media_type, media_url, legende, etat,
                                 modere_at, created_at, updated_at)
                          VALUES ('{cid}', '{auteur['id']}', 'image', '/uploads/jeu/concours/{cid}/{nom}', {lit(legende)},
                                  'publiee', '{iso(depot)}', '{iso(depot)}', '{iso(depot)}') RETURNING id""")[0][0]
            # Forces étalées (0 à 1 par pas réguliers, mélangés) : un vrai classement, pas trois ex aequo.
            parts.append({'id': pid, 'auteur': auteur['id'], 'force': (i * 7 % len(c['legendes'])) / (len(c['legendes']) - 1)})
        copier_photos(cid, fichiers)
        # Couverture de la carte : la première photo déposée.
        sql(f"UPDATE jeu.concours SET image_url = '/uploads/jeu/concours/{cid}/{fichiers[0][1]}' WHERE id = '{cid}'")
        # Vote à l'aveugle : chaque votant tranche des paires ; une photo « forte »
        # gagne plus souvent, sans que ce soit joué d'avance.
        n = 0
        if c['votes_par_membre']:
            debut = MAINTENANT + timedelta(hours=c['vote'])
            fin = min(MAINTENANT, MAINTENANT + timedelta(hours=c['fin']))
            for v in mbr:
                eligibles = [p for p in parts if p['auteur'] != v['id']]
                vues = set()
                for _ in range(c['votes_par_membre']):
                    # ck_confrontation_paire : a_id < b_id (ordre des uuid = ordre du texte).
                    a, b = sorted(rnd.sample(eligibles, 2), key=lambda p: p['id'])
                    cle = tuple(sorted((a['id'], b['id'])))
                    if cle in vues:
                        continue
                    vues.add(cle)
                    gagnant = a if rnd.random() < 0.5 + (a['force'] - b['force']) * 0.45 else b
                    t = debut + (fin - debut) * rnd.random()
                    sql(f"""INSERT INTO jeu.confrontation (concours_id, votant_id, a_id, b_id, gauche_est_a, presentee_at,
                                   choix_id, vote_at, comptee)
                            VALUES ('{cid}', '{v['id']}', '{a['id']}', '{b['id']}', {rnd.random() < 0.5},
                                    '{iso(t)}', '{gagnant['id']}', '{iso(t + timedelta(seconds=rnd.randint(3, 40)))}', TRUE)""")
                    sql(f"""UPDATE jeu.participation SET nombre_presentations = nombre_presentations + 1
                             WHERE id IN ('{a['id']}', '{b['id']}')""")
                    n += 1
        # Les dates voulues sont passées : l'API les refuse, on les pose APRÈS les
        # votes. Posées avant, une lecture de page (n'importe quel onglet ouvert)
        # clôt le concours échu au milieu de l'insertion et fige un classement
        # sur une poignée de votes.
        sql(f"""UPDATE jeu.concours SET appel_debut = '{iso(MAINTENANT + timedelta(hours=c['appel']))}',
                       vote_debut = '{iso(MAINTENANT + timedelta(hours=c['vote']))}',
                       vote_fin = '{iso(MAINTENANT + timedelta(hours=c['fin']))}' WHERE id = '{cid}'""")
        # Une lecture publique laisse le code clore le concours s'il est échu.
        appel('GET', f'/jeu/concours/{cid}')
        etat = sql(f"SELECT etat FROM jeu.concours WHERE id = '{cid}'")[0][0]
        print(f'  concours « {c["titre"]} » : {len(parts)} photos, {n} votes, état {etat}')


# ─────────────────────────────────────────────────────────────────────────────
#  Journées d'un pays, Grand Quiz, matchs en direct, fresque
# ─────────────────────────────────────────────────────────────────────────────
JOURNEES = [
    (0, 'GH', 'Journée du Ghana', 'Du kente de Bonwire aux rives du lac Volta : points doublés toute la journée.'),
    (3, 'MA', 'Journée du Maroc', 'Médinas, ksour et pastilla : chaque bonne réponse compte double.'),
    (6, 'KE', 'Journée du Kenya', 'Des plaines du Mara aux portes sculptées de Lamu.'),
    (10, 'EG', 'Journée de l\'Égypte', 'Pharaons, koshari et Naguib Mahfouz : à vous de jouer.'),
    (14, 'SN', 'Journée du Sénégal', 'De Gorée au delta du Saloum, la teranga en questions.'),
]


def pays(iso2: str) -> str:
    return sql(f"SELECT id FROM shared.pays WHERE code_iso2 = '{iso2}'")[0][0]


def journees():
    for decalage, iso2, titre, accroche in JOURNEES:
        jour = (MAINTENANT + timedelta(days=decalage)).date().isoformat()
        if sql(f"SELECT 1 FROM jeu.journee_pays WHERE jour = '{jour}' AND etat = 'publiee'"):
            print(f'  {jour} : une journée est déjà publiée')
            continue
        jid = ident(appel('POST', '/admin/jeu/journees', {'pays_id': pays(iso2), 'jour': jour, 'titre': titre,
                                                           'accroche': accroche, 'multiplicateur': 2}))
        appel('POST', f'/admin/jeu/journees/{jid}/publier')
        print(f'  {jour} : {titre}')


def quiz():
    titre = 'Grand Quiz du vendredi'
    if existe('grand_quiz', titre):
        print(f'  « {titre} » : déjà là')
        return
    vendredi = MAINTENANT + timedelta(days=(4 - MAINTENANT.weekday()) % 7 or 7)
    debut = vendredi.replace(hour=19)
    qid = ident(appel('POST', '/admin/jeu/quiz', {'titre': titre, 'debut_at': iso(debut), 'nombre_questions': 15,
                                                   'duree_question_s': 12, 'pause_s': 5,
                                                   'modules': ['afripulse', 'codimoi', 'factcheck']}))
    appel('POST', f'/admin/jeu/quiz/{qid}/publier')
    print(f'  « {titre} » : {debut:%d/%m %H:%M} UTC')


MATCHS = [
    ('Maroc contre Égypte : la bataille des saveurs', 'Cuisine', 'MA', 'EG', 2),
    ('Sénégal contre Côte d\'Ivoire : la nuit des proverbes', 'Proverbes et sagesse', 'SN', 'CI', 4),
]


def matchs():
    for titre, theme, a, b, jours in MATCHS:
        if existe('match_direct', titre):
            print(f'  « {titre} » : déjà là')
            continue
        debut = (MAINTENANT + timedelta(days=jours)).replace(hour=18)
        mid = ident(appel('POST', '/admin/jeu/directs', {'titre': titre, 'theme': theme, 'pays_a_id': pays(a),
                                                          'pays_b_id': pays(b), 'format': 'pays', 'debut_at': iso(debut),
                                                          'duree_minutes': 10, 'sprint_secondes': 60}))
        appel('POST', f'/admin/jeu/directs/{mid}/publier')
        print(f'  « {titre} » : {debut:%d/%m %H:%M} UTC')


CONTOURS = ICI.parent.parent.parent / 'src' / 'constants' / 'contours_afrique.json'


def _polygones(trace: str) -> list[list[tuple[float, float]]]:
    """Les contours de la carte n'emploient que `m` (relatif, lignes implicites) et `z`."""
    import re
    jetons = re.findall(r'[mMzZ]|-?\d*\.?\d+(?:e-?\d+)?', trace)
    polys: list[list[tuple[float, float]]] = []
    x = y = 0.0
    depart = (0.0, 0.0)
    courant: list[tuple[float, float]] = []
    i = 0
    while i < len(jetons):
        t = jetons[i]
        if t in 'zZ':
            if courant:
                polys.append(courant)
            courant = []
            x, y = depart
            i += 1
        elif t in 'mM':
            if courant:
                polys.append(courant)
            x, y = x + float(jetons[i + 1]), y + float(jetons[i + 2])
            depart = (x, y)
            courant = [(x, y)]
            i += 3
        else:
            x, y = x + float(t), y + float(jetons[i + 1])
            courant.append((x, y))
            i += 2
    if courant:
        polys.append(courant)
    return polys


def masque_afrique(largeur: int, hauteur: int) -> str:
    """Silhouette du continent en `largeur × hauteur` cases, hexadécimal d'octets 0/1.

    Même source que la carte du jeu (contours @svg-maps/world, CC BY 4.0) :
    règle pair-impair par pays, union des 55 pays, proportions conservées.
    """
    donnees = json.loads(CONTOURS.read_text())
    pays = [_polygones(v) for k, v in donnees.items() if not k.startswith('_')]
    points = [pt for polys in pays for poly in polys for pt in poly]
    x0, x1 = min(p[0] for p in points), max(p[0] for p in points)
    y0, y1 = min(p[1] for p in points), max(p[1] for p in points)
    echelle = min((largeur - 2) / (x1 - x0), (hauteur - 2) / (y1 - y0))
    dx = (largeur - (x1 - x0) * echelle) / 2
    dy = (hauteur - (y1 - y0) * echelle) / 2

    def dedans(px: float, py: float, polys) -> bool:
        c = False
        for poly in polys:
            n = len(poly)
            for k in range(n):
                (ax, ay), (bx, by) = poly[k], poly[(k + 1) % n]
                if (ay > py) != (by > py) and px < ax + (py - ay) * (bx - ax) / (by - ay):
                    c = not c
        return c

    octets = bytearray(largeur * hauteur)
    for j in range(hauteur):
        for i in range(largeur):
            px = x0 + (i + 0.5 - dx) / echelle
            py = y0 + (j + 0.5 - dy) / echelle
            if any(dedans(px, py, polys) for polys in pays):
                octets[j * largeur + i] = 1
    return octets.hex()


def fresque():
    titre = 'Fresque d\'Afrique de décembre'
    largeur, hauteur = 80, 72
    if existe('fresque', titre):
        # Une vitrine semée avant ce correctif portait le masque rectangulaire d'un
        # essai : on lui rend la silhouette, tant que personne n'y a peint.
        sql(f"""UPDATE jeu.fresque SET largeur = {largeur}, hauteur = {hauteur},
                       masque = decode('{masque_afrique(largeur, hauteur)}', 'hex')
                 WHERE titre = {lit(titre)} AND deleted_at IS NULL
                   AND NOT EXISTS (SELECT 1 FROM jeu.pose_fresque p WHERE p.fresque_id = jeu.fresque.id)""")
        print(f'  « {titre} » : déjà là')
        return
    sql(f"""INSERT INTO jeu.fresque (titre, debut_at, duree_heures, delai_pose_s, largeur, hauteur, masque, etat, cree_par)
            VALUES ({lit(titre)}, '{iso(MAINTENANT - timedelta(days=1))}', 168, 30, {largeur}, {hauteur},
                    decode('{masque_afrique(largeur, hauteur)}', 'hex'), 'publiee',
                    (SELECT id FROM iam.utilisateur WHERE email = 'test-admin@test.com'))""")
    print(f'  « {titre} » : ouverte 7 jours')


def main():
    global JETON
    JETON = appel('POST', '/auth/connexion', {'email': 'test-admin@test.com', 'mot_de_passe': 'Test1234'})['access_token']
    mbr = membres()
    if len(mbr) < 8:
        sys.exit('Membres de démonstration absents (seeds 96/99).')
    print('Batailles'); batailles(mbr)
    print('Concours'); concours(mbr)
    print('Journées'); journees()
    print('Grand Quiz'); quiz()
    print('Matchs en direct'); matchs()
    print('Fresque'); fresque()


if __name__ == '__main__':
    main()
