#!/usr/bin/env python3
"""Génère les cases illustrées des 3 contes de départ (format webtoon) et
seeds/026_jeu_contes_cases.sql (migration 66).

    python3 -I generer_026_contes_cases.py

Une case par fragment de narration : le dessin suit le texte relu du seed
020, sans jamais en contenir (aucun mot dans les images). Les SVG sont
écrits sous uafricas_frontend/public/medias-contes/<conte>/cases/ et servis
par le frontend ; le SQL les rattache aux scènes par le slug du conte et le
rang de la scène. Rejouable : les cases des contes traités sont remplacées.

Le générateur refuse une case qui vise un fragment absent du conte, et un
fragment resté sans case.
"""
import json
import sys
from pathlib import Path

ICI = Path(__file__).resolve().parent
sys.path.insert(0, str(ICI))
import contes_cases_dessin as d  # noqa: E402
from contes_cases_dessin import SOL, W, H, C, g, trait, ENCRE  # noqa: E402

RACINE = ICI.parents[4]
CONTENU = ICI / 'contes_contenu.json'
PUBLIC = RACINE / 'uafricas_frontend/public/medias-contes'
SORTIE = ICI.parent / '026_jeu_contes_cases.sql'
AUTEUR = 'UAfricas (dessins réalisés pour la plateforme)'
LICENCE = 'cc_by_sa'

PLEIN = (0, 0, 1600, 1000)
LARGE = (0, 200, 1600, 700)


# ─── Accessoires propres aux contes ─────────────────────────────────────────

def coffre(x, y, s=1.0):
    """Les histoires du dieu du ciel : un coffre d'or qui rayonne."""
    out = d.eclat(0, -70, 120, '#F7D774')
    out += f'<rect class="i" x="-80" y="-110" width="160" height="110" rx="10" fill="{C["or"]}"/>'
    out += f'<path class="i" d="M-80 -110 Q0 -170 80 -110 Z" fill="#C98E1E"/>'
    out += f'<rect class="i" x="-14" y="-80" width="28" height="30" fill="{C["rouge"]}"/>'
    out += ''.join(f'<path class="i" d="M{dx} {dy} l6 14 l14 2 l-10 10 l3 14 l-13 -7 l-13 7 l3 -14 l-10 -10 l14 -2 Z" fill="{C["blanc"]}"/>'
                   for dx, dy in ((-130, -160), (110, -190), (150, -60), (-160, -40)))
    return g(out, x, y, s)


def nuage(x, y, s=1.0):
    return g(f'<path class="i" d="M-260 0 Q-280 -70 -190 -80 Q-170 -150 -60 -130 Q0 -200 90 -140 Q200 -170 220 -80 Q300 -70 270 0 Z" fill="{C["blanc"]}"/>', x, y, s)


def fil(x, y1, y2):
    return f'<path d="M{x} {y1} L{x} {y2}" stroke="{C["blanc"]}" stroke-width="3" vector-effect="non-scaling-stroke"/>'


def branche_palmier(x1, y1, x2, y2):
    out = trait(f'M{x1} {y1} L{x2} {y2}', '#8A6A44', 12)
    n = 12
    for k in range(1, n):
        px, py = x1 + (x2 - x1) * k / n, y1 + (y2 - y1) * k / n
        out += f'<path d="M{px} {py} l-14 -26 M{px} {py} l14 -26" stroke="#4F7A36" stroke-width="6"/>'
    return out


def liane(x, y, larg=40):
    return ''.join(f'<ellipse class="i" cx="{x + k * larg}" cy="{y}" rx="12" ry="26" fill="none" stroke="#6A4A2A" style="stroke:#6A8A3A;stroke-width:6"/>' for k in range(8))


def nid(x, y, s=1.0):
    return g(f'<ellipse class="i" cx="0" cy="0" rx="50" ry="70" fill="#B39A72"/>'
             + ''.join(f'<path class="i" d="M-46 {k * 18 - 40} Q0 {k * 18 - 30} 46 {k * 18 - 40}" fill="none"/>' for k in range(5))
             + f'<circle class="i" cx="0" cy="40" r="12" fill="{ENCRE}"/>', x, y, s)


def feuille_tete(x, y, s=1.0):
    return g(f'<path class="i" d="M-110 0 Q0 -90 110 0 Q0 -40 -110 0 Z" fill="#6FA040"/><path class="i" d="M-100 -4 L100 -4" fill="none"/>', x, y, s)


def baton(x1, y1, x2, y2):
    return trait(f'M{x1} {y1} L{x2} {y2}', '#8A5A30', 10)


def couronne(cx, cy, r):
    return f'<path class="i" d="M{cx - r} {cy + r * 0.5} L{cx - r} {cy - r * 0.4} L{cx - r * 0.5} {cy} L{cx} {cy - r * 0.7} L{cx + r * 0.5} {cy} L{cx + r} {cy - r * 0.4} L{cx + r} {cy + r * 0.5} Z" fill="{C["or"]}"/>'


def mini(nom, x, y, s, **o):
    return g(d.PERSONNAGES[nom](**o), x, y, s)


def flammes_ventre(x, y):
    return d.el_feu(x, 1.0).replace(f'translate({x:.1f} {SOL + 60:.1f})', f'translate({x:.1f} {y:.1f})')


# ─── Les cases ──────────────────────────────────────────────────────────────
# (scène, fragment, décor, acteurs, cadre, devant, effets, texte alternatif)

ANANSI = 'anansi-et-les-histoires-du-dieu-du-ciel'
SINGE = 'le-singe-et-le-requin'
UNANANA = 'unanana-et-l-elephant'


def cases_anansi():
    village_soir = d.decor('soir', 'savane', [('case', 200), ('case', 470, 0.8), ('fromager', 1250)])
    ciel_jour = d.decor('jour', 'savane', [('fromager', 800, 1.1)])
    maison = d.decor('jour', 'savane', [('case', 300, 1.2), ('palmier', 1300)])
    foret = d.decor('jour', 'foret', [('arbre', 350, 1.2), ('bananier', 1300)])
    nuit = d.decor('nuit', 'savane', [('arbre', 200), ('arbre', 1450)])
    matin = d.decor('jour', 'savane', [('arbre', 200), ('arbre', 1450)])
    odum = d.decor('jour', 'foret', [('odum', 500, 1.2), ('bananier', 1400)])
    cour = d.decor('jour', 'savane', [('case', 150), ('fromager', 1450, 0.9)])
    return [
        (1, 1, village_soir + nuage(1150, 470, 1.0) + coffre(960, 400, 0.6),
         [('villageois', 260, 800, 1.15, False, {'humeur': 'triste', 'pose': 'assis'}),
          ('villageois', 560, 820, 1.15, True, {'humeur': 'triste', 'pose': 'assis', 'femme': True, 'couleur': C['vert']}),
          ('ancien', 800, 810, 1.1, True, {'humeur': 'triste', 'pose': 'assis'}),
          ('onyankopon', 1240, 440, 0.6, True, {'humeur': 'neutre'})],
         PLEIN, '', '',
         "Le soir sur un village akan : des villageois assis en silence devant leurs cases. "
         "Tout là-haut, sur un nuage, le dieu du ciel garde près de lui un coffre d'or qui rayonne."),
        (1, 2, d.decor('jour', 'savane', []) + nuage(800, 300, 1.0) + fil(790, 280, 1000),
         [('onyankopon', 880, 280, 0.55, True, {'humeur': 'surpris', 'regard': (0, 1)}),
          ('anansi', 790, 820, 1.6, False, {'humeur': 'parle', 'regard': (0, -1), 'pose': 'leve'})],
         (450, 0, 700, 1000), '', '',
         "Contre-plongée : Anansi, petite araignée à l'écharpe de kente, grimpe le long de son fil "
         "vers le dieu du ciel, penché au bord d'un nuage, qui le regarde, étonné."),
        (2, 1, d.decor('soir', 'savane', [('fromager', 300, 0.9)]),
         [('ancien', 1000, 720, 0.7, False, {'humeur': 'triste', 'couleur': C['indigo']}),
          ('ancien', 1150, 730, 0.7, False, {'humeur': 'triste', 'couleur': C['rouge']}),
          ('ancien', 1300, 720, 0.7, False, {'humeur': 'triste'}),
          ('onyankopon', 620, 860, 1.15, False, {'humeur': 'parle', 'pose': 'montre'})],
         (200, 60, 1300, 900), '', '',
         "Le dieu du ciel, drapé de kente et un bandeau d'or au front, montre de la main trois anciens "
         "repartis tête basse : les grandes villes n'ont pas pu payer."),
        (2, 2, d.decor('soir', 'savane', [('fromager', 1300, 0.9)]),
         [('onyankopon', 560, 940, 1.35, False, {'humeur': 'colere', 'pose': 'leve'}),
          ('anansi', 1050, 900, 1.4, True, {'humeur': 'surpris', 'regard': (-1, -1)})],
         (150, 40, 1400, 900), '',
         d.bulle_pensee(1120, 280, 220,
                        mini('onini', 950, 260, 0.3) + mini('osebo', 1180, 300, 0.32) + mini('mmoatia', 1290, 330, 0.55)
                        + g(d.frelon(), 1020, 340, 1.0) + g(d.frelon(), 1060, 380, 0.8))
         + d.gouttes(1110, 660, 3),
         "Le dieu du ciel lève la main et fixe son prix. Au-dessus d'Anansi, qui transpire, une bulle "
         "montre ce qu'il faut rapporter : un python, un léopard, une petite fée et des frelons."),
        (2, 3, d.decor('soir', 'savane', [('fromager', 300, 0.9)]),
         [('onyankopon', 1220, 900, 1.0, True, {'humeur': 'content', 'regard': (-1, 0)}),
          ('anansi', 640, 900, 2.2, False, {'humeur': 'content', 'pose': 'leve', 'regard': (1, -1)})],
         PLEIN, '', d.lignes_vitesse(640, 640, 1600, 1000, 56, '#F4E6C8'),
         "Anansi se dresse, une patte levée, sûr de lui ; derrière lui des traits de lumière. "
         "Le dieu du ciel sourit."),
        (3, 1, maison + branche_palmier(560, 700, 980, 690) + liane(620, 760, 30),
         [('aso', 700, 680, 1.25, False, {'humeur': 'content', 'pose': 'leve'}),
          ('anansi', 1050, 690, 1.1, True, {'humeur': 'neutre', 'regard': (-1, -1)})],
         (300, 150, 1100, 750), '', '',
         "Devant la case, Aso, foulard orange et pagne indigo à pois, lève le doigt pour donner son conseil ; "
         "à ses pieds, une branche de palmier et une liane. Anansi l'écoute."),
        (3, 2, d.decor('jour', 'savane', [('palmier', 250), ('arbre', 1350, 1.1)]),
         [('onini', 1180, 500, 0.6, True, {'humeur': 'surpris'}),
          ('anansi', 600, 700, 1.3, False, {'humeur': 'parle', 'regard': (-1, 0)})],
         PLEIN, '',
         branche_palmier(250, 560, 760, 520) + d.gouttes(470, 420, 2, C['blanc']),
         "Anansi marche en portant la longue branche de palmier et se dispute tout seul, la bouche grande "
         "ouverte. Dans l'arbre, le python sort la tête, intrigué."),
        (3, 3, d.decor('jour', 'savane', [('arbre', 1450)]),
         [('onini', 220, 640, 1.0, False, {'mode': 'droit', 'longueur': 900, 'humeur': 'colere'}),
          ('anansi', 820, 720, 1.1, False, {'humeur': 'rire', 'pose': 'leve', 'regard': (-1, 0)})],
         (100, 380, 1350, 480), '', branche_palmier(180, 650, 1180, 650) + liane(260, 630, 120) + d.lignes_vitesse(700, 560, 1600, 700, 40),
         "Le python s'est étendu de tout son long contre la branche pour prouver sa taille ; "
         "Anansi, riant, l'y ficelle avec la liane d'un bout à l'autre."),
        (4, 1, foret + nid(500, 330, 1.2),
         [('calebasse', 820, 650, 0.9, False, {}),
          ('anansi', 1000, 700, 1.2, True, {'humeur': 'ruse', 'regard': (-1, -1)})],
         (250, 180, 1100, 700), '', feuille_tete(1000, 530, 1.0) + d.pluie(300, 150, 500, 420) + d.gouttes(980, 600, 3),
         "Sous une feuille de bananier posée sur sa tête, Anansi tout mouillé asperge d'eau le nid des "
         "frelons accroché à l'arbre : on dirait qu'il pleut."),
        (4, 2, foret + nid(400, 330, 1.0),
         [('calebasse', 820, 660, 1.2, False, {'fermee': False}),
          ('anansi', 1100, 700, 1.1, True, {'humeur': 'rire', 'pose': 'leve', 'regard': (-1, 0)})],
         (300, 150, 1100, 750), '',
         ''.join(g(d.frelon(), x, y, 1.1) for x, y in ((560, 360), (620, 420), (690, 470), (750, 520), (640, 330), (800, 470))),
         "Une file de frelons quitte le nid et plonge dans la calebasse ouverte, au pied d'Anansi "
         "qui rit en tenant le couvercle de feuilles prêt à la refermer."),
        (5, 1, nuit + d.el_fosse(800, 1.2, couverte=True),
         [('anansi', 520, 780, 1.2, False, {'humeur': 'ruse', 'pose': 'leve', 'regard': (1, 1)})],
         (250, 250, 1100, 700), '', '',
         "La nuit, au clair de lune : Anansi a creusé une fosse profonde sur le chemin du léopard "
         "et l'a recouverte de branchages."),
        (5, 2, matin + d.el_fosse(800, 1.3),
         [('osebo', 800, 860, 1.0, False, {'humeur': 'colere'}),
          ('anansi', 1150, 690, 1.2, True, {'humeur': 'ruse', 'regard': (-1, 1)})],
         (300, 250, 1100, 700),
         f'<rect x="0" y="{SOL + 80}" width="{W}" height="400" fill="#C69A52"/><ellipse class="i" cx="800" cy="{SOL + 80}" rx="250" ry="40" fill="none"/>',
         baton(1020, 520, 900, 760) + baton(1060, 520, 960, 770) + d.eclat(800, 560, 50, C['blanc']),
         "Au matin, le léopard furieux sort la tête de la fosse ; au bord, Anansi lui tend deux bâtons "
         "pour l'aider à remonter."),
        (6, 1, odum,
         [('poupee', 620, 700, 1.4, False, {'collante': True}),
          ('anansi', 1000, 720, 1.1, True, {'humeur': 'ruse', 'regard': (-1, 0)}),
          ('mmoatia', 1300, 690, 1.3, True, {'humeur': 'surpris', 'regard': (-1, 0)})],
         (300, 200, 1200, 700), '', '',
         "Sous le grand arbre odum, Anansi pose une poupée de bois luisante de sève, un bol d'igname "
         "écrasée à la main. Plus loin, une petite fée de la forêt, jupe de feuilles, observe."),
        (6, 2, odum,
         [('poupee', 620, 700, 1.4, False, {'collante': True}),
          ('mmoatia', 760, 700, 1.3, True, {'humeur': 'colere', 'pose': 'colle'}),
          ('anansi', 1250, 700, 1.0, True, {'humeur': 'rire', 'regard': (-1, 0)})],
         (300, 150, 1200, 750), d.el_bananier(1180, 0.8),
         d.eclat(690, 520, 40, C['blanc']),
         "La fée a frappé la poupée : ses mains restent collées à la sève. Caché derrière un bananier, "
         "Anansi rit."),
        (6, 3, cour + coffre(800, 300, 0.7),
         [('onyankopon', 800, 720, 0.95, False, {'humeur': 'content', 'pose': 'bras_ouverts'}),
          ('ancien', 300, 740, 0.8, False, {'humeur': 'content', 'pose': 'assis'}),
          ('ancien', 1300, 740, 0.8, True, {'humeur': 'content', 'pose': 'assis', 'couleur': C['indigo']}),
          ('onini', 380, 900, 0.45, False, {'mode': 'droit', 'longueur': 500, 'humeur': 'triste'}),
          ('osebo', 1180, 930, 0.6, True, {'humeur': 'triste'}),
          ('calebasse', 650, 920, 0.6, False, {'fermee': True}),
          ('mmoatia', 950, 920, 0.7, False, {'humeur': 'triste'}),
          ('anansi', 800, 950, 1.0, False, {'humeur': 'content', 'pose': 'leve'})],
         PLEIN, '', '',
         "L'assemblée du ciel : entouré des anciens, le dieu du ciel ouvre les bras. Devant lui, Anansi "
         "a apporté le python ficelé, le léopard, la calebasse des frelons et la fée. Le coffre des "
         "histoires rayonne au-dessus d'eux."),
    ]


def cases_singe():
    rive = d.decor('jour', 'mer', [('mkuyu', 150, 1.1), ('palmier', 1450, 0.9)])
    large = d.decor('jour', 'mer', [('mkuyu', -200, 0.6)])
    soir = d.decor('soir', 'mer', [('mkuyu', 300, 1.6)])
    foret = d.decor('jour', 'foret', [('arbre', 250), ('arbre', 1400)])
    nuit = d.decor('nuit', 'mer', [('mkuyu', 150, 1.1), ('palmier', 1450, 0.9)])
    return [
        (1, 1, rive, [('kima', 420, 330, 1.0, False, {'humeur': 'content', 'regard': (1, 1)}),
                      ('papa', 760, 690, 0.8, False, {'humeur': 'content'})],
         (0, 80, 1150, 720), d.eau_devant(), '',
         "Un figuier penche au-dessus de la mer ; le singe est assis sur sa branche. Dessous, la tête "
         "d'un requin sort de l'eau."),
        (1, 2, rive, [('kima', 420, 330, 1.4, False, {'humeur': 'rire', 'pose': 'lance', 'regard': (1, 1)}),
                      ('papa', 760, 700, 0.9, False, {'humeur': 'content'})],
         (150, 150, 900, 800), d.eau_devant(),
         ''.join(f'<circle class="i" cx="{x}" cy="{y}" r="12" fill="#C0563A"/>' for x, y in ((560, 300), (620, 380), (680, 470))),
         "Le singe lance des figues mûres au requin, qui les attrape en souriant : deux amis."),
        (2, 1, rive, [('kima', 420, 330, 1.3, False, {'humeur': 'surpris', 'regard': (1, 1)}),
                      ('papa', 820, 710, 1.0, False, {'humeur': 'parle'})],
         (150, 100, 1100, 850), d.eau_devant(), d.gouttes(560, 160, 3),
         "Le requin, la gueule ouverte, invite le singe à monter sur son dos ; le singe, qui ne sait "
         "pas nager, sursaute."),
        (2, 2, large, [('papa', 900, 700, 1.0, False, {'humeur': 'content'}),
                       ('kima', 820, 590, 1.0, False, {'humeur': 'content', 'pose': 'dos'})],
         LARGE, d.eau_devant(SOL + 10, 0.7),
         ''.join(f'<path d="M{x} {SOL + 30} l-60 0" stroke="{C["blanc"]}" stroke-width="4"/>' for x in range(300, 640, 70)),
         "En pleine mer, le singe est assis sur le dos du requin qui file vers le large ; "
         "la côte et le figuier ne sont plus qu'un point."),
        (3, 1, d.decor('jour', 'mer', []), [('papa', 760, 720, 1.4, False, {'humeur': 'ruse'}),
                                             ('kima', 560, 580, 1.3, False, {'humeur': 'surpris', 'pose': 'dos', 'regard': (1, 0)})],
         PLEIN, d.eau_devant(SOL + 10, 0.7),
         d.bulle_pensee(1200, 250, 200, d.coeur(1160, 250, 70) + couronne(1290, 190, 40)),
         "Au large, le requin se retourne avec un sourire plein de dents. Dans sa bulle : un cœur et "
         "une couronne, le remède du sultan. Le singe écarquille les yeux."),
        (3, 2, d.decor('jour', 'mer', []), [('papa', 760, 880, 1.7, False, {'humeur': 'neutre'}), ('kima', 640, 690, 2.2, False, {'humeur': 'ruse', 'pose': 'dos', 'regard': (-1, 0)})],
         (250, 150, 900, 850), d.eau_devant(SOL + 150, 0.7),
         d.bulle_pensee(1000, 280, 150, d.el_mkuyu(840, 0.45).replace(f'translate(840.0 {SOL - 30:.1f})', 'translate(860 360)') + d.coeur(990, 250, 40)),
         "Gros plan sur le singe, calme et malin, qui désigne la côte : dans sa bulle, un cœur suspendu "
         "dans les branches de son figuier."),
        (4, 1, soir, [('kima', 900, 150, 0.9, False, {'humeur': 'content', 'pose': 'grimpe'}),
                      ('papa', 650, 680, 0.5, False, {'humeur': 'neutre'})],
         (300, 0, 900, 1000), d.eau_devant(), '',
         "Le soir : tout en haut du figuier, le singe s'est agrippé à la plus haute branche. "
         "Le requin, tout petit dans l'eau, attend."),
        (4, 2, soir, [('papa', 760, 720, 1.3, False, {'humeur': 'colere'})],
         (300, 300, 1000, 700), d.eau_devant(),
         d.lignes_vitesse(1050, 600, 1000, 700, 36),
         "Le requin, impatient, appelle vers la cime en ouvrant grand la gueule."),
        (4, 3, soir, [('kima', 900, 400, 1.8, False, {'humeur': 'rire', 'regard': (-1, 1)})],
         (500, 0, 900, 800), '',
         d.bulle_pensee(1200, 160, 110, mini('ane', 1180, 200, 0.4)),
         "Le singe, accroché à sa branche, rit en regardant en bas. Dans sa bulle, un âne."),
        (5, 1, foret, [('lion', 500, 760, 1.0, False, {'humeur': 'malade', 'mode': 'couche'}),
                       ('sungura', 900, 720, 1.2, True, {'humeur': 'ruse', 'pose': 'montre', 'regard': (-1, 0)}),
                       ('ane', 1300, 660, 0.8, True, {'humeur': 'content'})],
         PLEIN, '', '',
         "Dans la forêt, un lion amaigri est couché, malade. Le lièvre lui parle en montrant un âne "
         "bien gras qui broute plus loin."),
        (5, 2, foret, [('lion', 420, 760, 1.1, False, {'humeur': 'colere'}),
                       ('sungura', 980, 720, 1.4, True, {'humeur': 'ruse', 'regard': (-1, 0)})],
         (100, 150, 1300, 800), '',
         d.bulle_pensee(1200, 300, 130, mini('ane', 1180, 340, 0.35) + f'<path d="M1060 260 L1320 380" stroke="{C["rouge"]}" stroke-width="10"/>'),
         "Le lion réclame en grondant ; le lièvre, l'air innocent, hausse les épaules. Dans sa bulle, "
         "un âne barré : il n'avait ni cœur ni oreilles."),
        (6, 1, nuit, [('kima', 420, 330, 1.2, False, {'humeur': 'neutre', 'pose': 'lance', 'regard': (1, 1)}),
                      ('papa', 820, 700, 0.9, False, {'humeur': 'triste'})],
         (100, 50, 1200, 900), d.eau_devant(), '',
         "La nuit, sous la lune : le singe, sur sa branche, lève la main pour dire adieu au requin."),
        (6, 2, d.decor('nuit', 'mer', [('mkuyu', -100, 0.5)]),
         [('papa', 1100, 680, 0.7, False, {'humeur': 'triste'})],
         LARGE, d.eau_devant(SOL - 10, 0.8), '',
         "Le requin s'éloigne seul vers le large, sous la lune, sans cœur de singe pour son sultan."),
    ]


def cases_unanana():
    maison = d.decor('jour', 'savane', [('case', 330, 1.2), ('chemin', 900), ('arbre', 1450)])
    chemin = d.decor('jour', 'savane', [('chemin', 800), ('arbre', 200), ('arbre', 1400)])
    pierres = d.decor('jour', 'savane', [('arbre', 300, 1.3), ('arbre', 1300, 1.4), ('pierres', 800)])
    soir = d.decor('soir', 'savane', [('arbre', 200), ('arbre', 1450)])
    retour = d.decor('soir', 'savane', [('case', 330, 1.2), ('chemin', 900), ('arbre', 1450)])
    ventre = d.ventre_elephant() + ''.join(d.el_case(x, 0.4).replace(f'{SOL:.1f})', '520.0)') for x in (300, 420, 1250))
    return [
        (1, 1, maison, [('unanana', 900, 760, 1.0, True, {'humeur': 'content', 'pose': 'marche'}),
                        ('fillette', 560, 720, 0.95, False, {'humeur': 'content'}),
                        ('enfant', 450, 740, 0.9, False, {'humeur': 'content'}),
                        ('enfant', 660, 740, 0.85, False, {'humeur': 'rire', 'couleur': C['or']})],
         (150, 250, 1100, 690), '', '',
         "Devant sa case au bord d'un chemin, Unanana, coiffée du large chapeau rouge des femmes "
         "mariées zouloues, part chercher du bois. Une petite fille garde ses deux enfants."),
        (1, 2, maison, [('fillette', 560, 720, 1.0, False, {'humeur': 'content', 'pose': 'montre'}),
                        ('enfant', 450, 740, 0.9, False, {}), ('enfant', 680, 740, 0.85, False, {'couleur': C['or']}),
                        ('chevre', 1000, 760, 1.0, True, {}), ('sungura', 1250, 740, 1.1, True, {'humeur': 'content', 'regard': (-1, 0)})],
         (250, 150, 1250, 780), '', '',
         "Les bêtes passent sur le chemin, une chèvre puis un lièvre, et s'arrêtent devant les enfants ; "
         "la petite fille les leur montre."),
        (2, 1, maison, [('fillette', 380, 740, 1.0, False, {'humeur': 'surpris', 'regard': (1, -1)}),
                        ('elephant', 900, 760, 1.25, True, {'humeur': 'colere'})],
         (100, 0, 1100, 1000), '', d.lignes_vitesse(820, 360, 1100, 1000, 44) + d.eclat(760, 340, 50, C['blanc']),
         "Contre-plongée : un éléphant immense, à une seule défense, se dresse au-dessus de la petite "
         "fille terrifiée ; les enfants ont disparu."),
        (2, 2, maison, [('unanana', 880, 760, 1.2, True, {'humeur': 'surpris', 'objet': 'bois', 'pose': 'porte'}),
                        ('fillette', 520, 760, 1.1, False, {'humeur': 'triste', 'pose': 'montre'})],
         (250, 150, 1000, 800), '', d.gouttes(610, 560, 2),
         "Unanana revient, un fagot de bois sur la tête ; la petite fille, en larmes, lui raconte tout. "
         "Unanana reste saisie."),
        (3, 1, chemin, [('unanana', 600, 780, 1.3, False, {'humeur': 'colere', 'pose': 'marche', 'objet': 'couteau'}),
                        ('chevre', 1150, 760, 1.1, True, {'humeur': 'surpris'})],
         PLEIN, '', '',
         "Unanana marche à grands pas sur le chemin, un grand couteau à la main ; elle interroge une "
         "chèvre qui la regarde, surprise."),
        (3, 2, pierres, [('unanana', 300, 760, 0.7, False, {'humeur': 'neutre', 'pose': 'marche', 'objet': 'couteau'})],
         LARGE, '', '',
         "Plan large : sous de grands arbres, un lieu semé de pierres blanches. Unanana arrive, toute petite."),
        (4, 1, pierres, [('elephant', 650, 820, 1.4, False, {'humeur': 'colere'}),
                         ('unanana', 1250, 760, 0.9, True, {'humeur': 'surpris', 'objet': 'couteau'})],
         (300, 0, 1300, 1000), '', d.lignes_vitesse(1150, 500, 1300, 1000, 48),
         "L'éléphant à une défense se penche, la trompe tendue, et avale Unanana qui tient encore son couteau."),
        (4, 2, ventre, [('vache', 1000, 600, 0.5, False, {}), ('enfant', 700, 800, 1.3, False, {'humeur': 'triste', 'pose': 'assis'}),
                        ('enfant', 880, 820, 1.25, True, {'humeur': 'triste', 'pose': 'assis', 'couleur': C['or']}),
                        ('unanana', 450, 840, 1.2, False, {'humeur': 'surpris', 'pose': 'bras_ouverts', 'objet': 'couteau'})],
         (200, 330, 1100, 640), '', '',
         "Dans le ventre de l'éléphant, sous une voûte de chair, s'étend tout un pays : des collines, "
         "une rivière, des cases, du bétail. Unanana y retrouve ses deux enfants, affamés."),
        (4, 3, ventre, [('villageois', 1200, 820, 1.0, True, {'humeur': 'content', 'pose': 'assis'}),
                        ('unanana', 520, 820, 1.2, False, {'humeur': 'content', 'pose': 'montre'}),
                        ('enfant', 700, 860, 1.2, False, {'humeur': 'content', 'pose': 'assis'}),
                        ('enfant', 1000, 860, 1.2, True, {'humeur': 'rire', 'pose': 'assis', 'couleur': C['or']})],
         (200, 300, 1200, 700), flammes_ventre(850, 880), '',
         "Unanana a allumé un feu dans le ventre de l'éléphant et y fait griller des morceaux de viande ; "
         "les enfants et les autres prisonniers mangent enfin."),
        (5, 1, soir, [('elephant', 800, 760, 1.2, False, {'humeur': 'malade', 'mode': 'couche'}),
                      ('lion', 250, 760, 0.7, False, {'humeur': 'triste'}),
                      ('sungura', 1350, 740, 0.9, True, {'humeur': 'triste', 'regard': (-1, 0)})],
         PLEIN, '', d.gouttes(1080, 480, 3),
         "Au crépuscule, l'éléphant malade s'est couché ; les autres bêtes, un lion et un lièvre, "
         "le regardent sans pouvoir l'aider."),
        (5, 2, soir, [('elephant', 400, 760, 1.2, False, {'humeur': 'mort', 'mode': 'couche'}),
                      ('unanana', 820, 760, 1.1, False, {'humeur': 'content', 'objet': 'couteau', 'pose': 'leve'}),
                      ('enfant', 960, 760, 0.9, False, {'humeur': 'rire'}), ('enfant', 1060, 760, 0.85, False, {'humeur': 'rire', 'couleur': C['or']}),
                      ('vache', 1300, 760, 0.6, False, {}), ('chevre', 1170, 770, 0.6, False, {}), ('chien', 1470, 770, 0.7, False, {})],
         (200, 280, 1350, 720), '', d.eclat(640, 520, 70, '#F7D774'),
         "Unanana est sortie de l'éléphant par le passage ouvert au couteau, ses enfants avec elle ; "
         "derrière eux sortent une vache, une chèvre et un chien, dans un éclat de lumière."),
        (6, 1, retour, [('unanana', 700, 760, 1.1, False, {'humeur': 'content'}),
                        ('villageois', 1050, 760, 1.0, True, {'humeur': 'content', 'pose': 'montre'}),
                        ('villageois', 1250, 770, 1.0, True, {'humeur': 'content', 'femme': True, 'couleur': C['vert']}),
                        ('vache', 450, 800, 0.7, False, {}), ('chevre', 900, 840, 0.6, False, {})],
         (200, 150, 1300, 800), '', '',
         "Les gens délivrés remercient Unanana et lui donnent des vaches, des chèvres et des moutons."),
        (6, 2, retour, [('unanana', 700, 760, 1.4, False, {'humeur': 'rire', 'pose': 'enlace'}),
                        ('enfant', 600, 780, 1.0, False, {'humeur': 'rire'}), ('enfant', 820, 780, 0.95, True, {'humeur': 'rire', 'couleur': C['or']}),
                        ('fillette', 1150, 770, 1.1, True, {'humeur': 'rire', 'pose': 'bras_ouverts'})],
         (250, 100, 1200, 800), '', '',
         "Le soir, devant sa case, Unanana serre ses deux enfants contre elle ; la petite fille accourt, "
         "les bras ouverts, folle de joie."),
    ]


# La couverture reprend une case (le fichier garde son nom : rien ne change en base).
COUVERTURES = {ANANSI: (2, 3), SINGE: (3, 2), UNANANA: (2, 1)}


def main():
    contenu = json.loads(CONTENU.read_text())
    fragments = {c['slug']: [len(s['fragments']) for s in c['scenes']] for c in contenu['contes']}
    lots = {ANANSI: cases_anansi(), SINGE: cases_singe(), UNANANA: cases_unanana()}

    erreurs, lignes, catalogue = [], [], []
    for slug, cases in lots.items():
        attendus = {(s + 1, f + 1) for s, n in enumerate(fragments[slug]) for f in range(n)}
        vus = set()
        dossier = PUBLIC / slug / 'cases'
        dossier.mkdir(parents=True, exist_ok=True)
        for (scene, frag, fond, acteurs, cadre, devant, effets, alt) in cases:
            if (scene, frag) not in attendus:
                erreurs.append(f'{slug} : scène {scene} fragment {frag} inexistant')
                continue
            vus.add((scene, frag))
            svg, largeur, hauteur = d.case(fond, [list(a[:5]) + [dict(a[5])] for a in acteurs], cadre, devant, effets)
            nom = f's{scene}-f{frag}.svg'
            (dossier / nom).write_text(svg)
            if COUVERTURES.get(slug) == (scene, frag):
                (PUBLIC / slug / 'couverture.svg').write_text(svg)
            url = f'/medias-contes/{slug}/cases/{nom}'
            lignes.append((slug, scene, frag, url, largeur, hauteur, alt))
            catalogue.append({'fichier': f'{slug}/cases/{nom}', 'objet': 'case', 'titre': alt[:80],
                              'auteur': AUTEUR, 'licence': 'CC BY-SA 4.0', 'provisoire': False})
        manquants = attendus - vus
        if manquants:
            erreurs.append(f'{slug} : fragments sans case {sorted(manquants)}')
    if erreurs:
        sys.exit('Refusé :\n  ' + '\n  '.join(erreurs))

    def q(t):
        return "'" + str(t).replace("'", "''") + "'"

    valeurs = ',\n'.join(
        f'  ({q(s)}, {sc}, {fr}, {q(u)}, {l}, {h}, {q(a)})' for s, sc, fr, u, l, h, a in lignes)
    slugs = ', '.join(q(s) for s in lots)
    sql = f"""-- ============================================================================
--  CONTENU — Contes du terroir : cases illustrées (format webtoon)
-- ============================================================================
--
--  GÉNÉRÉ par seeds/outils/generer_026_contes_cases.py (dessins dans
--  contes_cases_dessin.py) : ne pas éditer à la main.
--
--  {len(lignes)} cases, une par fragment de narration des 3 contes de départ
--  (seed 020). Dessins réalisés pour UAfricas, CC BY-SA 4.0, sans aucun mot :
--  le texte reste celui des fragments relus. Les SVG sont servis par le
--  frontend sous /medias-contes/<conte>/cases/ : redéployer le frontend.
--
--  Suppose la migration 66 et le seed 020. Rejouable : les cases de ces
--  contes sont remplacées.
-- ============================================================================

BEGIN;

CREATE TEMP TABLE cases_026 (slug TEXT, scene INT, fragment INT, url TEXT, largeur INT, hauteur INT, alt TEXT) ON COMMIT DROP;
INSERT INTO cases_026 VALUES
{valeurs};

DO $$
DECLARE n INT;
BEGIN
  SELECT count(*) INTO n FROM cases_026 v
   WHERE NOT EXISTS (
     SELECT 1 FROM jeu.conte c
       JOIN jeu.scene_conte s ON s.conte_id = c.id AND s.ordre = v.scene AND s.deleted_at IS NULL
       JOIN jeu.fragment_conte f ON f.scene_id = s.id AND f.ordre = v.fragment
      WHERE c.slug = v.slug AND c.deleted_at IS NULL);
  IF n > 0 THEN
    RAISE EXCEPTION '% case(s) sans fragment : appliquer d''abord le seed 020', n;
  END IF;
END $$;

DELETE FROM jeu.case_conte cc
 USING jeu.scene_conte s, jeu.conte c
 WHERE cc.scene_id = s.id AND s.conte_id = c.id AND c.slug IN ({slugs});

INSERT INTO jeu.case_conte (scene_id, fragment_ordre, ordre, image_url, largeur, hauteur, texte_alternatif, credit_auteur, licence)
SELECT s.id, v.fragment, 1, v.url, v.largeur, v.hauteur, v.alt, {q(AUTEUR)}, {q(LICENCE)}
  FROM cases_026 v
  JOIN jeu.conte c ON c.slug = v.slug AND c.deleted_at IS NULL
  JOIN jeu.scene_conte s ON s.conte_id = c.id AND s.ordre = v.scene AND s.deleted_at IS NULL;

DO $$
DECLARE n INT;
BEGIN
  SELECT count(*) INTO n FROM jeu.case_conte;
  RAISE NOTICE '% case(s) illustrée(s) en base', n;
END $$;

COMMIT;
"""
    SORTIE.write_text(sql)

    cat_path = PUBLIC / 'catalogue.json'
    cat = [e for e in json.loads(cat_path.read_text()) if e.get('objet') != 'case']
    for e in cat:
        if e.get('objet') == 'couverture' and e['fichier'].split('/')[0] in COUVERTURES:
            e.update(auteur=AUTEUR, provisoire=False)
    cat_path.write_text(json.dumps(cat + catalogue, ensure_ascii=False, indent=2) + '\n')
    print(f'{len(lignes)} cases → {SORTIE.relative_to(RACINE)}')


if __name__ == '__main__':
    main()
