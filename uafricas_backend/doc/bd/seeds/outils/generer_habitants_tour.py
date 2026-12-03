"""Génère les habitants du Tour d'Afrique (feature 025) dans le style du griot (formes plates, 160×160).

Usage : python3 generer_habitants_tour.py uafricas_frontend/public/images/jeu/habitants
"""
import sys, os
sortie = sys.argv[1]

TETES = {
 'foulard': '<path d="M54 56 Q54 28 80 28 Q106 28 106 56 Q104 44 80 42 Q56 44 54 56 Z" fill="{a}"/><path d="M98 34 Q116 30 112 46 Q108 40 100 42 Z" fill="{a}"/><path d="M56 46 Q80 38 104 46" stroke="{b}" stroke-width="3" fill="none"/>',
 'bonnet':  '<path d="M56 52 Q58 30 80 30 Q102 30 104 52 Z" fill="{a}"/><path d="M57 48 h46" stroke="{b}" stroke-width="3"/>',
 'chapeau': '<ellipse cx="80" cy="44" rx="40" ry="8" fill="{a}"/><path d="M62 44 Q64 22 80 22 Q96 22 98 44 Z" fill="{a}"/><path d="M63 40 h34" stroke="{b}" stroke-width="3"/>',
 'turban':  '<path d="M55 54 Q52 26 80 26 Q108 26 105 54 Q96 40 80 40 Q64 40 55 54 Z" fill="{a}"/><path d="M60 36 Q80 46 100 34 M58 44 Q80 52 102 42" stroke="{b}" stroke-width="3" fill="none"/>',
 'tresses': '<path d="M56 60 Q54 34 80 34 Q106 34 104 60 Q98 44 80 44 Q62 44 56 60 Z" fill="#2B1A10"/><path d="M62 40 v-8 M70 37 v-9 M80 36 v-10 M90 37 v-9 M98 40 v-8" stroke="#2B1A10" stroke-width="4" stroke-linecap="round"/>',
 'calot':   '<path d="M58 46 Q60 32 80 32 Q100 32 102 46 Z" fill="{a}"/><path d="M60 42 h40" stroke="{b}" stroke-width="2" stroke-dasharray="3 3"/>',
 'gris':    '<path d="M57 58 Q56 36 80 36 Q104 36 103 58 Q98 46 80 46 Q62 46 57 58 Z" fill="#d9d4cc"/>',
}

OBJETS = {
 'panier': '<ellipse cx="132" cy="54" rx="18" ry="8" fill="#a8732f"/><path d="M114 54 Q116 72 132 72 Q148 72 150 54 Z" fill="#c8913f"/><path d="M118 60 h28 M120 66 h24" stroke="#7a4a12" stroke-width="2"/><circle cx="126" cy="50" r="5" fill="#e0662a"/><circle cx="136" cy="49" r="5" fill="#228B22"/>',
 'poisson': '<path d="M118 66 Q134 52 150 66 Q134 80 118 66 Z" fill="#7fb3c9"/><path d="M150 66 l8 -7 v14 Z" fill="#7fb3c9"/><circle cx="126" cy="64" r="2" fill="#2B1A10"/>',
 'tambour': '<rect x="120" y="58" width="24" height="30" rx="5" fill="#8a5a2b"/><ellipse cx="132" cy="58" rx="12" ry="4" fill="#f6e3c0"/><path d="M122 66 l20 14 M142 66 l-20 14" stroke="#7a4a12" stroke-width="1.5"/>',
 'tissu':   '<path d="M118 52 h30 v34 h-30 Z" fill="{b}"/><path d="M118 60 h30 M118 70 h30 M118 80 h30" stroke="{a}" stroke-width="3"/><path d="M126 52 v34 M138 52 v34" stroke="#f6e3c0" stroke-width="2" opacity=".7"/>',
 'houe':    '<rect x="130" y="40" width="5" height="56" rx="2" fill="#6b3a12" transform="rotate(14 132 68)"/><path d="M134 38 h18 l-4 10 h-14 Z" fill="#8a8f96" transform="rotate(14 132 68)"/>',
 'conte':   '<circle cx="138" cy="50" r="10" fill="#FFC24B" opacity=".9"/><path d="M131 50 l5 5 l9 -11" stroke="#7a4a12" stroke-width="3" fill="none" stroke-linecap="round"/>',
 'livre':   '<path d="M116 56 l18 4 v26 l-18 -4 Z" fill="{b}"/><path d="M134 60 l18 -4 v26 l-18 4 Z" fill="{a}"/><path d="M134 60 v26" stroke="#2B1A10" stroke-width="1.5"/>',
 'canne':   '<rect x="134" y="50" width="5" height="96" rx="2.5" fill="#6b3a12"/><path d="M136 50 q0 -10 10 -10" stroke="#6b3a12" stroke-width="5" fill="none" stroke-linecap="round"/>',
 'salut':   '',
}

def svg(nom_fichier, titre, peau, ombre, habit, accent, tete, objet, sourire='large'):
    t = TETES[tete].format(a=accent, b=habit if tete != 'foulard' else '#f6e3c0')
    o = OBJETS[objet].format(a=accent, b=habit)
    bouche = '<path d="M70 72 q10 9 20 0" stroke="#2B1A10" stroke-width="3" fill="none" stroke-linecap="round"/>' if sourire == 'large' else '<path d="M73 73 q7 5 14 0" stroke="#2B1A10" stroke-width="3" fill="none" stroke-linecap="round"/>'
    bras_droit = '<path d="M116 110 Q134 96 132 72" stroke="{h}" stroke-width="12" stroke-linecap="round" fill="none"/><circle cx="132" cy="68" r="7" fill="{p}"/>'.format(h=habit, p=peau)
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 160 160" role="img" aria-label="{titre}">
  <title>{titre}</title>
  <ellipse cx="80" cy="152" rx="46" ry="5" fill="#000" opacity=".12"/>
  <path d="M38 150 Q40 98 80 92 Q120 98 122 150 Z" fill="{habit}"/>
  <path d="M80 92 L72 112 L80 150 L88 112 Z" fill="{accent}" opacity=".9"/>
  <path d="M50 120 h60 M47 134 h66" stroke="{accent}" stroke-width="3" stroke-linecap="round" opacity=".7"/>
  <path d="M44 112 Q40 124 52 124" stroke="{habit}" stroke-width="12" stroke-linecap="round" fill="none"/>
  {bras_droit}
  {o}
  <rect x="73" y="80" width="14" height="14" rx="4" fill="{ombre}"/>
  <circle cx="80" cy="62" r="24" fill="{peau}"/>
  <circle cx="57" cy="64" r="5" fill="{ombre}"/>
  <circle cx="103" cy="64" r="5" fill="{ombre}"/>
  {t}
  <path d="M65 55 q6 -3 12 0 M83 55 q6 -3 12 0" stroke="#2B1A10" stroke-width="2.5" fill="none" stroke-linecap="round"/>
  <circle cx="71" cy="63" r="3" fill="#2B1A10"/>
  <circle cx="89" cy="63" r="3" fill="#2B1A10"/>
  {bouche}
</svg>
'''

HABITANTS = [
 ('marchande',   'La marchande et son panier de fruits', '#8B5A3C', '#6E4429', '#2B6CB0', '#FFC24B', 'foulard', 'panier'),
 ('pecheur',     'Le pêcheur et son poisson',            '#6E4429', '#563321', '#1C7C7C', '#f6e3c0', 'chapeau', 'poisson'),
 ('musicien',    'Le musicien et son tambour',           '#7A4B30', '#5f3a24', '#7B2D8B', '#FFC24B', 'bonnet',  'tambour'),
 ('tisserande',  'La tisserande et son tissu',           '#9A6646', '#7a4f35', '#C0392B', '#228B22', 'tresses', 'tissu'),
 ('cultivateur', 'Le cultivateur et sa houe',            '#5d3a26', '#47291a', '#3E7D32', '#E9A23B', 'chapeau', 'houe'),
 ('conteuse',    'La conteuse',                          '#8B5A3C', '#6E4429', '#A54A1C', '#FFC24B', 'turban',  'conte'),
 ('etudiant',    "L'étudiant et son livre",              '#7A4B30', '#5f3a24', '#2B2D6E', '#FF8746', 'calot',   'livre'),
 ('ainee',       "L'aînée et sa canne",                  '#6E4429', '#563321', '#6b4c2a', '#e0c08a', 'gris',    'canne', 'doux'),
 ('generique',   'Un habitant du pays, souriant, qui vous accueille', '#8B5A3C', '#6E4429', '#E0662A', '#FFC24B', 'calot', 'salut'),
]
os.makedirs(sortie, exist_ok=True)
for h in HABITANTS:
    with open(os.path.join(sortie, h[0] + '.svg'), 'w') as f:
        f.write(svg(*h))
print(len(HABITANTS), 'habitants')
