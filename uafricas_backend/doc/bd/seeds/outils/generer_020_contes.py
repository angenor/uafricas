#!/usr/bin/env python3
"""Génère le contenu de départ des Contes du terroir (feature 027, phase 7).

Source de vérité : `contes_contenu.json` (à côté de ce script).

    python3 -I uafricas_backend/doc/bd/seeds/outils/generer_020_contes.py \\
        --relecteur "Prénom Nom" --qualite "conteuse akan, Kumasi"

depuis la racine du dépôt. Produit :
  - les décors et silhouettes PROVISOIRES, en SVG, sous
    `uafricas_frontend/public/medias-contes/<conte>/` et `.../personnages/`
    (dessins UAfricas, CC BY-SA, théâtre d'ombres en aplats : aucun script,
    aucune donnée externe) ;
  - `seeds/020_jeu_contes.sql` : répertoire des personnages, contes, scènes,
    fragments, paris (suites MÉLANGÉES ici, la vraie gardée par son rang),
    détails, variantes, et une relecture APPROUVÉE au nom du relecteur
    désigné. Le seed ne publie pas : dériver et revoir les épreuves du quiz,
    puis publier depuis le back-office (research R3, R12).

Le relecteur est obligatoire : un conte n'est raconté qu'après la relecture
d'une personne de sa tradition (FR-036). Le générateur refuse sans lui.

Le SQL est idempotent : un conte déjà présent (même slug) n'est pas réécrit ;
les fiches du répertoire sont mises à jour.
"""
import argparse
import hashlib
import json
import random
import sys
from pathlib import Path

OUTILS = Path(__file__).resolve().parent
SEEDS = OUTILS.parent
RACINE = SEEDS.parents[3]
PUBLIC = RACINE / 'uafricas_frontend' / 'public' / 'medias-contes'
CONTENU = OUTILS / 'contes_contenu.json'
SORTIE = SEEDS / '020_jeu_contes.sql'

W, H = 2400, 800
SOL = 600
ENCRE = '#1B1410'
CIELS = {'jour': '#E9C98B', 'soir': '#D9955A', 'nuit': '#2E2A44'}
ASTRES = {'jour': '#F6E2B0', 'soir': '#F3C27A', 'nuit': '#F4E9C8'}
CREDIT = 'UAfricas (dessin provisoire)'


def sql(t):
    if t is None:
        return 'NULL'
    return "'" + str(t).replace("'", "''") + "'"


def tableau(liste):
    return 'ARRAY[' + ', '.join(sql(x) for x in liste) + ']::text[]'


def svg(w, h, corps):
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}">{corps}</svg>\n'


# ─── Décors ──────────────────────────────────────────────────────────────────

def x(u):
    return round(u * W)


ELEMENTS = {
    'case': lambda u: f'<g transform="translate({x(u)} {SOL})" fill="{ENCRE}"><rect x="-70" y="-110" width="140" height="110"/><path d="M-105 -105 L0 -205 L105 -105Z"/></g>',
    'fromager': lambda u: f'<g transform="translate({x(u)} {SOL})" fill="{ENCRE}"><path d="M-40 0 L-20 -330 L20 -330 L40 0Z"/><ellipse cx="0" cy="-380" rx="230" ry="90"/><ellipse cx="-120" cy="-330" rx="110" ry="50"/><ellipse cx="130" cy="-335" rx="120" ry="50"/></g>',
    'odum': lambda u: f'<g transform="translate({x(u)} {SOL})" fill="{ENCRE}"><rect x="-30" y="-300" width="60" height="300"/><circle cx="0" cy="-360" r="150"/><circle cx="-130" cy="-300" r="90"/><circle cx="130" cy="-300" r="90"/></g>',
    'arbre': lambda u: f'<g transform="translate({x(u)} {SOL})" fill="{ENCRE}"><rect x="-22" y="-260" width="44" height="260"/><circle cx="0" cy="-310" r="120"/></g>',
    'palmier': lambda u: f'<g transform="translate({x(u)} {SOL})" fill="none" stroke="{ENCRE}" stroke-width="22" stroke-linecap="round"><path d="M0 0 Q20 -180 0 -340"/><path d="M0 -340 Q-120 -360 -200 -290 M0 -340 Q120 -370 210 -300 M0 -340 Q-60 -420 -150 -430 M0 -340 Q70 -430 160 -440"/></g>',
    'bananier': lambda u: f'<g transform="translate({x(u)} {SOL})" fill="{ENCRE}"><rect x="-14" y="-200" width="28" height="200"/><path d="M0 -200 Q-150 -260 -170 -160 Q-80 -200 0 -190Z M0 -200 Q150 -270 180 -170 Q80 -205 0 -190Z M0 -205 Q-20 -330 30 -360 Q20 -280 8 -205Z"/></g>',
    'branche': lambda u: f'<g transform="translate({x(u)} {SOL - 8})" fill="{ENCRE}"><rect x="-170" y="-10" width="340" height="14" rx="7"/><path d="M-150 -6 l-30 -40 M-90 -6 l-25 -42 M-30 -6 l-20 -44 M30 -6 l-15 -46 M90 -6 l-10 -44" stroke="{ENCRE}" stroke-width="10"/></g>',
    'calebasse': lambda u: f'<g transform="translate({x(u)} {SOL})" fill="{ENCRE}"><circle cx="0" cy="-55" r="55"/><rect x="-12" y="-130" width="24" height="30"/></g>',
    'fosse': lambda u: f'<g transform="translate({x(u)} {SOL})"><ellipse cx="0" cy="8" rx="190" ry="30" fill="#000000"/><path d="M-200 0 L-120 -25 L-40 -5 L40 -28 L120 -6 L200 -20" stroke="{ENCRE}" stroke-width="14" fill="none"/></g>',
    'poupee': lambda u: f'<g transform="translate({x(u)} {SOL})" fill="{ENCRE}"><circle cx="0" cy="-150" r="28"/><rect x="-25" y="-122" width="50" height="90" rx="10"/><rect x="-22" y="-32" width="16" height="32"/><rect x="6" y="-32" width="16" height="32"/><ellipse cx="40" cy="-100" rx="22" ry="12"/></g>',
    'mkuyu': lambda u: f'<g transform="translate({x(u)} {SOL})" fill="{ENCRE}"><path d="M-30 0 Q-20 -200 120 -330 L160 -300 Q40 -190 30 0Z"/><ellipse cx="200" cy="-380" rx="260" ry="110"/><ellipse cx="60" cy="-330" rx="140" ry="60"/></g>',
    'figues': lambda u: f'<g transform="translate({x(u)} {SOL - 260})" fill="{ENCRE}"><circle cx="-20" cy="0" r="16"/><circle cx="14" cy="8" r="16"/><circle cx="-4" cy="30" r="16"/><circle cx="34" cy="38" r="14"/></g>',
    'cime': lambda u: '',
    'vague': lambda u: f'<path d="M{x(u) - 160} {SOL + 70} q40 -30 80 0 t80 0 t80 0 t80 0" fill="none" stroke="#F4E9C8" stroke-opacity="0.5" stroke-width="10"/>',
    'pierres': lambda u: f'<g transform="translate({x(u)} {SOL})" fill="#EDE6D6"><ellipse cx="-60" cy="-20" rx="60" ry="30"/><ellipse cx="40" cy="-26" rx="70" ry="36"/><ellipse cx="120" cy="-14" rx="40" ry="20"/></g>',
    'feu': lambda u: f'<g transform="translate({x(u)} {SOL})"><path d="M-60 0 Q-40 -120 0 -170 Q40 -120 60 0Z" fill="#E8A13A"/><path d="M-30 0 Q-15 -70 0 -100 Q15 -70 30 0Z" fill="#F6E2B0"/><rect x="-90" y="-10" width="180" height="16" fill="{ENCRE}"/></g>',
    'chemin': lambda u: f'<path d="M{x(u) - 80} {H} Q{x(u)} {SOL + 60} {x(u) + 260} {SOL + 4} L{x(u) + 330} {SOL + 4} Q{x(u) + 90} {SOL + 70} {x(u) + 60} {H}Z" fill="#C8A878"/>',
}

# Position (u, v) visée par un détail posé sur un élément.
CIBLE = {
    'branche': (0.0, 0.745), 'calebasse': (0.0, 0.68), 'fosse': (0.0, 0.755), 'poupee': (0.0, 0.62),
    'figues': (0.0, 0.43), 'cime': (0.07, 0.27), 'pierres': (0.0, 0.72), 'feu': (0.0, 0.66),
}


def decor(scene):
    d = scene['decor']
    ciel = d.get('ciel', 'jour')
    sol = d.get('sol', 'savane')
    astre = '<circle cx="1950" cy="170" r="90" fill="%s"/>' % ASTRES[ciel]
    fond = svg(W, H, f'<rect width="{W}" height="{H}" fill="{CIELS[ciel]}"/>{astre}'
                     f'<path d="M0 520 Q600 450 1200 510 T2400 490 V{H} H0Z" fill="#00000022"/>')
    if sol == 'mer':
        base = f'<rect x="0" y="{SOL}" width="{W}" height="{H - SOL}" fill="#24323F"/>'
    elif sol == 'foret':
        base = f'<path d="M0 {SOL} Q600 {SOL - 20} 1200 {SOL + 10} T2400 {SOL} V{H} H0Z" fill="{ENCRE}"/>'
    else:
        base = f'<path d="M0 {SOL} Q500 {SOL - 30} 1100 {SOL + 10} T2400 {SOL} V{H} H0Z" fill="{ENCRE}"/>'
    elements = ''.join(ELEMENTS[t](u) for t, u in d['elements'])
    # Ordre : sol d'abord, éléments posés dessus (le chemin reste au sol).
    milieu = svg(W, H, base + elements)
    if sol == 'mer':
        avant = svg(W, H, ''.join(f'<path d="M{i} {H} q30 -40 60 0Z" fill="#0E1620"/>' for i in range(0, W, 80)))
    else:
        avant = svg(W, H, ''.join(f'<path d="M{i} {H} Q{i + 15} {700 - (i % 90)} {i + 30} {H}Z" fill="#0E0A08"/>' for i in range(0, W, 46)))
    return fond, milieu, avant


# ─── Silhouettes ─────────────────────────────────────────────────────────────

def silhouette(forme):
    e = ENCRE
    if forme == 'araignee':
        pattes = ''.join(f'<path d="M150 150 L{150 + dx} {150 + dy} L{150 + dx * 1.6} {150 + dy * 1.8}" stroke="{e}" stroke-width="10" fill="none"/>'
                         for dx, dy in [(-80, -30), (-90, 10), (-80, 50), (-60, 80), (80, -30), (90, 10), (80, 50), (60, 80)])
        return 300, 300, f'<g fill="{e}"><ellipse cx="150" cy="150" rx="46" ry="38"/><circle cx="150" cy="98" r="26"/>{pattes}</g>'
    if forme == 'homme_grand':
        return 260, 420, f'<g fill="{e}"><circle cx="130" cy="70" r="46"/><path d="M60 130 H200 L240 420 H20Z"/><path d="M130 0 L150 30 H110Z"/></g>'
    if forme == 'femme':
        return 220, 400, f'<g fill="{e}"><circle cx="110" cy="60" r="38"/><ellipse cx="110" cy="18" rx="44" ry="20"/><path d="M70 110 H150 L190 400 H30Z"/></g>'
    if forme == 'fillette':
        return 160, 260, f'<g fill="{e}"><circle cx="80" cy="45" r="30"/><path d="M50 85 H110 L135 260 H25Z"/></g>'
    if forme == 'python':
        return 500, 240, f'<path d="M20 200 Q120 60 220 160 T420 120 Q470 100 480 130 Q470 160 420 150 Q330 170 230 200 T20 200Z" fill="{e}"/>'
    if forme == 'leopard':
        return 480, 260, (f'<g fill="{e}"><ellipse cx="230" cy="140" rx="160" ry="60"/><circle cx="400" cy="110" r="45"/>'
                          f'<rect x="110" y="170" width="26" height="90"/><rect x="170" y="175" width="26" height="85"/><rect x="290" y="170" width="26" height="90"/><rect x="340" y="165" width="26" height="95"/>'
                          f'<path d="M75 130 Q10 90 30 30" stroke="{e}" stroke-width="18" fill="none"/></g>')
    if forme == 'fee':
        return 180, 240, f'<g fill="{e}"><circle cx="90" cy="70" r="55"/><path d="M60 120 H120 L140 240 H40Z"/><path d="M90 15 L70 -5 M90 15 L110 -5" stroke="{e}" stroke-width="8"/></g>'
    if forme == 'singe':
        return 260, 300, (f'<g fill="{e}"><circle cx="130" cy="70" r="45"/><ellipse cx="130" cy="170" rx="60" ry="75"/>'
                          f'<path d="M180 200 Q260 220 230 120" stroke="{e}" stroke-width="16" fill="none"/>'
                          f'<rect x="85" y="230" width="22" height="70"/><rect x="153" y="230" width="22" height="70"/></g>')
    if forme == 'requin':
        return 520, 200, f'<g fill="{e}"><path d="M20 120 Q200 40 420 110 L510 60 L480 130 L510 190 L420 140 Q220 190 20 120Z"/><path d="M220 70 L270 0 L300 80Z"/></g>'
    if forme == 'lievre':
        return 240, 260, (f'<g fill="{e}"><ellipse cx="120" cy="190" rx="80" ry="55"/><circle cx="170" cy="120" r="38"/>'
                          f'<ellipse cx="160" cy="45" rx="14" ry="55"/><ellipse cx="190" cy="50" rx="14" ry="55"/></g>')
    if forme == 'elephant':
        return 560, 420, (f'<g fill="{e}"><ellipse cx="260" cy="200" rx="200" ry="130"/><circle cx="440" cy="150" r="90"/>'
                          f'<path d="M500 180 Q560 300 520 400 L490 395 Q520 300 470 210Z"/>'
                          f'<path d="M480 220 Q540 250 560 230" stroke="#EDE6D6" stroke-width="14" fill="none"/>'
                          f'<rect x="110" y="290" width="60" height="130"/><rect x="200" y="300" width="60" height="120"/><rect x="320" y="300" width="60" height="120"/><rect x="390" y="290" width="60" height="130"/></g>')
    raise ValueError(f'forme inconnue : {forme}')


# ─── Seed ────────────────────────────────────────────────────────────────────

def melanger(suites, vraie, graine):
    alea = random.Random(int(hashlib.sha256(graine.encode()).hexdigest(), 16))
    toutes = [vraie] + list(suites)
    alea.shuffle(toutes)
    return toutes, toutes.index(vraie) + 1


def verifier(contenu):
    pb = []
    slugs = {p['slug'] for p in contenu['personnages']}
    for c in contenu['contes']:
        n = len(c['scenes'])
        if not 5 <= n <= 8:
            pb.append(f"{c['slug']} : {n} scènes")
        if len(c['morales_leurres']) != 3:
            pb.append(f"{c['slug']} : il faut 3 fausses morales pour la question « morale »")
        presents = {p[0] for s in c['scenes'] for p in s['personnages']}
        if len(presents) < 3:
            pb.append(f"{c['slug']} : moins de 3 personnages")
        traits = [next(p['trait'] for p in contenu['personnages'] if p['slug'] == s) for s in presents if s in slugs]
        if len(set(traits)) != len(traits):
            pb.append(f"{c['slug']} : deux personnages ont le même trait")
        if sum(1 for p in c['pays'] if p[1]) != 1:
            pb.append(f"{c['slug']} : un seul pays principal")
        for s in c['scenes']:
            for p in s['personnages']:
                if p[0] not in slugs:
                    pb.append(f"{c['slug']} : personnage inconnu {p[0]}")
            moments = {f[0] for f in s['fragments']}
            if 'pari' in s and 'apres_pari' not in moments:
                pb.append(f"{c['slug']} / {s['titre']} : pari sans suite racontée")
            if 'pari' not in s and 'apres_pari' in moments:
                pb.append(f"{c['slug']} / {s['titre']} : suite sans pari")
            for d in s.get('details', []):
                if d['element'] not in [t for t, _ in s['decor']['elements']]:
                    pb.append(f"{c['slug']} / {s['titre']} : détail sans élément « {d['element']} »")
    return pb


def generer(relecteur, qualite):
    contenu = json.loads(CONTENU.read_text(encoding='utf-8'))
    pb = verifier(contenu)
    if pb:
        sys.exit('Contenu refusé :\n  - ' + '\n  - '.join(pb))

    # Silhouettes du répertoire
    dossier_p = PUBLIC / 'personnages'
    dossier_p.mkdir(parents=True, exist_ok=True)
    dims = {}
    for p in contenu['personnages']:
        w, h, corps = silhouette(p['forme'])
        (dossier_p / f"{p['slug']}.svg").write_text(svg(w, h, corps), encoding='utf-8')
        dims[p['slug']] = (w, h)

    lignes = [
        '-- ════════════════════════════════════════════════════════════════════════════',
        '-- 020 — Contes du terroir : contenu de départ (feature 027, phase 7)',
        '-- ════════════════════════════════════════════════════════════════════════════',
        '-- GÉNÉRÉ par seeds/outils/generer_020_contes.py depuis contes_contenu.json :',
        '-- ne pas modifier à la main. Suppose la migration 52. Idempotent : un conte',
        '-- déjà présent n\'est pas réécrit ; les fiches du répertoire sont mises à jour.',
        f'-- Relecture au nom de : {relecteur} ({qualite}).',
        '-- Les contes sont posés APPROUVÉS, pas publiés : dériver et revoir les',
        '-- épreuves du module « contes », puis publier depuis le back-office.',
        '',
        'BEGIN;',
        '',
    ]
    for p in contenu['personnages']:
        w, h = dims[p['slug']]
        lignes.append(
            'INSERT INTO jeu.personnage_conte (slug, nom, nom_langue, langue, trait, symbolique, tradition, '
            'silhouette_url, largeur, hauteur, credit_auteur, licence, credit_source_url) VALUES ('
            f"{sql(p['slug'])}, {sql(p['nom'])}, {sql(p['nom_langue'])}, {sql(p['langue'])}, {sql(p['trait'])}, "
            f"{sql(p['symbolique'])}, {sql(p['tradition'])}, {sql('/medias-contes/personnages/' + p['slug'] + '.svg')}, "
            f"{w}, {h}, {sql(CREDIT)}, 'cc_by_sa', NULL)\n"
            'ON CONFLICT (slug) WHERE deleted_at IS NULL DO UPDATE SET nom = EXCLUDED.nom, nom_langue = EXCLUDED.nom_langue, '
            'langue = EXCLUDED.langue, trait = EXCLUDED.trait, symbolique = EXCLUDED.symbolique, tradition = EXCLUDED.tradition, '
            'silhouette_url = EXCLUDED.silhouette_url, largeur = EXCLUDED.largeur, hauteur = EXCLUDED.hauteur, '
            'credit_auteur = EXCLUDED.credit_auteur, licence = EXCLUDED.licence, updated_at = NOW();'
        )
    lignes.append('')

    for c in contenu['contes']:
        dossier = PUBLIC / c['slug']
        dossier.mkdir(parents=True, exist_ok=True)
        base = f"/medias-contes/{c['slug']}"
        for k, s in enumerate(c['scenes'], start=1):
            fond, milieu, avant = decor(s)
            (dossier / f'fond-{k}.svg').write_text(fond, encoding='utf-8')
            (dossier / f'milieu-{k}.svg').write_text(milieu, encoding='utf-8')
            (dossier / f'avant-{k}.svg').write_text(avant, encoding='utf-8')
        # Couverture : la première scène, couches superposées.
        fond1, milieu1, _ = decor(c['scenes'][0])
        corps = fond1.split('>', 1)[1].rsplit('</svg>', 1)[0] + milieu1.split('>', 1)[1].rsplit('</svg>', 1)[0]
        (dossier / 'couverture.svg').write_text(svg(W, H, corps), encoding='utf-8')

        b = []
        b.append(f"-- ── {c['titre']} ──")
        b.append('DO $$')
        b.append('DECLARE')
        b.append('    v_conte UUID;')
        b.append('    v_scene UUID;')
        b.append('    v_var   UUID;')
        b.append('BEGIN')
        b.append(f"    IF EXISTS (SELECT 1 FROM jeu.conte WHERE slug = {sql(c['slug'])} AND deleted_at IS NULL) THEN RETURN; END IF;")
        b.append('    INSERT INTO jeu.conte (slug, titre, accroche, duree_minutes, couverture_url, vignette_url, morale, morales_leurres, proverbe_id,')
        b.append('        peuple, langue, region, type_source, references_sources, auteur_reecriture, licence_texte, contexte_recit,')
        b.append('        formule_ouverture, formule_ouverture_langue, formule_cloture, formule_cloture_langue, etat)')
        proverbe = ('(SELECT id FROM culture.codimoi WHERE contenu = ' + sql(c['proverbe']) +
                    " AND type = 'proverbe_adage' AND deleted_at IS NULL LIMIT 1)") if c['proverbe'] else 'NULL'
        b.append(f"    VALUES ({sql(c['slug'])}, {sql(c['titre'])}, {sql(c['accroche'])}, {c['duree_minutes']}, "
                 f"{sql(base + '/couverture.svg')}, {sql(base + '/couverture.svg')}, {sql(c['morale'])}, {tableau(c['morales_leurres'])}, {proverbe},")
        b.append(f"        {sql(c['peuple'])}, {sql(c['langue'])}, {sql(c['region'])}, {sql(c['type_source'])}, {sql(c['references_sources'])}, "
                 f"{sql(c['auteur_reecriture'])}, {sql(c['licence_texte'])}, {sql(c['contexte_recit'])},")
        b.append(f"        {sql(c['formule_ouverture'])}, {sql(c['formule_ouverture_langue'])}, {sql(c['formule_cloture'])}, "
                 f"{sql(c['formule_cloture_langue'])}, 'brouillon')")
        b.append('    RETURNING id INTO v_conte;')
        for iso, principal in c['pays']:
            b.append(f"    INSERT INTO jeu.conte_pays (conte_id, pays_id, principal) SELECT v_conte, id, {str(principal).upper()} "
                     f"FROM shared.pays WHERE UPPER(code_iso2) = {sql(iso)};")
        for k, s in enumerate(c['scenes'], start=1):
            sv = s.get('savez_vous') or {}
            b.append('    INSERT INTO jeu.scene_conte (conte_id, ordre, titre, texte_alternatif, fond_url, milieu_url, avant_url, largeur, hauteur,')
            b.append('        credit_auteur, licence, savez_vous, savez_vous_mot, savez_vous_traduction)')
            b.append(f"    VALUES (v_conte, {k}, {sql(s['titre'])}, {sql(s['alt'])}, {sql(f'{base}/fond-{k}.svg')}, "
                     f"{sql(f'{base}/milieu-{k}.svg')}, {sql(f'{base}/avant-{k}.svg')}, {W}, {H}, {sql(CREDIT)}, 'cc_by_sa', "
                     f"{sql(sv.get('texte'))}, {sql(sv.get('mot'))}, {sql(sv.get('traduction'))})")
            b.append('    RETURNING id INTO v_scene;')
            for i, (moment, texte) in enumerate(s['fragments'], start=1):
                b.append(f"    INSERT INTO jeu.fragment_conte (scene_id, ordre, moment, texte) VALUES (v_scene, {i}, {sql(moment)}, {sql(texte)});")
            for slug, u, v, echelle in s['personnages']:
                b.append(f"    INSERT INTO jeu.scene_personnage (scene_id, personnage_id, u, v, echelle) SELECT v_scene, id, {u}, {v}, {echelle} "
                         f"FROM jeu.personnage_conte WHERE slug = {sql(slug)} AND deleted_at IS NULL;")
            if 'pari' in s:
                suites, rang = melanger(s['pari']['fausses'], s['pari']['vraie'], c['slug'] + s['titre'])
                b.append(f"    INSERT INTO jeu.pari_conte (scene_id, question, suites, bonne_suite) VALUES (v_scene, "
                         f"{sql(s['pari']['question'])}, {tableau(suites)}, {rang});")
            positions = {t: u for t, u in s['decor']['elements']}
            for i, d in enumerate(s.get('details', []), start=1):
                du, dv = CIBLE[d['element']]
                u = round(positions[d['element']] + du, 3)
                b.append(f"    INSERT INTO jeu.detail_conte (scene_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance) "
                         f"VALUES (v_scene, {i}, {sql(d['libelle'])}, {sql(d['indice'])}, {sql(d['indice_renforce'])}, "
                         f"{sql(d['explication'])}, {u}, {dv}, 7);")
        for i, vr in enumerate(c['variantes'], start=1):
            b.append(f"    INSERT INTO jeu.variante_conte (conte_id, ordre, peuple, resume, source) VALUES (v_conte, {i}, "
                     f"{sql(vr['peuple'])}, {sql(vr['resume'])}, {sql(vr['source'])}) RETURNING id INTO v_var;")
            for iso in vr['pays']:
                b.append(f"    INSERT INTO jeu.variante_pays (variante_id, pays_id) SELECT v_var, id FROM shared.pays WHERE UPPER(code_iso2) = {sql(iso)};")
        b.append("    UPDATE jeu.conte SET etat = 'approuve' WHERE id = v_conte;")
        b.append('    INSERT INTO jeu.relecture_conte (conte_id, relecteur_nom, qualite, decision, atteste_non_sacre, empreinte)')
        b.append(f"    VALUES (v_conte, {sql(relecteur)}, {sql(qualite)}, 'approuve', TRUE, jeu.empreinte_conte(v_conte));")
        b.append('END $$;')
        b.append('')
        lignes.extend(b)

    lignes.append('COMMIT;')
    SORTIE.write_text('\n'.join(lignes) + '\n', encoding='utf-8')

    # Catalogue et licences des dessins provisoires
    catalogue = []
    for p in contenu['personnages']:
        catalogue.append({'fichier': f"personnages/{p['slug']}.svg", 'objet': 'silhouette', 'titre': p['nom'],
                          'auteur': CREDIT, 'licence': 'CC BY-SA 4.0', 'provisoire': True})
    for c in contenu['contes']:
        for k in range(1, len(c['scenes']) + 1):
            for couche in ('fond', 'milieu', 'avant'):
                catalogue.append({'fichier': f"{c['slug']}/{couche}-{k}.svg", 'objet': 'decor', 'titre': f"{c['titre']} — scène {k}",
                                  'auteur': CREDIT, 'licence': 'CC BY-SA 4.0', 'provisoire': True})
        catalogue.append({'fichier': f"{c['slug']}/couverture.svg", 'objet': 'couverture', 'titre': c['titre'],
                          'auteur': CREDIT, 'licence': 'CC BY-SA 4.0', 'provisoire': True})
    (PUBLIC / 'catalogue.json').write_text(json.dumps(catalogue, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
    print(f"{SORTIE.relative_to(RACINE)} : {len(contenu['contes'])} contes, {len(contenu['personnages'])} personnages ; "
          f"{len(catalogue)} dessins provisoires sous {PUBLIC.relative_to(RACINE)}")


if __name__ == '__main__':
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument('--relecteur', required=True, help='nom du relecteur culturel désigné')
    a.add_argument('--qualite', required=True, help='sa qualité : conteur, chercheur, membre de la communauté…')
    args = a.parse_args()
    if not args.relecteur.strip() or not args.qualite.strip():
        sys.exit('Le relecteur et sa qualité sont obligatoires : un conte ne se publie pas sans relecture culturelle.')
    generer(args.relecteur.strip(), args.qualite.strip())
