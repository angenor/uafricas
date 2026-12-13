"""Bibliothèque de dessin des cases des Contes du terroir (format webtoon).

Tout est dessiné pour UAfricas, en SVG, aplats de couleur et trait d'encre :
pas de dégradé, pas de flou, pas de texte (le texte vit dans les fragments,
relus et traduisibles). Chaque case est une « prise de vue » d'un monde de
1 600 × 1 000 : décor + personnages posés, puis un cadrage (plan large,
plan rapproché, gros plan) et des effets de manga (lignes de vitesse,
éclat, gouttes, bulle de pensée en image).

Repère : sol à y = SOL ; un personnage est posé par ses pieds (x, y), à
l'échelle s (1 = taille normale de l'espèce), retourné si `miroir`.
"""
import math
import random

W, H, SOL = 1600, 1000, 660
ENCRE = '#2B1B12'

# Palette commune : terres, indigo, or et vert des pagnes.
C = {
    'peau1': '#7A4A2C', 'peau2': '#5C3A24', 'peau3': '#94603E',
    'or': '#E1A72B', 'vert': '#2F7A3F', 'rouge': '#B8322A', 'indigo': '#2E4C7E',
    'orange': '#D9772B', 'creme': '#F4E6C8', 'blanc': '#FFFDF8', 'noir': '#1E1510',
}

_n = [0]


def uid(prefixe='c'):
    _n[0] += 1
    return f'{prefixe}{_n[0]}'


def g(contenu, x, y, s=1.0, miroir=False, rot=0):
    sx = -s if miroir else s
    r = f' rotate({rot})' if rot else ''
    return f'<g transform="translate({x:.1f} {y:.1f}){r} scale({sx:.3f} {s:.3f})">{contenu}</g>'


def trait(d, couleur, larg, encre=True, larg_encre=None):
    """Un membre épais : un trait d'encre puis la couleur par-dessus."""
    le = larg_encre or larg + 7
    out = ''
    if encre:
        out += f'<path d="{d}" fill="none" stroke="{ENCRE}" stroke-width="{le}" stroke-linecap="round" stroke-linejoin="round"/>'
    out += f'<path d="{d}" fill="none" stroke="{couleur}" stroke-width="{larg}" stroke-linecap="round" stroke-linejoin="round"/>'
    return out


# ─── Visages ────────────────────────────────────────────────────────────────

def yeux(x1, x2, y, r=7, humeur='neutre', regard=(0, 0), grands=False):
    """Deux yeux ; `regard` décale les pupilles."""
    rx, ry = (r * 1.25, r * 1.5) if grands else (r, r * 1.15)
    dx, dy = regard
    out = ''
    for x in (x1, x2):
        if humeur in ('content', 'rire'):
            out += f'<path class="i" d="M{x - rx} {y + 2} Q{x} {y - ry * 1.3} {x + rx} {y + 2}" fill="none"/>'
            continue
        if humeur == 'endormi' or humeur == 'mort':
            out += f'<path class="i" d="M{x - rx} {y} L{x + rx} {y}" fill="none"/>'
            continue
        out += f'<ellipse class="i" cx="{x}" cy="{y}" rx="{rx}" ry="{ry}" fill="{C["blanc"]}"/>'
        pr = rx * (0.35 if humeur == 'surpris' else 0.55)
        out += f'<circle cx="{x + dx * rx * 0.4}" cy="{y + dy * ry * 0.4}" r="{pr}" fill="{ENCRE}"/>'
    if humeur == 'colere':
        out += f'<path class="i" d="M{x1 - rx} {y - ry - 4} L{x1 + rx} {y - ry + 3} M{x2 + rx} {y - ry - 4} L{x2 - rx} {y - ry + 3}" fill="none"/>'
    if humeur in ('triste', 'malade'):
        out += f'<path class="i" d="M{x1 - rx} {y - ry + 2} L{x1 + rx} {y - ry - 5} M{x2 + rx} {y - ry + 2} L{x2 - rx} {y - ry - 5}" fill="none"/>'
    return out


def bouche(x, y, l=10, humeur='neutre'):
    if humeur in ('content', 'ruse'):
        return f'<path class="i" d="M{x - l} {y - 2} Q{x} {y + l * 0.9} {x + l} {y - 2}" fill="none"/>'
    if humeur == 'rire':
        return f'<path class="i" d="M{x - l} {y - 3} Q{x} {y + l * 1.4} {x + l} {y - 3} Z" fill="{C["rouge"]}"/>'
    if humeur == 'surpris':
        return f'<ellipse class="i" cx="{x}" cy="{y + 2}" rx="{l * 0.45}" ry="{l * 0.6}" fill="{ENCRE}"/>'
    if humeur in ('triste', 'malade', 'mort'):
        return f'<path class="i" d="M{x - l * 0.8} {y + 4} Q{x} {y - l * 0.6} {x + l * 0.8} {y + 4}" fill="none"/>'
    if humeur == 'colere':
        return f'<path class="i" d="M{x - l} {y} L{x + l} {y}" fill="none"/>'
    if humeur == 'parle':
        return f'<ellipse class="i" cx="{x}" cy="{y + 1}" rx="{l * 0.7}" ry="{l * 0.4}" fill="{C["rouge"]}"/>'
    return f'<path class="i" d="M{x - l * 0.6} {y} Q{x} {y + 3} {x + l * 0.6} {y}" fill="none"/>'


# ─── Personnages ────────────────────────────────────────────────────────────
# Chaque fonction rend le dessin à l'origine, pieds en (0, 0), tourné vers la
# droite. Les options usuelles : humeur, regard, pose.

def anansi(humeur='ruse', regard=(1, 0), pose='debout', **_):
    """L'araignée des contes akan : petite, vive, une écharpe de kente."""
    brun, tete = '#6E3D24', '#8F5434'
    out = ''
    jambes = [(-1, -30, -95), (-1, -10, -120), (-1, 15, -120), (-1, 35, -95),
              (1, -30, -95), (1, -10, -120), (1, 15, -120), (1, 35, -95)]
    for k, (cote, dy, gx) in enumerate(jambes):
        pied = (cote * (60 + (k % 4) * 22), 0 if pose != 'leve' or k % 4 else -60)
        d = f'M{cote * 20} {-72 + dy * 0.2} Q{cote * 75} {-130 + (k % 4) * 18} {pied[0]} {pied[1]}'
        out += trait(d, brun, 8)
    if pose == 'leve':  # une patte levée, qui demande ou montre
        out += trait('M30 -90 Q85 -150 120 -175', brun, 8)
    out += f'<ellipse class="i" cx="0" cy="-70" rx="48" ry="40" fill="{brun}"/>'
    # écharpe de kente : bandes or, vert, rouge
    cid = uid('k')
    out += (f'<clipPath id="{cid}"><ellipse cx="0" cy="-70" rx="48" ry="40"/></clipPath>'
            f'<g clip-path="url(#{cid})">'
            f'<path d="M-60 -95 L60 -55 L60 -38 L-60 -78 Z" fill="{C["or"]}"/>'
            f'<path d="M-60 -86 L60 -46 L60 -42 L-60 -82 Z" fill="{C["vert"]}"/>'
            f'<path d="M-60 -78 L60 -38 L60 -34 L-60 -74 Z" fill="{C["rouge"]}"/></g>'
            f'<ellipse class="i" cx="0" cy="-70" rx="48" ry="40" fill="none"/>')
    out += f'<circle class="i" cx="6" cy="-128" r="31" fill="{tete}"/>'
    out += yeux(-5, 19, -134, 8, humeur, regard, grands=True)
    out += bouche(8, -112, 9, humeur)
    if humeur == 'ruse':
        out += f'<path class="i" d="M-14 -152 L2 -147 M12 -147 L28 -152" fill="none"/>'
    return out


def humain(peau, habit, motif=None, taille=300, humeur='neutre', regard=(1, 0), pose='debout',
           coiffe=None, femme=False, barbe=False, collier=None, objet=None, **_):
    """Un humain à plat : jambes, pagne ou robe, bras selon la pose, tête."""
    h = taille
    t = h / 300
    out = ''
    epaule_y, hanche_y = -h * 0.72, -h * 0.40
    # jambes
    if pose == 'marche':
        out += trait(f'M-8 {hanche_y} L-30 0', peau, 15 * t)
        out += trait(f'M8 {hanche_y} L32 -4', peau, 15 * t)
    elif pose == 'assis':
        out += trait(f'M-10 {hanche_y + 30 * t} L40 {hanche_y + 32 * t} L44 0', peau, 15 * t)
    else:
        out += trait(f'M-12 {hanche_y} L-16 0', peau, 15 * t)
        out += trait(f'M12 {hanche_y} L16 0', peau, 15 * t)
    # vêtement
    bas = -h * (0.12 if femme else 0.30)
    cid = uid('v')
    robe = (f'M{-34 * t} {epaule_y} Q0 {epaule_y - 10 * t} {34 * t} {epaule_y} '
            f'L{(52 if femme else 40) * t} {bas} L{-(52 if femme else 40) * t} {bas} Z')
    out += f'<path class="i" d="{robe}" fill="{habit}"/>'
    if motif:
        out += f'<clipPath id="{cid}"><path d="{robe}"/></clipPath><g clip-path="url(#{cid})">{motif(t, epaule_y, bas)}</g>'
        out += f'<path class="i" d="{robe}" fill="none"/>'
    # bras
    bras = {
        'debout': [f'M-30 {epaule_y + 8} Q-46 {-h * 0.5} -40 {-h * 0.38}', f'M30 {epaule_y + 8} Q46 {-h * 0.5} 40 {-h * 0.38}'],
        'marche': [f'M-30 {epaule_y + 8} Q-50 {-h * 0.52} -54 {-h * 0.42}', f'M30 {epaule_y + 8} Q50 {-h * 0.55} 60 {-h * 0.46}'],
        'leve': [f'M-30 {epaule_y + 8} Q-46 {-h * 0.5} -40 {-h * 0.38}', f'M30 {epaule_y + 8} Q60 {-h * 0.8} 58 {-h * 0.98}'],
        'montre': [f'M-30 {epaule_y + 8} Q-46 {-h * 0.5} -40 {-h * 0.38}', f'M30 {epaule_y + 8} L{90 * t} {epaule_y - 6 * t}'],
        'bras_ouverts': [f'M-30 {epaule_y + 8} L{-95 * t} {epaule_y - 30 * t}', f'M30 {epaule_y + 8} L{95 * t} {epaule_y - 30 * t}'],
        'porte': [f'M-30 {epaule_y + 8} Q-40 {epaule_y - 40 * t} -20 {-h * 0.97}', f'M30 {epaule_y + 8} Q40 {epaule_y - 40 * t} 20 {-h * 0.97}'],
        'assis': [f'M-30 {epaule_y + 8} Q-40 {-h * 0.5} -10 {-h * 0.42}', f'M30 {epaule_y + 8} Q50 {-h * 0.5} 50 {-h * 0.42}'],
        'enlace': [f'M-30 {epaule_y + 8} Q-70 {-h * 0.55} -95 {-h * 0.48}', f'M30 {epaule_y + 8} Q70 {-h * 0.55} 95 {-h * 0.48}'],
    }[pose if pose in ('debout', 'marche', 'leve', 'montre', 'bras_ouverts', 'porte', 'assis', 'enlace') else 'debout']
    for d in bras:
        out += trait(d, peau, 12 * t)
    if objet == 'couteau':
        out += f'<path class="i" d="M{40 * t} {-h * 0.38} l{6 * t} {-58 * t} l{8 * t} {4 * t} l{-4 * t} {56 * t} Z" fill="#C9CED2"/>'
        out += f'<rect class="i" x="{36 * t}" y="{-h * 0.38}" width="{12 * t}" height="{22 * t}" fill="#5A3A22"/>'
    if objet == 'bois':
        for k in range(4):
            out += f'<rect class="i" x="{-60 * t}" y="{-h - 26 * t + k * 9 * t}" width="{120 * t}" height="{9 * t}" fill="#8A5A30" transform="rotate({(k - 1.5) * 3})"/>'
    if objet == 'baton':
        out += f'<path d="M{44 * t} {-h * 0.95} L{44 * t} 0" stroke="{ENCRE}" stroke-width="{9 * t}"/><path d="M{44 * t} {-h * 0.95} L{44 * t} 0" stroke="{C["or"]}" stroke-width="{5 * t}"/>'
    # cou, tête
    tete_y = -h * 0.84
    r = 26 * t
    out += f'<circle class="i" cx="0" cy="{tete_y}" r="{r}" fill="{peau}"/>'
    if collier:
        for k in range(9):
            a = math.pi * (0.15 + 0.7 * k / 8)
            out += f'<circle class="i" cx="{math.cos(a) * 24 * t}" cy="{epaule_y + 4 * t + math.sin(a) * 10 * t}" r="{3.6 * t}" fill="{collier[k % len(collier)]}"/>'
    if barbe:
        out += f'<path class="i" d="M{-r * 0.8} {tete_y + 4} Q0 {tete_y + r * 1.8} {r * 0.8} {tete_y + 4} Q0 {tete_y + r * 1.1} {-r * 0.8} {tete_y + 4}" fill="{ENCRE}"/>'
    out += yeux(-7 * t + 6 * t, 11 * t + 6 * t, tete_y - 3 * t, 5.5 * t, humeur, regard)
    out += bouche(5 * t, tete_y + 11 * t, 7 * t, humeur)
    if coiffe:
        out += coiffe(t, tete_y, r)
    return out


def motif_kente(t, haut, bas):
    out = ''
    y = haut
    k = 0
    while y < bas:
        coul = [C['vert'], C['rouge'], C['noir'], C['or']][k % 4]
        out += f'<rect x="-120" y="{y + 14 * t}" width="240" height="{6 * t}" fill="{coul}"/>'
        if k % 2 == 0:
            for x in range(-110, 110, int(24 * t) or 1):
                out += f'<rect x="{x}" y="{y + 2 * t}" width="{9 * t}" height="{9 * t}" fill="{C["vert"]}"/>'
        y += 26 * t
        k += 1
    return out


def motif_points(couleur):
    def m(t, haut, bas):
        out = ''
        for j, y in enumerate(range(int(haut), int(bas), max(1, int(18 * t)))):
            for x in range(-70 + (j % 2) * 9, 70, max(1, int(18 * t))):
                out += f'<circle cx="{x}" cy="{y}" r="{2.6 * t}" fill="{couleur}"/>'
        return out
    return m


def motif_bandes(c1, c2):
    def m(t, haut, bas):
        out = ''
        y, k = haut, 0
        while y < bas:
            out += f'<rect x="-120" y="{y}" width="240" height="{10 * t}" fill="{c1 if k % 2 else c2}"/>'
            y += 20 * t
            k += 1
        return out
    return m


def coiffe_bandeau(c):
    return lambda t, y, r: f'<path class="i" d="M{-r} {y - r * 0.45} Q0 {y - r * 0.85} {r} {y - r * 0.45} L{r} {y - r * 0.2} Q0 {y - r * 0.6} {-r} {y - r * 0.2} Z" fill="{c}"/>'


def coiffe_foulard(c):
    return lambda t, y, r: (f'<path class="i" d="M{-r * 1.05} {y - r * 0.2} Q{-r * 1.2} {y - r * 1.9} {r * 0.2} {y - r * 1.7} '
                            f'Q{r * 1.4} {y - r * 1.6} {r * 1.05} {y - r * 0.2} Q0 {y - r * 0.7} {-r * 1.05} {y - r * 0.2} Z" fill="{c}"/>')


def coiffe_isicholo(t, y, r):
    """Le large chapeau rouge des femmes mariées zouloues."""
    return (f'<path class="i" d="M{-r * 0.8} {y - r * 0.5} L{-r * 0.9} {y - r * 1.3} L{r * 0.9} {y - r * 1.3} L{r * 0.8} {y - r * 0.5} Z" fill="{C["rouge"]}"/>'
            f'<ellipse class="i" cx="0" cy="{y - r * 1.35}" rx="{r * 2.1}" ry="{r * 0.42}" fill="{C["rouge"]}"/>'
            f'<path d="M{-r * 0.85} {y - r * 0.75} L{r * 0.85} {y - r * 0.75}" stroke="{ENCRE}" stroke-width="{4 * t}"/>')


def coiffe_tresses(t, y, r):
    return ''.join(f'<path class="i" d="M{x * r} {y - r * 0.6} q{x * 6} {-r * 0.7} {x * 2} {-r * 0.9}" fill="none"/>' for x in (-0.7, -0.25, 0.25, 0.7))


def onyankopon(humeur='neutre', pose='debout', regard=(-1, 0), **_):
    return humain(C['peau2'], C['or'], motif_kente, 420, humeur, regard, pose,
                  coiffe=coiffe_bandeau(C['or']), barbe=True, objet='baton' if pose == 'debout' else None)


def aso(humeur='content', pose='debout', regard=(1, 0), **_):
    return humain(C['peau1'], C['indigo'], motif_points(C['blanc']), 280, humeur, regard, pose,
                  coiffe=coiffe_foulard(C['orange']), femme=True, collier=[C['or'], C['rouge']])


def unanana(humeur='neutre', pose='debout', regard=(1, 0), objet=None, **_):
    return humain(C['peau3'], '#A8542C', motif_bandes('#A8542C', '#4A2E1E'), 290, humeur, regard, pose,
                  coiffe=coiffe_isicholo, femme=True, collier=[C['blanc'], C['rouge'], C['noir'], C['indigo']], objet=objet)


def fillette(humeur='neutre', pose='debout', regard=(1, 0), **_):
    return humain(C['peau1'], '#D9B93A', motif_bandes('#D9B93A', C['vert']), 190, humeur, regard, pose,
                  coiffe=coiffe_tresses, femme=True, collier=[C['blanc'], C['indigo']])


def enfant(humeur='content', pose='debout', regard=(1, 0), couleur=None, **_):
    return humain(C['peau3'], couleur or C['creme'], None, 120, humeur, regard, pose)


def ancien(humeur='neutre', pose='debout', regard=(1, 0), couleur=None, **_):
    return humain(C['peau2'], couleur or C['vert'], motif_bandes(couleur or C['vert'], C['or']), 300, humeur, regard, pose, barbe=True)


def villageois(humeur='content', pose='debout', regard=(1, 0), couleur=None, femme=False, **_):
    return humain(C['peau1'], couleur or C['orange'], motif_points(C['creme']), 280, humeur, regard, pose,
                  femme=femme, coiffe=coiffe_foulard(C['indigo']) if femme else None)


def onini(mode='serpent', humeur='ruse', longueur=520, **_):
    """Le grand python : ondulant, ou étendu tout droit contre la branche."""
    vert, ventre = '#4E7A36', '#B9C46A'
    if mode == 'droit':
        d = f'M0 -14 L{longueur} -14'
        tete = (longueur + 30, -16)
    else:
        d = 'M0 -10 C 80 -90 160 60 240 -20 S 380 -120 430 -60 S 470 -10 500 -70'
        tete = (520, -88)
    out = trait(d, vert, 32, larg_encre=40)
    out += f'<path d="{d}" fill="none" stroke="{ventre}" stroke-width="9" stroke-dasharray="2 22" stroke-linecap="round"/>'
    out += f'<path d="{d}" fill="none" stroke="#2F4F22" stroke-width="14" stroke-dasharray="16 30" stroke-linecap="round"/>'
    hx, hy = tete
    out += f'<ellipse class="i" cx="{hx}" cy="{hy}" rx="38" ry="24" fill="{vert}"/>'
    out += yeux(hx - 2, hx + 18, hy - 8, 6, humeur, (1, 0))
    out += f'<path class="i" d="M{hx + 34} {hy + 6} l14 3 l-6 6 m6 -6 l8 -5" fill="none"/>'
    return out


def quadrupede(corps, longueur=300, hauteur=170, tete=None, queue=True, taches=None, oreilles='rondes',
               humeur='neutre', mode='debout', criniere=None, cornes=False, ventre=None, **_):
    """Une bête à quatre pattes, tournée vers la droite."""
    L, Hh = longueur, hauteur
    out = ''
    dos_y = -Hh * 0.62
    if mode == 'couche':
        dos_y = -Hh * 0.32
    pattes = [] if mode == 'couche' else [-L * 0.32, -L * 0.18, L * 0.18, L * 0.32]
    for k, x in enumerate(pattes):
        out += trait(f'M{x} {dos_y + Hh * 0.2} L{x + (4 if k % 2 else -4)} 0', corps, max(10, L * 0.055))
    if queue:
        out += trait(f'M{-L * 0.45} {dos_y} Q{-L * 0.7} {dos_y - Hh * 0.1} {-L * 0.62} {dos_y + Hh * 0.35}', corps, max(6, L * 0.025))
    cid = uid('q')
    corps_d = f'M{-L * 0.48} {dos_y} Q{-L * 0.48} {dos_y - Hh * 0.28} 0 {dos_y - Hh * 0.28} Q{L * 0.48} {dos_y - Hh * 0.28} {L * 0.46} {dos_y + Hh * 0.05} Q{L * 0.45} {dos_y + Hh * 0.38} 0 {dos_y + Hh * 0.38} Q{-L * 0.5} {dos_y + Hh * 0.38} {-L * 0.48} {dos_y} Z'
    out += f'<path class="i" d="{corps_d}" fill="{corps}"/>'
    if ventre:
        out += f'<clipPath id="{cid}"><path d="{corps_d}"/></clipPath><rect clip-path="url(#{cid})" x="{-L}" y="{dos_y + Hh * 0.2}" width="{2 * L}" height="{Hh}" fill="{ventre}"/>'
        out += f'<path class="i" d="{corps_d}" fill="none"/>'
    if taches:
        rnd = random.Random(int(L * 7 + Hh))
        for _ in range(int(L / 14)):
            x = rnd.uniform(-L * 0.42, L * 0.4)
            y = rnd.uniform(dos_y - Hh * 0.2, dos_y + Hh * 0.3)
            out += f'<circle cx="{x:.0f}" cy="{y:.0f}" r="{rnd.uniform(5, 9):.0f}" fill="none" stroke="{taches}" stroke-width="5"/>'
    # tête
    tx, ty = L * 0.5, dos_y - Hh * 0.18
    rt = tete or Hh * 0.27
    if criniere:
        out += f'<circle class="i" cx="{tx - rt * 0.2}" cy="{ty}" r="{rt * 1.55}" fill="{criniere}"/>'
    if oreilles == 'longues':
        out += f'<ellipse class="i" cx="{tx - rt * 0.2}" cy="{ty - rt * 1.4}" rx="{rt * 0.28}" ry="{rt * 0.95}" fill="{corps}" transform="rotate(-15 {tx} {ty})"/>'
        out += f'<ellipse class="i" cx="{tx + rt * 0.3}" cy="{ty - rt * 1.4}" rx="{rt * 0.28}" ry="{rt * 0.95}" fill="{corps}" transform="rotate(12 {tx} {ty})"/>'
    elif oreilles == 'rondes':
        out += f'<circle class="i" cx="{tx - rt * 0.55}" cy="{ty - rt * 0.85}" r="{rt * 0.35}" fill="{corps}"/>'
        out += f'<circle class="i" cx="{tx + rt * 0.45}" cy="{ty - rt * 0.85}" r="{rt * 0.35}" fill="{corps}"/>'
    elif oreilles == 'pointues':
        out += f'<path class="i" d="M{tx - rt * 0.7} {ty - rt * 0.5} l{rt * 0.2} {-rt * 0.8} l{rt * 0.4} {rt * 0.6} Z" fill="{corps}"/>'
        out += f'<path class="i" d="M{tx + rt * 0.2} {ty - rt * 0.6} l{rt * 0.3} {-rt * 0.7} l{rt * 0.3} {rt * 0.7} Z" fill="{corps}"/>'
    if cornes:
        out += f'<path class="i" d="M{tx - rt * 0.5} {ty - rt * 0.7} q{-rt * 0.5} {-rt * 0.8} {-rt * 0.1} {-rt * 1.1} M{tx + rt * 0.4} {ty - rt * 0.7} q{rt * 0.5} {-rt * 0.8} {rt * 0.1} {-rt * 1.1}" fill="none" stroke-width="6"/>'
    out += f'<ellipse class="i" cx="{tx}" cy="{ty}" rx="{rt * 1.05}" ry="{rt * 0.92}" fill="{corps}"/>'
    if taches:
        out += f'<circle cx="{tx - rt * 0.4}" cy="{ty - rt * 0.35}" r="4" fill="{taches}"/><circle cx="{tx - rt * 0.1}" cy="{ty - rt * 0.55}" r="4" fill="{taches}"/>'
    out += f'<ellipse class="i" cx="{tx + rt * 0.55}" cy="{ty + rt * 0.3}" rx="{rt * 0.5}" ry="{rt * 0.36}" fill="{ventre or corps}"/>'
    out += f'<ellipse cx="{tx + rt * 0.9}" cy="{ty + rt * 0.2}" rx="{rt * 0.12}" ry="{rt * 0.09}" fill="{ENCRE}"/>'
    out += yeux(tx + rt * 0.05, tx + rt * 0.45, ty - rt * 0.25, max(5, rt * 0.17), humeur, (1, 0))
    if humeur == 'colere':
        out += f'<path class="i" d="M{tx + rt * 0.25} {ty + rt * 0.55} l{rt * 0.15} {rt * 0.28} l{rt * 0.15} {-rt * 0.28} l{rt * 0.15} {rt * 0.28} l{rt * 0.15} {-rt * 0.28}" fill="{C["blanc"]}"/>'
    return out


def osebo(humeur='colere', mode='debout', **_):
    return quadrupede('#E2A93B', 330, 175, taches='#3A2414', oreilles='rondes', humeur=humeur, mode=mode, ventre='#F2D9A0')


def lion(humeur='neutre', mode='debout', **_):
    return quadrupede('#C9913E', 330, 190, criniere='#8A4F22', oreilles='rondes', humeur=humeur, mode=mode, ventre='#E3C48A')


def ane(humeur='neutre', mode='debout', **_):
    return quadrupede('#8D8A86', 280, 190, oreilles='longues', humeur=humeur, mode=mode, ventre='#C9C5BF')


def vache(humeur='content', **_):
    return quadrupede(C['creme'], 300, 190, taches='#5A3A22', oreilles='pointues', cornes=True, humeur=humeur)


def chevre(humeur='content', **_):
    return quadrupede('#B98A5A', 200, 140, oreilles='pointues', cornes=True, humeur=humeur)


def chien(humeur='content', **_):
    return quadrupede('#A8743F', 190, 120, oreilles='pointues', humeur=humeur)


def sungura(humeur='ruse', pose='debout', regard=(1, 0), **_):
    """Le lièvre, assis sur ses pattes arrière."""
    gris = '#9C8A74'
    out = f'<ellipse class="i" cx="0" cy="-50" rx="42" ry="50" fill="{gris}"/>'
    out += f'<ellipse class="i" cx="-26" cy="-8" rx="30" ry="10" fill="{gris}"/>'
    out += f'<ellipse class="i" cx="0" cy="-38" rx="22" ry="30" fill="{C["creme"]}"/>'
    out += f'<ellipse class="i" cx="-12" cy="-178" rx="11" ry="40" fill="{gris}" transform="rotate(-12 -12 -140)"/>'
    out += f'<ellipse class="i" cx="12" cy="-178" rx="11" ry="40" fill="{gris}" transform="rotate(10 12 -140)"/>'
    out += f'<circle class="i" cx="8" cy="-118" r="30" fill="{gris}"/>'
    out += yeux(0, 22, -124, 6, humeur, regard)
    out += f'<circle cx="34" cy="-112" r="4" fill="{ENCRE}"/>'
    out += bouche(28, -102, 6, humeur)
    if pose == 'montre':
        out += trait('M24 -70 L70 -90', gris, 9)
    return out


def kima(humeur='content', pose='assis', regard=(1, 0), **_):
    """Le singe : assis, accroché, ou à califourchon (`dos`)."""
    brun, face = '#7D5E46', '#E0BC8E'
    out = ''
    out += trait('M-30 -40 Q-110 -30 -100 -110 Q-92 -150 -60 -130', brun, 9)  # queue enroulée
    if pose == 'grimpe':
        out += trait('M-20 -80 L-40 -150', brun, 11) + trait('M20 -80 L40 -150', brun, 11)
        out += trait('M-18 -20 L-36 20', brun, 11) + trait('M18 -20 L36 20', brun, 11)
    elif pose == 'dos':
        out += trait('M-16 -30 L-50 0 L-70 10', brun, 11) + trait('M16 -30 L30 0', brun, 11)
        out += trait('M-20 -80 L30 -55', brun, 10) + trait('M20 -80 L60 -60', brun, 10)
    else:
        out += trait('M-20 -20 Q-40 0 -20 0', brun, 11) + trait('M20 -20 Q40 0 20 0', brun, 11)
        out += trait('M-24 -80 Q-56 -50 -30 -40', brun, 10)
        out += trait('M24 -80 Q70 -90 70 -130' if pose == 'lance' else 'M24 -80 Q56 -50 30 -40', brun, 10)
    out += f'<ellipse class="i" cx="0" cy="-60" rx="34" ry="44" fill="{brun}"/>'
    out += f'<ellipse class="i" cx="4" cy="-55" rx="20" ry="28" fill="{face}"/>'
    out += f'<circle class="i" cx="-26" cy="-128" r="12" fill="{face}"/><circle class="i" cx="34" cy="-128" r="12" fill="{face}"/>'
    out += f'<circle class="i" cx="4" cy="-128" r="30" fill="{brun}"/>'
    out += f'<ellipse class="i" cx="8" cy="-122" rx="22" ry="20" fill="{face}"/>'
    out += yeux(-2, 18, -128, 6, humeur, regard)
    out += bouche(10, -110, 7, humeur)
    return out


def papa(humeur='neutre', **_):
    """Le requin, de profil, tourné vers la droite ; l'eau est posée par-dessus."""
    gris, ventre = '#5E7C8C', '#D7E1E3'
    out = f'<path class="i" d="M-210 -40 L-270 -110 L-250 -40 L-275 20 Z" fill="{gris}"/>'
    out += f'<path class="i" d="M-40 -88 L-10 -165 L40 -84 Z" fill="{gris}"/>'
    corps = 'M-230 -40 Q-120 -110 60 -92 Q190 -80 230 -40 Q190 0 60 8 Q-120 20 -230 -40 Z'
    cid = uid('r')
    out += f'<path class="i" d="{corps}" fill="{gris}"/>'
    out += f'<clipPath id="{cid}"><path d="{corps}"/></clipPath><rect clip-path="url(#{cid})" x="-240" y="-36" width="480" height="60" fill="{ventre}"/>'
    out += f'<path class="i" d="{corps}" fill="none"/>'
    out += f'<path class="i" d="M20 -20 L-20 30 L50 -6 Z" fill="{gris}"/>'
    out += ''.join(f'<path class="i" d="M{100 + k * 14} -62 q-6 14 0 28" fill="none"/>' for k in range(3))
    out += yeux(160, 160, -60, 7, humeur, (1, 0))
    m = 'M150 -26 Q190 -18 222 -36' if humeur != 'ruse' else 'M150 -30 Q190 -6 222 -36'
    out += f'<path class="i" d="{m}" fill="none"/>'
    if humeur in ('ruse', 'parle', 'colere'):
        out += ''.join(f'<path d="M{160 + k * 12} -24 l5 8 l5 -8" fill="{C["blanc"]}" stroke="{ENCRE}" stroke-width="2"/>' for k in range(5))
    return out


def elephant(humeur='neutre', mode='debout', **_):
    """L'éléphant à une seule défense, tourné vers la droite."""
    gris = '#7F8387'
    if mode == 'couche':
        out = f'<path class="i" d="M-260 0 Q-280 -180 -40 -200 Q200 -210 240 -60 Q250 0 230 0 Z" fill="{gris}"/>'
        out += f'<path class="i" d="M210 -60 Q300 -40 330 0" fill="none" stroke-width="5"/>'
        out += trait('M200 -40 Q290 -10 320 0', gris, 34)
        out += f'<ellipse class="i" cx="90" cy="-140" rx="70" ry="80" fill="#8E9296"/>'
        out += yeux(200, 200, -110, 8, humeur)
        out += f'<path class="i" d="M205 -60 Q300 -60 340 -110 L345 -96 Q300 -40 210 -48 Z" fill="{C["creme"]}"/>'
        return out
    out = ''
    for x in (-190, -110, 90, 160):
        out += f'<rect class="i" x="{x}" y="-160" width="62" height="160" rx="12" fill="{gris}"/>'
    out += f'<path class="i" d="M-250 -150 Q-270 -360 -20 -380 Q230 -390 250 -210 Q260 -120 200 -110 L-230 -100 Q-260 -110 -250 -150 Z" fill="{gris}"/>'
    out += trait('M-250 -230 Q-300 -170 -280 -120', gris, 10)
    out += f'<path class="i" d="M210 -340 Q340 -350 330 -230 Q320 -170 300 -60 Q298 -20 330 -10 L320 4 Q270 -10 280 -60 Q290 -160 240 -200 Z" fill="{gris}"/>'
    out += f'<path class="i" d="M140 -330 Q20 -360 40 -230 Q60 -150 170 -180 Z" fill="#8E9296"/>'
    out += f'<path class="i" d="M260 -220 Q330 -200 380 -270 L392 -258 Q340 -180 262 -196 Z" fill="{C["creme"]}"/>'
    out += yeux(240, 240, -290, 9, humeur, (1, 0))
    if humeur == 'colere':
        out += f'<path class="i" d="M222 -312 L258 -302" fill="none"/>'
    return out


def mmoatia(humeur='surpris', pose='debout', regard=(1, 0), **_):
    """La petite fée des forêts akan : menue, une jupe de feuilles."""
    peau = '#8C5A3A'
    out = trait('M-10 -50 L-20 0 l-14 -4', peau, 9) + trait('M10 -50 L20 0 l-14 -4', peau, 9)  # pieds tournés à l'envers
    out += f'<path class="i" d="M-30 -100 L30 -100 L44 -40 L-44 -40 Z" fill="#5E8C3A"/>'
    for k in range(-3, 4):
        out += f'<path class="i" d="M{k * 12} -58 l-7 22 l14 0 Z" fill="#7BA84A"/>'
    bras = {'debout': ['M-26 -96 L-50 -60', 'M26 -96 L50 -60'], 'colle': ['M-26 -96 L40 -80', 'M26 -96 L60 -84'],
            'mange': ['M-26 -96 L-40 -60', 'M26 -96 L18 -124']}[pose if pose in ('debout', 'colle', 'mange') else 'debout']
    for d in bras:
        out += trait(d, peau, 8)
    out += f'<circle class="i" cx="0" cy="-130" r="30" fill="{peau}"/>'
    out += f'<path class="i" d="M-20 -154 Q-30 -190 -4 -176 Q4 -200 14 -174 Q36 -186 24 -152" fill="{ENCRE}"/>'
    out += yeux(-8, 14, -132, 8, humeur, regard, grands=True)
    out += bouche(4, -112, 7, humeur)
    return out


def poupee(collante=True, **_):
    """La poupée de bois enduite de sève, un bol d'igname à la main."""
    bois = '#A06A3A'
    out = f'<rect class="i" x="-24" y="-110" width="48" height="110" rx="10" fill="{bois}"/>'
    out += f'<circle class="i" cx="0" cy="-138" r="28" fill="{bois}"/>'
    out += yeux(-9, 9, -140, 4, 'neutre', (0, 0))
    out += trait('M22 -90 L54 -70', bois, 10)
    out += f'<path class="i" d="M40 -74 Q56 -50 74 -74 Z" fill="#E8DCC0"/><ellipse class="i" cx="57" cy="-76" rx="18" ry="6" fill="{C["blanc"]}"/>'
    if collante:
        out += ''.join(f'<path d="M{x} -100 q3 14 -2 26" stroke="#F4E6C8" stroke-width="4" fill="none" opacity="0.8"/>' for x in (-14, 0, 12))
        out += f'<path d="M-10 -158 q6 10 0 18" stroke="#F4E6C8" stroke-width="4" fill="none" opacity="0.8"/>'
    return out


def frelon():
    return (f'<ellipse class="i" cx="10" cy="-10" rx="16" ry="10" fill="#E8C34A" opacity="0.9" transform="rotate(-30 10 -10)"/>'
            f'<ellipse class="i" cx="0" cy="0" rx="18" ry="11" fill="{C["or"]}"/>'
            f'<path d="M-6 -10 L-6 10 M4 -11 L4 11" stroke="{ENCRE}" stroke-width="5"/>'
            f'<circle class="i" cx="18" cy="-2" r="7" fill="{ENCRE}"/>')


def calebasse(fermee=False, **_):
    out = f'<circle class="i" cx="0" cy="-60" r="58" fill="#C99A4A"/>'
    out += f'<path class="i" d="M-40 -100 Q0 -80 40 -100" fill="none"/>'
    out += ''.join(f'<path d="M{-30 + k * 15} -40 l6 10" stroke="#8A5A30" stroke-width="4"/>' for k in range(5))
    if fermee:
        out += f'<path class="i" d="M-30 -112 Q0 -130 30 -112 Z" fill="#7BA84A"/>'
    return out


PERSONNAGES = {
    'anansi': anansi, 'onyankopon': onyankopon, 'aso': aso, 'onini': onini, 'osebo': osebo,
    'mmoatia': mmoatia, 'kima': kima, 'papa': papa, 'sungura': sungura, 'unanana': unanana,
    'elephant': elephant, 'fillette': fillette, 'enfant': enfant, 'ancien': ancien,
    'villageois': villageois, 'lion': lion, 'ane': ane, 'vache': vache, 'chevre': chevre,
    'chien': chien, 'poupee': poupee, 'calebasse': calebasse,
}


# ─── Décors ─────────────────────────────────────────────────────────────────

CIELS = {
    'jour': ('#BFDDE6', '#D5E9EE'),
    'soir': ('#C9674A', '#E9A56B'),
    'nuit': ('#1F2C4A', '#2E3E63'),
}
SOLS = {'savane': ('#D8B26A', '#C69A52'), 'foret': ('#6E8B3D', '#5B7632'), 'mer': ('#3E7FA3', '#2F6A8C')}


def ciel(type_ciel):
    haut, bas = CIELS[type_ciel]
    out = f'<rect x="0" y="0" width="{W}" height="{H}" fill="{bas}"/><rect x="0" y="0" width="{W}" height="300" fill="{haut}"/>'
    if type_ciel == 'jour':
        out += f'<circle class="i" cx="1320" cy="150" r="70" fill="#F7D774"/>'
    elif type_ciel == 'soir':
        out += f'<circle class="i" cx="300" cy="420" r="110" fill="#F2C14E"/>'
    else:
        rnd = random.Random(3)
        out += ''.join(f'<circle cx="{rnd.randint(0, W)}" cy="{rnd.randint(0, 520)}" r="{rnd.choice((2, 2, 3))}" fill="#F4E6C8"/>' for _ in range(70))
        out += f'<circle class="i" cx="1280" cy="140" r="56" fill="#F4E6C8"/><circle cx="1304" cy="128" r="50" fill="#2E3E63"/>'
    return out


def sol(type_sol, nuit=False):
    c1, c2 = SOLS[type_sol]
    if type_sol == 'mer':
        out = f'<rect x="0" y="{SOL - 40}" width="{W}" height="{H}" fill="{c1}"/>'
        out += ''.join(f'<path d="M{x} {SOL + 20 + (x // 200 % 3) * 60} q30 -16 60 0 q30 16 60 0" fill="none" stroke="#9CC6DA" stroke-width="5"/>' for x in range(0, W, 200))
        return out
    out = f'<rect x="0" y="{SOL - 30}" width="{W}" height="{H}" fill="{c1}"/>'
    out += f'<path d="M0 {SOL - 30} Q400 {SOL - 70} 800 {SOL - 40} T1600 {SOL - 50} L1600 {SOL - 10} L0 {SOL - 10} Z" fill="{c2}"/>'
    rnd = random.Random(len(type_sol))
    for _ in range(26):
        x, y = rnd.randint(0, W), rnd.randint(SOL, H - 20)
        out += f'<path d="M{x} {y} l-8 -22 M{x} {y} l0 -28 M{x} {y} l8 -22" stroke="{c2}" stroke-width="4"/>'
    if nuit:
        out += f'<rect x="0" y="0" width="{W}" height="{H}" fill="#101830" opacity="0.28"/>'
    return out


def el_case(x, s=1.0):
    return g(f'<rect class="i" x="-90" y="-130" width="180" height="130" fill="#C98E55"/>'
             f'<path class="i" d="M-30 0 L-30 -80 Q0 -100 30 -80 L30 0 Z" fill="#3A2414"/>'
             f'<path class="i" d="M-130 -120 L0 -250 L130 -120 Z" fill="#B88A3A"/>'
             + ''.join(f'<path d="M{-100 + k * 25} -125 L{-20 + k * 6} -230" stroke="#8A6424" stroke-width="3"/>' for k in range(9)),
             x, SOL, s)


def el_arbre(x, s=1.0):  # acacia à tête plate
    return g(trait('M0 0 L-10 -170 M-10 -170 L-80 -230 M-10 -170 L50 -250', '#5A3A22', 20)
             + f'<ellipse class="i" cx="-20" cy="-260" rx="170" ry="48" fill="#5B7632"/>'
             f'<ellipse class="i" cx="40" cy="-290" rx="110" ry="36" fill="#6E8B3D"/>', x, SOL, s)


def el_fromager(x, s=1.0):  # kapokier aux racines en contreforts
    return g(f'<path class="i" d="M-140 0 Q-60 -40 -50 -200 L-40 -520 L40 -520 L50 -200 Q60 -40 150 0 Z" fill="#8C7A68"/>'
             f'<path class="i" d="M-60 -20 L-30 -160 M60 -20 L30 -160" fill="none"/>'
             + trait('M0 -500 L-200 -620 M0 -480 L210 -600 M0 -520 L-20 -700', '#7A6A58', 26)
             + f'<ellipse class="i" cx="-200" cy="-640" rx="160" ry="60" fill="#4F6E35"/>'
             f'<ellipse class="i" cx="200" cy="-620" rx="170" ry="60" fill="#5B7632"/>'
             f'<ellipse class="i" cx="-10" cy="-720" rx="190" ry="70" fill="#6E8B3D"/>', x, SOL, s)


def el_palmier(x, s=1.0):
    out = f'<path class="i" d="M-14 0 Q-30 -200 20 -400 L40 -396 Q4 -200 14 0 Z" fill="#8A6A44"/>'
    for a in (-160, -120, -60, -20, 30, 70, 120, 160):
        r = math.radians(a)
        out += f'<path class="i" d="M30 -400 Q{30 + math.cos(r) * 110} {-440 + math.sin(r) * 30} {30 + math.cos(r) * 200} {-380 + abs(math.sin(r)) * 60} Q{30 + math.cos(r) * 100} {-420} 30 -396 Z" fill="#4F7A36"/>'
    return g(out, x, SOL, s)


def el_bananier(x, s=1.0):
    out = f'<rect class="i" x="-14" y="-240" width="28" height="240" fill="#7B8A3A"/>'
    for a, l in ((-150, 200), (-110, 180), (-40, 190), (-10, 170), (30, 160)):
        r = math.radians(a)
        out += f'<path class="i" d="M0 -230 Q{math.cos(r) * l * 0.6} {-300 + math.sin(r) * 60} {math.cos(r) * l} {-230 + math.sin(r) * l * 0.5} Q{math.cos(r) * l * 0.5} {-250} 0 -226 Z" fill="#6FA040"/>'
    return g(out, x, SOL, s)


def el_mkuyu(x, s=1.0, penche=True):  # figuier penché au-dessus de l'eau
    out = trait('M0 0 Q40 -160 180 -260' if penche else 'M0 0 L0 -260', '#5A3A22', 34)
    out += trait('M150 -240 L320 -300 M120 -220 L230 -170', '#5A3A22', 16)
    out += f'<ellipse class="i" cx="200" cy="-330" rx="220" ry="90" fill="#3F6B30"/><ellipse class="i" cx="120" cy="-370" rx="150" ry="70" fill="#4F7A36"/>'
    rnd = random.Random(7)
    out += ''.join(f'<circle class="i" cx="{rnd.randint(40, 380)}" cy="{rnd.randint(-380, -260)}" r="9" fill="#C0563A"/>' for _ in range(14))
    return g(out, x, SOL - 30, s)


def el_odum(x, s=1.0):
    return g(f'<path class="i" d="M-60 0 L-40 -420 L40 -420 L60 0 Z" fill="#6A5240"/>'
             f'<ellipse class="i" cx="0" cy="-460" rx="260" ry="120" fill="#3F6B30"/><ellipse class="i" cx="-80" cy="-520" rx="160" ry="80" fill="#4F7A36"/>', x, SOL, s)


def el_chemin(x, s=1.0):
    return f'<path d="M{x - 60} {SOL - 20} L{x + 60} {SOL - 20} L{x + 320} {H} L{x - 320} {H} Z" fill="#E7CD94"/>'


def el_pierres(x, s=1.0):
    return ''.join(g(f'<ellipse class="i" cx="0" cy="-22" rx="{40 + k * 8}" ry="26" fill="#ECE6D8"/>', x + k * 70 - 100, SOL + (k % 2) * 30, s) for k in range(4))


def el_feu(x, s=1.0):
    return g(f'<path class="i" d="M-50 0 L50 -10 M-50 -10 L50 0" stroke-width="10"/>'
             f'<path class="i" d="M-40 -6 Q-50 -80 -10 -120 Q-10 -70 10 -60 Q20 -110 40 -130 Q60 -60 40 -6 Z" fill="{C["orange"]}"/>'
             f'<path d="M-16 -8 Q-20 -50 0 -70 Q10 -40 20 -8 Z" fill="#F7D774"/>', x, SOL + 60, s)


def el_fosse(x, s=1.0, couverte=False):
    out = f'<ellipse class="i" cx="0" cy="0" rx="190" ry="44" fill="#2A1A10"/>'
    if couverte:
        out += ''.join(f'<path class="i" d="M{-200 + k * 40} {-10 + (k % 2) * 14} L{-120 + k * 40} {10 - (k % 2) * 10}" stroke-width="8" stroke="#6A4A2A"/>' for k in range(9))
        out += f'<ellipse cx="0" cy="0" rx="190" ry="44" fill="#7A8A3A" opacity="0.55"/>'
    return g(out, x, SOL + 80, s)


def el_vague(x, s=1.0):
    return g(f'<path class="i" d="M-120 0 Q-60 -60 0 -30 Q-30 -10 -10 10 Q60 -40 120 0 Z" fill="#5E9CBE"/>', x, SOL + 40, s)


def ventre_elephant():
    """L'intérieur de l'éléphant : un pays entier sous une voûte de chair."""
    out = f'<rect x="0" y="0" width="{W}" height="{H}" fill="#B65C5A"/>'
    out += f'<path d="M0 0 L{W} 0 L{W} 340 Q{W * 0.75} 250 {W / 2} 300 Q{W * 0.25} 360 0 280 Z" fill="#8E3F40"/>'
    out += ''.join(f'<path d="M{x} 0 Q{x + 40} 150 {x - 10} 300" stroke="#7A3234" stroke-width="10" fill="none"/>' for x in range(80, W, 220))
    out += f'<path d="M0 520 Q400 440 800 500 T1600 470 L1600 {H} L0 {H} Z" fill="#7FA04A"/>'
    out += f'<path d="M0 620 Q500 560 900 640 T1600 600" stroke="#5E9CBE" stroke-width="36" fill="none"/>'
    return out


ELEMENTS = {
    'case': el_case, 'arbre': el_arbre, 'fromager': el_fromager, 'palmier': el_palmier,
    'bananier': el_bananier, 'mkuyu': el_mkuyu, 'odum': el_odum, 'chemin': el_chemin,
    'pierres': el_pierres, 'feu': el_feu, 'fosse': el_fosse, 'vague': el_vague,
}


def decor(ciel_type, sol_type, elements):
    out = ciel(ciel_type) + sol(sol_type, nuit=ciel_type == 'nuit')
    for el in elements:
        nom, x = el[0], el[1]
        s = el[2] if len(el) > 2 else 1.0
        extra = el[3] if len(el) > 3 else {}
        out += ELEMENTS[nom](x, s, **extra)
    return out


# ─── Effets de manga (dans le repère de la case cadrée) ────────────────────

def lignes_vitesse(cx, cy, w, h, n=48, couleur=ENCRE):
    rnd = random.Random(int(cx + cy))
    out = ''
    R = max(w, h)
    for k in range(n):
        a = 2 * math.pi * k / n + rnd.uniform(-0.04, 0.04)
        r1 = R * rnd.uniform(0.32, 0.45)
        out += (f'<path d="M{cx + math.cos(a) * R:.0f} {cy + math.sin(a) * R:.0f} L{cx + math.cos(a) * r1:.0f} {cy + math.sin(a) * r1:.0f}" '
                f'stroke="{couleur}" stroke-width="{rnd.choice((2, 3, 4))}" opacity="0.55"/>')
    return out


def eclat(cx, cy, r=60, couleur='#F7D774'):
    pts = []
    for k in range(16):
        a = math.pi * k / 8
        rr = r if k % 2 == 0 else r * 0.45
        pts.append(f'{cx + math.cos(a) * rr:.0f},{cy + math.sin(a) * rr:.0f}')
    return f'<polygon class="i" points="{" ".join(pts)}" fill="{couleur}"/>'


def gouttes(x, y, n=3, couleur='#9CC6DA'):
    return ''.join(f'<path class="i" d="M{x + k * 18} {y + (k % 2) * 10} q-8 14 0 18 q8 -4 0 -18 Z" fill="{couleur}"/>' for k in range(n))


def pluie(x0, y0, w, h):
    rnd = random.Random(11)
    return ''.join(f'<path d="M{x0 + rnd.uniform(0, w):.0f} {y0 + rnd.uniform(0, h):.0f} l-10 30" stroke="#9CC6DA" stroke-width="4"/>' for _ in range(60))


def bulle_pensee(cx, cy, r, contenu):
    """Une bulle de pensée qui contient une image, jamais un mot."""
    out = f'<circle class="i" cx="{cx - r * 0.9}" cy="{cy + r * 1.25}" r="{r * 0.12}" fill="{C["blanc"]}"/>'
    out += f'<circle class="i" cx="{cx - r * 0.6}" cy="{cy + r * 1.0}" r="{r * 0.2}" fill="{C["blanc"]}"/>'
    out += f'<ellipse class="i" cx="{cx}" cy="{cy}" rx="{r * 1.2}" ry="{r}" fill="{C["blanc"]}"/>'
    return out + contenu


def coeur(cx, cy, r, couleur=C['rouge']):
    return (f'<path class="i" d="M{cx} {cy + r * 0.8} C{cx - r * 1.6} {cy - r * 0.3} {cx - r * 0.6} {cy - r * 1.3} {cx} {cy - r * 0.4} '
            f'C{cx + r * 0.6} {cy - r * 1.3} {cx + r * 1.6} {cy - r * 0.3} {cx} {cy + r * 0.8} Z" fill="{couleur}"/>')


def eau_devant(y=SOL - 30, opacite=0.6):
    """La surface de l'eau posée devant ce qui nage."""
    return (f'<rect x="0" y="{y}" width="{W}" height="{H}" fill="#3E7FA3" opacity="{opacite}"/>'
            + ''.join(f'<path d="M{x} {y} q30 -14 60 0 q30 14 60 0" fill="none" stroke="#9CC6DA" stroke-width="5"/>' for x in range(0, W, 120)))


# ─── Une case ───────────────────────────────────────────────────────────────

STYLE = (f'<style>.i{{stroke:{ENCRE};stroke-width:3.2;stroke-linejoin:round;stroke-linecap:round;'
         'vector-effect:non-scaling-stroke}</style>')


def case(fond, acteurs, cadre, devant='', effets='', largeur=800):
    """Rend une case : décor (SVG du monde), acteurs, puis le cadrage.

    acteurs : [(nom, x, y, échelle, miroir, options)]
    cadre   : (x, y, w, h) dans le monde
    effets  : SVG dans le repère du monde, posé au-dessus de tout
    """
    x0, y0, w, h = cadre
    hauteur = round(largeur * h / w)
    corps = fond
    for a in acteurs:
        nom, x, y, s, miroir = a[:5]
        opts = a[5] if len(a) > 5 else {}
        rot = opts.pop('rot', 0) if isinstance(opts, dict) else 0
        corps += g(PERSONNAGES[nom](**opts), x, y, s, miroir, rot)
    corps += devant + effets
    cid = uid('cadre')
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="{x0} {y0} {w} {h}" width="{largeur}" height="{hauteur}">'
            f'{STYLE}<clipPath id="{cid}"><rect x="{x0}" y="{y0}" width="{w}" height="{h}"/></clipPath>'
            f'<g clip-path="url(#{cid})">{corps}</g>'
            f'<rect x="{x0}" y="{y0}" width="{w}" height="{h}" fill="none" stroke="{ENCRE}" stroke-width="10" vector-effect="non-scaling-stroke"/>'
            f'</svg>'), largeur, hauteur
