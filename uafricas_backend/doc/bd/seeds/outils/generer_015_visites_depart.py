#!/usr/bin/env python3
"""
Génère le seed 015 : les 6 visites guidées de départ (feature 023, T030).

    python3 -I uafricas_backend/doc/bd/seeds/outils/generer_015_visites_depart.py

Entrées : `uafricas_frontend/public/medias-jeu/catalogue.json` (auteur, licence,
source et dimensions de chaque média) et les définitions plus bas, écrites à
la main : chaque point d'intérêt a été placé en regardant l'image (u, v ∈ [0, 1]
de gauche à droite et de haut en bas ; tolérance en % de la largeur pour une
photo, en degrés pour un panorama).

Sorties, dans `uafricas_backend/doc/bd/seeds/` :
  - 015_jeu_visites_depart.sql : sites manquants, épreuves, visites, arrêts,
    points (idempotent, aucun UUID en dur) ;
  - 015_jeu_visites_depart.tsv : fichier source → nom opaque, lu par le .sh.
"""
import json
import uuid
from pathlib import Path

ICI = Path(__file__).resolve().parent
RACINE = ICI.parents[4]
CATALOGUE = RACINE / 'uafricas_frontend/public/medias-jeu/catalogue.json'
SORTIE_SQL = ICI.parent / '015_jeu_visites_depart.sql'
SORTIE_TSV = ICI.parent / '015_jeu_visites_depart.tsv'

# Espace de noms PROPRE à ce seed (distinct de 014) : les noms servis restent
# opaques et reproductibles.
ESPACE = uuid.UUID('2b8e7d51-94c3-4a6f-b0e2-7f1c5a9d3e64')
DOSSIER_SERVI = '/uploads/jeu/visites'

CAT = {m['fichier']: m for m in json.loads(CATALOGUE.read_text(encoding='utf-8'))}

LICENCES = {
    'domaine public': 'domaine_public', 'cc0': 'cc0', 'cc0 1.0': 'cc0',
}


def licence_code(libelle: str) -> str:
    l = libelle.lower().strip()
    if l in LICENCES:
        return LICENCES[l]
    if l.startswith('cc by-sa'):
        return 'cc_by_sa'
    if l.startswith('cc by'):
        return 'cc_by'
    if l.startswith('cc0'):
        return 'cc0'
    if 'public' in l:
        return 'domaine_public'
    raise ValueError(f'Licence non autorisée pour une visite : {libelle}')


def opaque(fichier: str) -> str:
    return f'{uuid.uuid5(ESPACE, fichier)}.jpg'


def sql(t):
    return 'NULL' if t is None else "'" + str(t).replace("'", "''") + "'"


# ─── Sites (créés s'ils manquent, rattachés à la fiche pays par ISO2) ────────
SITES = [
    # (iso, nom, ville, latitude, longitude, description)
    ('ET', 'Églises rupestres de Lalibela', 'Lalibela', 12.0317, 39.0411,
     'Onze églises monolithes creusées dans la roche volcanique aux XIIᵉ et XIIIᵉ siècles, sous le règne du roi Lalibela. Lieu de pèlerinage de l\'Église orthodoxe éthiopienne, inscrit au patrimoine mondial de l\'UNESCO en 1978.'),
    ('ZW', 'Grand Zimbabwe', 'Masvingo', -20.2675, 30.9337,
     'Ruines de la capitale d\'un royaume shona prospère du XIᵉ au XVᵉ siècle : enceintes de pierres sèches assemblées sans mortier. Le site a donné son nom au pays ; inscrit au patrimoine mondial en 1986.'),
    ('ML', 'Grande mosquée de Djenné', 'Djenné', 13.9053, -4.5552,
     'Plus grand édifice en terre crue du monde, reconstruit en 1907 sur le plan de la mosquée médiévale. Son enduit est refait chaque année lors d\'une fête collective, le crépissage.'),
    ('ML', 'Tombouctou', 'Tombouctou', 16.7735, -3.0074,
     'Ville caravanière aux portes du Sahara, foyer intellectuel du monde musulman aux XVᵉ et XVIᵉ siècles. Ses mosquées de terre — Djingareyber, Sankoré, Sidi Yahia — et ses manuscrits en font un site du patrimoine mondial.'),
    ('ZA', 'Montagne de la Table', 'Le Cap', -33.9628, 18.4098,
     'Montagne au sommet plat qui domine Le Cap, souvent coiffée d\'un nuage que les Capétois appellent « la nappe ». Son plateau fait partie du parc national de la Table, au cœur de la région florale du Cap.'),
    # Gorée n'existait qu'en local (seeds-locaux/98) : sans elle, la visite de
    # Gorée n'avait pas de site en production et tout le seed était refusé.
    ('SN', 'Île de Gorée', 'Dakar', 14.6672, -17.3986,
     'Petite île au large de Dakar, comptoir de la traite atlantique du XVᵉ au XIXᵉ siècle. Sa Maison des Esclaves et ses rues sans voitures en font un lieu de mémoire, inscrit au patrimoine mondial de l\'UNESCO en 1978.'),
]

# ─── Épreuves propres aux sites (choix, saisies, jouables) ──────────────────
# Clé : identifiant local ; énoncés AUTONOMES (servis aussi hors visite).
EPREUVES = {
    'lalibela_roi': ('ET', 'Sous le règne de quel roi les églises rupestres de Lalibela ont-elles été creusées ?',
                     ['Ezana', 'Gebre Mesqel Lalibela', 'Fasilides', 'Menelik II'], 2,
                     'Elles ont été creusées sous le roi Gebre Mesqel Lalibela, de la dynastie Zagwé, vers la fin du XIIᵉ et le début du XIIIᵉ siècle ; la ville porte son nom.', 2),
    'lalibela_creusees': ('ET', 'Comment les églises de Lalibela ont-elles été construites ?',
                          ['Assemblées en blocs de pierre taillés', 'Creusées d\'un seul tenant dans la roche', 'Bâties en briques de terre crue', 'Taillées dans des falaises puis déplacées'], 2,
                          'Ce sont des églises monolithes : chacune a été creusée de haut en bas dans la roche volcanique, en dégageant d\'abord une tranchée tout autour.', 1),
    'zimbabwe_murs': ('ZW', 'Quelle est la particularité des murs du Grand Zimbabwe ?',
                      ['Des pierres assemblées sans mortier', 'Des briques cuites liées à la chaux', 'De la terre crue sur une armature de bois', 'Des blocs de béton romain'], 1,
                      'Les murs, hauts parfois de plus de 10 m, sont faits de blocs de granite taillés et empilés à sec, sans aucun mortier.', 2),
    'zimbabwe_oiseau': ('ZW', 'Quel animal, sculpté dans la stéatite et retrouvé au Grand Zimbabwe, figure sur le drapeau du Zimbabwe ?',
                        ['Un lion', 'Un oiseau', 'Un léopard', 'Une antilope'], 2,
                        'Les « oiseaux du Zimbabwe », sculptés dans la stéatite, ont été retrouvés sur le site ; l\'un d\'eux est devenu l\'emblème national et figure sur le drapeau.', 1),
    'djenne_crepissage': ('ML', 'Comment l\'enduit de terre de la grande mosquée de Djenné est-il entretenu ?',
                          ['Il est refait chaque année lors d\'une fête collective', 'Il est remplacé tous les dix ans par une entreprise', 'Il est protégé par une couche de ciment', 'Il n\'est jamais refait'], 1,
                          'Chaque année, toute la ville participe au crépissage : on remonte sur les murs une couche de banco (terre crue) pour réparer les dégâts des pluies.', 1),
    'djenne_toron': ('ML', 'À quoi servent les pieux de bois (« toron ») qui hérissent les murs de la mosquée de Djenné ?',
                     ['À éloigner les oiseaux', 'D\'échafaudage permanent pour le crépissage', 'À accrocher des drapeaux', 'De simple décoration'], 2,
                     'Les toron, en bois de palmier rônier, restent en place : ils servent d\'échafaudage à ceux qui grimpent refaire l\'enduit lors du crépissage.', 2),
    'tombouctou_mansa': ('ML', 'À quel souverain du Mali attribue-t-on la construction de la mosquée Djingareyber de Tombouctou ?',
                         ['Soundiata Keïta', 'Askia Mohammed', 'Mansa Moussa', 'Sonni Ali Ber'], 3,
                         'Mansa Moussa la fit bâtir vers 1325, au retour de son pèlerinage à La Mecque, par l\'architecte andalou Abu Ishaq es-Sahéli.', 2),
    'tombouctou_manuscrits': ('ML', 'Tombouctou est célèbre dans le monde entier pour ses…',
                              ['Manuscrits anciens', 'Pyramides', 'Mines d\'or', 'Gratte-ciel de terre'], 1,
                              'Des centaines de milliers de manuscrits — sciences, droit, astronomie, poésie — y ont été copiés et conservés, témoins d\'un grand foyer intellectuel.', 1),
    'goree_porte': ('SN', 'Comment appelle-t-on la porte de la Maison des Esclaves de Gorée qui ouvre sur l\'océan ?',
                    ['La porte du soleil', 'La porte du voyage sans retour', 'La porte des lions', 'La porte de la paix'], 2,
                    'La « porte du voyage sans retour » est devenue le symbole de la mémoire de la traite atlantique.', 1),
    'goree_unesco': ('SN', 'En quelle année l\'île de Gorée a-t-elle été inscrite au patrimoine mondial de l\'UNESCO ?',
                     ['1965', '1978', '1994', '2005'], 2,
                     'Gorée fait partie des tout premiers sites inscrits, en 1978, comme lieu de mémoire de la traite atlantique.', 3),
    'cap_nappe': ('ZA', 'Comment les habitants du Cap appellent-ils le nuage qui coiffe souvent la montagne de la Table ?',
                  ['Le chapeau', 'La nappe', 'Le turban', 'Le voile'], 2,
                  'Quand le vent du sud-est souffle, un nuage s\'étale sur le plateau et déborde comme une nappe sur une table.', 1),
    'cap_dias': ('ZA', 'Quel navigateur a été le premier à contourner le cap de Bonne-Espérance, en 1488 ?',
                 ['Vasco de Gama', 'Christophe Colomb', 'Bartolomeu Dias', 'Fernand de Magellan'], 3,
                 'Le Portugais Bartolomeu Dias l\'a doublé en 1488 ; Vasco de Gama a suivi cette route vers l\'Inde dix ans plus tard.', 2),
}

# ─── Visites ─────────────────────────────────────────────────────────────────
# Arrêt : (fichier medias-jeu, nature, titre, narration, texte alternatif,
#          vue_u, vue_v, épreuve | None, [points])
# Point : (libellé, indice, indice renforcé, explication, u, v, tolérance, obligatoire)
VISITES = [
    {
        'slug': 'lalibela-eglises-taillees-dans-le-roc', 'site': 'Églises rupestres de Lalibela', 'iso': 'ET',
        'titre': 'Lalibela, les églises taillées dans le roc', 'difficulte': 2, 'duree': 8,
        'accroche': 'Descendez dans les tranchées d\'une Jérusalem africaine creusée dans la pierre.',
        'introduction': 'Bienvenue à Lalibela, dans les hauts plateaux d\'Éthiopie ! Ici, il y a huit siècles, on n\'a pas construit des églises : on les a creusées dans la roche, de haut en bas. Suis-moi, et garde l\'œil ouvert.',
        'arrets': [
            ('sites/et-lalibela.jpg', 'photo', 'Bete Giyorgis, vue d\'en haut',
             'Voici l\'église Saint-Georges, la plus célèbre. Elle a été dégagée d\'un seul bloc : regarde son toit, puis la tranchée qui l\'entoure.',
             'Une église taillée dans la roche, en forme de croix, vue d\'en haut au fond d\'une profonde tranchée, entourée d\'arbres.',
             None, None, 'lalibela_creusees', [
                 ('La croix du toit', 'Trouvez la croix gravée sur le toit.', 'Elle est au centre de la photo, en relief.', 'Le toit porte trois croix grecques emboîtées : vue du ciel, l\'église entière dessine une croix.', 0.488, 0.549, 6.0, True),
                 ('Une fenêtre sculptée', 'Repérez une petite fenêtre en arc sur la façade.', 'Regardez la façade de face, en bas à droite de l\'église.', 'Les fenêtres, taillées elles aussi dans la masse, laissent entrer la lumière dans la nef.', 0.6375, 0.779, 3.5, True),
                 ('La tranchée', 'Trouvez la profonde tranchée qui isole l\'église.', 'À droite, le long de la paroi rocheuse.', 'Les bâtisseurs ont d\'abord creusé cette tranchée de 12 m de profondeur, puis sculpté l\'église au milieu.', 0.8125, 0.664, 6.0, False),
             ]),
            ('visites/et-lalibela-medhane-alem.jpg', 'photo', 'Bete Medhane Alem, la plus grande',
             'Voici la plus grande église monolithe du monde, entourée de piliers. Le grand toit au-dessus est récent : il la protège de la pluie.',
             'Une grande église rouge taillée dans la roche, entourée de piliers carrés, abritée sous un vaste toit de protection soutenu par des poteaux métalliques.',
             None, None, 'lalibela_roi', [
                 ('Les piliers', 'Trouvez la rangée de piliers carrés.', 'À gauche de l\'église, alignés comme une colonnade.', 'Soixante-douze piliers entourent et soutiennent l\'église, tous taillés dans la même masse de roche.', 0.31, 0.55, 9.0, True),
                 ('Une fenêtre en croix', 'Repérez une fenêtre découpée en forme de croix.', 'Sur la façade, au centre-droit, sous une fenêtre en arc.', 'Les fenêtres en croix ou en arc, typiques de Lalibela, mêlent symboles chrétiens et art aksoumite.', 0.586, 0.63, 4.0, True),
                 ('L\'abri de protection', 'Trouvez le grand toit moderne au-dessus de l\'église.', 'Levez les yeux, tout en haut de la photo.', 'Ces abris, posés dans les années 2000, protègent les églises de l\'érosion en attendant une solution durable.', 0.52, 0.10, 12.0, False),
             ]),
            ('visites/et-lalibela-tranchee-gabriel-rufael.jpg', 'photo', 'Les tranchées de Gabriel-Rufael',
             'Ici, l\'église est séparée du reste du monde par un fossé profond, qu\'on franchit par un petit pont.',
             'Une façade rouge creusée dans la roche avec des arcades, au-dessus d\'une profonde tranchée franchie par un petit pont, entre végétation et arbres.',
             None, None, None, [
                 ('Le petit pont', 'Trouvez le pont qui franchit la tranchée.', 'En bas, au centre-droit.', 'Les tranchées symbolisaient peut-être le Jourdain : on « traverse le fleuve » pour entrer dans l\'église.', 0.657, 0.75, 6.0, True),
                 ('Les arcades', 'Repérez les arcades creusées dans la façade.', 'Au centre, sur la paroi rouge.', 'Bete Gabriel-Rufael a d\'abord pu être une forteresse ou un palais, avant de devenir église.', 0.49, 0.39, 7.0, True),
                 ('Le genévrier', 'Un grand arbre veille sur la tranchée : trouvez-le.', 'À droite de la photo.', 'Le genévrier d\'Afrique pousse sur les hauts plateaux éthiopiens, au-delà de 2 000 m.', 0.807, 0.347, 9.0, False),
             ]),
        ],
    },
    {
        'slug': 'grand-zimbabwe-cite-de-pierre', 'site': 'Grand Zimbabwe', 'iso': 'ZW',
        'titre': 'Grand Zimbabwe, la cité de pierre', 'difficulte': 2, 'duree': 8,
        'accroche': 'La capitale d\'un royaume qui a donné son nom à tout un pays.',
        'introduction': 'Nous voici au Grand Zimbabwe, au sud-est du pays. Il y a six siècles, des milliers de personnes vivaient ici, autour d\'enceintes de pierres posées sans mortier. Regarde bien : tout est encore debout.',
        'arrets': [
            ('sites/zw-grand-zimbabwe.jpg', 'photo', 'Vue d\'ensemble depuis la colline',
             'Depuis la colline, on voit toute la vallée. La grande enceinte ovale domine le reste des ruines.',
             'Vue aérienne de ruines de pierre dans une savane : une grande enceinte ovale à gauche et de nombreux murets.',
             None, None, 'zimbabwe_murs', [
                 ('La Grande Enceinte', 'Trouvez la grande enceinte ovale.', 'Elle est à gauche, avec des arbres à l\'intérieur.', 'La Grande Enceinte, longue de 250 m de pourtour, est la plus grande construction ancienne d\'Afrique subsaharienne.', 0.256, 0.602, 7.0, True),
                 ('Une petite enceinte ronde', 'Repérez une petite enceinte circulaire en contrebas.', 'En bas, au centre-droit de la photo.', 'Les ruines de la vallée regroupaient les habitations de l\'élite, chacune entourée de son mur.', 0.631, 0.828, 5.0, False),
             ]),
            ('visites/zw-grand-zimbabwe-tour-conique.jpg', 'photo', 'Dans la Grande Enceinte',
             'Nous sommes entrés dans l\'enceinte. Au centre se dresse une tour mystérieuse : pleine, sans porte ni escalier.',
             'Une grande tour conique en pierres sèches entre de hauts murs de granite, sous un arbre, au soleil couchant.',
             None, None, 'zimbabwe_oiseau', [
                 ('La tour conique', 'Trouvez la grande tour en forme de cône.', 'Au centre, derrière le mur courbe.', 'Haute de près de 10 m, la tour est pleine : on pense qu\'elle symbolisait un grenier, signe de richesse et de pouvoir.', 0.37, 0.328, 8.0, True),
                 ('Le passage étroit', 'Repérez l\'étroit passage entre deux murs.', 'En bas, au pied de la tour.', 'Ces passages étroits, bordés de murs courbes, guidaient les visiteurs vers le cœur de l\'enceinte.', 0.427, 0.82, 4.0, True),
                 ('L\'arbre', 'Un arbre a poussé au-dessus des murs : trouvez-le.', 'À droite, au-dessus du mur.', 'La végétation a recouvert le site pendant des siècles, ce qui l\'a en partie protégé.', 0.677, 0.234, 9.0, False),
             ]),
            ('visites/zw-grand-zimbabwe-complexe-colline.jpg', 'photo', 'Le complexe de la Colline',
             'Sur la colline, les murs se marient aux énormes rochers de granite : c\'était sans doute la résidence du roi.',
             'Des murs de pierres sèches posés au sommet d\'une falaise de granite, entre de gros rochers arrondis et des arbres.',
             None, None, None, [
                 ('Les murs du sommet', 'Trouvez les murs posés au bord de la falaise.', 'Au centre, en haut de la paroi.', 'Les bâtisseurs ont posé leurs murs directement sur la roche, en suivant les formes des rochers.', 0.458, 0.359, 8.0, True),
                 ('Les monolithes', 'Repérez les fines pierres dressées au sommet du mur.', 'Tout en haut du mur central.', 'Des pierres dressées ornaient les murs ; les oiseaux de stéatite étaient montés sur des colonnes semblables.', 0.43, 0.244, 4.0, True),
                 ('Le grand rocher', 'Trouvez l\'énorme rocher arrondi.', 'En haut à droite.', 'Ces blocs de granite arrondis par l\'érosion, les « kopjes », sont typiques des paysages du Zimbabwe.', 0.828, 0.094, 7.0, False),
             ]),
        ],
    },
    {
        'slug': 'djenne-la-grande-mosquee', 'site': 'Grande mosquée de Djenné', 'iso': 'ML',
        'titre': 'Djenné, la grande mosquée de terre', 'difficulte': 1, 'duree': 7,
        'accroche': 'Le plus grand édifice en terre crue du monde, refait chaque année par toute une ville.',
        'introduction': 'Bienvenue à Djenné, au cœur du delta du Niger ! Cette mosquée est faite de banco, un mélange de terre, de paille et d\'eau. Chaque année, toute la ville la recouvre d\'une nouvelle couche. Approche-toi.',
        'arrets': [
            ('sites/ml-mosquee-djenne.jpg', 'photo', 'La façade et ses tours',
             'Regarde ces tours rondes et ces pieux de bois qui sortent des murs : rien n\'est là par hasard.',
             'Une immense mosquée de terre ocre, avec des tours coniques et des pieux de bois dépassant des murs, sous un ciel clair.',
             None, None, 'djenne_toron', [
                 ('La porte principale', 'Trouvez la porte encadrée de rouge, au pied des tours.', 'Elle est au centre de la façade, en bas.', 'Les portes de bois, souvent cloutées, sont protégées par un encadrement peint.', 0.569, 0.708, 3.5, True),
                 ('Les toron', 'Repérez les pieux de bois qui dépassent d\'une tour.', 'Regardez la plus haute tour, à droite.', 'Les toron restent en place toute l\'année : ce sont les échelons des maçons pendant le crépissage.', 0.7625, 0.337, 6.0, True),
                 ('Un œuf d\'autruche', 'Au sommet d\'une tour, trouvez l\'œuf d\'autruche.', 'Tout en haut de la plus haute tour.', 'Des œufs d\'autruche coiffent les pinacles : symboles de fertilité et de pureté.', 0.7675, 0.03, 3.0, False),
             ]),
            ('visites/ml-djenne-marche-mosquee.jpg', 'photo', 'Le marché du lundi',
             'Chaque lundi, la grande place devant la mosquée se remplit : marchands, sacs de grain, minibus venus de toute la région.',
             'La grande mosquée de terre de Djenné vue de face, avec ses trois tours, devant une place de marché animée, des sacs et deux minibus jaunes.',
             None, None, 'djenne_crepissage', [
                 ('Un minibus jaune', 'Trouvez un minibus jaune garé sur la place.', 'À gauche, devant la mosquée.', 'Les minibus amènent marchands et acheteurs des villages du delta pour le grand marché hebdomadaire.', 0.25, 0.704, 6.0, True),
                 ('La porte rouge', 'Repérez la petite porte rouge dans le mur de la mosquée.', 'Au pied de la tour centrale.', 'Les portes de la mosquée donnent sur une salle de prière soutenue par une forêt de piliers de terre.', 0.458, 0.653, 3.0, True),
                 ('Le haut-parleur', 'Un haut-parleur est accroché à la tour centrale : trouvez-le.', 'En haut de la tour du milieu.', 'L\'appel à la prière est aujourd\'hui diffusé par des haut-parleurs fixés aux minarets.', 0.504, 0.428, 2.5, False),
             ]),
            ('visites/ml-djenne-tour-toron.jpg', 'photo', 'Les tours de près',
             'Approchons des tours. Chaque pieu, chaque trou a une utilité.',
             'Gros plan sur une tour de terre de la mosquée de Djenné, hérissée de pieux de bois, avec un pinacle surmonté d\'un œuf d\'autruche.',
             None, None, None, [
                 ('L\'œuf d\'autruche', 'Trouvez l\'œuf posé au sommet du pinacle.', 'Tout en haut, au centre.', 'L\'œuf d\'autruche au sommet des pinacles est un symbole de fertilité et de pureté.', 0.578, 0.211, 3.5, True),
                 ('Le haut-parleur', 'Repérez le haut-parleur sur la tour.', 'Au milieu de la tour centrale.', 'Le haut-parleur porte l\'appel du muezzin à travers toute la ville.', 0.569, 0.657, 3.5, True),
                 ('Les pinacles', 'Trouvez la rangée de petits pinacles arrondis du mur.', 'En bas à gauche.', 'Ces pinacles rythment le haut des murs et protègent leur sommet de la pluie.', 0.323, 0.765, 6.0, False),
             ]),
        ],
    },
    {
        'slug': 'tombouctou-cite-des-savants', 'site': 'Tombouctou', 'iso': 'ML',
        'titre': 'Tombouctou, la cité des savants', 'difficulte': 2, 'duree': 7,
        'accroche': 'Aux portes du Sahara, la ville des mosquées de terre et des manuscrits.',
        'introduction': 'Nous voici à Tombouctou, là où le fleuve Niger rencontre le désert. Caravanes de sel et d\'or, savants venus de loin, bibliothèques familiales : la ville a été l\'une des capitales du savoir. Ouvre l\'œil.',
        'arrets': [
            ('sites/ml-tombouctou-djingareyber.jpg', 'photo', 'La mosquée Djingareyber',
             'La plus ancienne mosquée de la ville : terre, pierre calcaire et bois, depuis le XIVᵉ siècle.',
             'Les murs de terre d\'une grande mosquée avec un minaret conique et un minaret pyramidal, quelques passants au pied.',
             None, None, 'tombouctou_mansa', [
                 ('Le minaret conique', 'Trouvez le minaret arrondi au-dessus du mur.', 'Au centre de la photo, en haut du mur.', 'Ce minaret, hérissé de pieux de bois, domine la cour intérieure.', 0.59, 0.349, 5.0, True),
                 ('La porte en bois', 'Repérez la grande porte de bois sur la droite.', 'En bas à droite, encadrée par le mur.', 'Les portes de Tombouctou, en bois cloutées de métal, sont un savoir-faire réputé.', 0.753, 0.843, 4.0, True),
                 ('Le minaret pyramidal', 'Trouvez le second minaret, en forme de pyramide.', 'À l\'extrémité gauche de la mosquée.', 'Sa forme pyramidale hérissée de toron est typique de l\'architecture soudano-sahélienne.', 0.225, 0.581, 5.0, False),
             ]),
            ('visites/ml-tombouctou-sankore.jpg', 'photo', 'La mosquée de Sankoré',
             'Voici Sankoré, autour de laquelle enseignaient des savants venus de tout le monde musulman.',
             'Une mosquée de terre au minaret pyramidal hérissé de pieux de bois, derrière une grande place de sable, avec deux arbres et un mur d\'enceinte.',
             None, None, 'tombouctou_manuscrits', [
                 ('Le minaret pyramidal', 'Trouvez le grand minaret en pyramide.', 'À gauche de la photo.', 'Le minaret de Sankoré, en terre crue, garde la forme pyramidale des mosquées anciennes de la ville.', 0.245, 0.484, 7.0, True),
                 ('Le panneau', 'Repérez le panneau qui présente la mosquée.', 'À droite, au pied du mur.', 'Le panneau rappelle que la mosquée est inscrite au patrimoine mondial de l\'UNESCO, avec Djingareyber et Sidi Yahia.', 0.875, 0.676, 3.0, True),
                 ('Le petit minaret', 'Trouvez le petit minaret rond sur le mur d\'enceinte.', 'Au centre-droit, au-dessus du mur.', 'Autour de Sankoré s\'organisait une « université » : des maîtres enseignaient à des milliers d\'élèves.', 0.729, 0.5625, 4.5, False),
             ]),
            ('visites/ml-tombouctou-porte-cloutee.jpg', 'photo', 'Une porte de Tombouctou',
             'Les portes des maisons de Tombouctou sont de véritables œuvres d\'art : observe celle-ci de près.',
             'Une porte de bois ornée de clous ronds et de plaques de métal ciselées, avec un heurtoir, dans un mur de terre.',
             None, None, None, [
                 ('Le heurtoir', 'Trouvez le heurtoir en forme d\'anneau.', 'En haut, au centre de la porte.', 'Le heurtoir servait à frapper ; il est souvent orné, signe du rang de la famille.', 0.505, 0.308, 6.0, True),
                 ('Une plaque ciselée', 'Repérez une plaque de métal ciselée.', 'Au milieu de la porte, à droite.', 'Les plaques de métal découpé, à motifs géométriques, sont le travail des forgerons de la ville.', 0.597, 0.493, 5.0, True),
                 ('Un clou', 'Trouvez l\'un des gros clous ronds.', 'Juste sous la plaque du milieu.', 'Les clous à tête ronde renforcent la porte et la décorent.', 0.542, 0.58, 4.0, False),
             ]),
        ],
    },
    {
        'slug': 'goree-ile-de-la-memoire', 'site': 'Île de Gorée', 'iso': 'SN',
        'titre': 'Gorée, l\'île de la mémoire', 'difficulte': 1, 'duree': 7,
        'accroche': 'Une petite île face à Dakar, lieu de mémoire de la traite atlantique.',
        'introduction': 'Bienvenue à Gorée ! Cette île de 900 mètres de long, au large de Dakar, a vu passer pendant des siècles comptoirs et navires négriers. Aujourd\'hui, c\'est un lieu de mémoire et de recueillement. Approchons.',
        'arrets': [
            ('sites/sn-ile-de-goree.jpg', 'photo', 'L\'île au large',
             'Voici l\'île vue de la mer, à vingt minutes de chaloupe de Dakar. Avant d\'accoster, repère ce qui se dessine sur l\'horizon.',
             'Une petite île vue depuis la mer, ses maisons colorées et un fort sombre à gauche, sous un grand ciel bleu.',
             None, None, 'goree_unesco', [
                 ('Le fort d\'Estrées', 'Trouvez le fort, à la pointe gauche de l\'île.', 'Regardez le bloc sombre et massif, juste au-dessus de l\'eau.', 'Le fort d\'Estrées, bâti au XIXᵉ siècle, abrite aujourd\'hui le musée historique du Sénégal.', 0.375, 0.717, 5.0, True),
                 ('Un cargo au large', 'Un navire attend au loin : trouvez-le.', 'Suivez la ligne d\'horizon, vers la gauche de l\'île.', 'Les cargos mouillent au large du port autonome de Dakar, l\'un des plus actifs d\'Afrique de l\'Ouest.', 0.203, 0.720, 4.0, False),
             ]),
            ('visites/sn-goree-maison-des-esclaves.jpg', 'photo', 'La Maison des Esclaves',
             'Voici la cour de la Maison des Esclaves, construite vers 1776. En haut vivaient les marchands ; en bas, les captifs.',
             'La cour d\'une maison ocre rouge à étage, avec une galerie à piliers et deux escaliers courbes en forme de fer à cheval.',
             None, None, 'goree_porte', [
                 ('Les escaliers en fer à cheval', 'Trouvez les deux escaliers courbes.', 'Au premier plan, ils montent vers la galerie.', 'Ces escaliers mènent à l\'étage des marchands ; sous eux s\'ouvrent les cellules où l\'on enfermait les captifs.', 0.25, 0.61, 9.0, True),
                 ('Une petite ouverture', 'Repérez la minuscule fenêtre dans le mur de l\'escalier.', 'Au centre, sur le mur courbe.', 'Les cellules ne recevaient l\'air et la lumière que par de minuscules ouvertures.', 0.609, 0.67, 3.0, True),
                 ('L\'antenne', 'Trouvez l\'antenne sur le toit voisin.', 'En haut à droite.', 'Gorée est aujourd\'hui une île habitée, sans voitures, d\'environ 1 500 habitants.', 0.931, 0.178, 4.0, False),
             ]),
            ('visites/sn-goree-ruelle.jpg', 'photo', 'Les ruelles de Gorée',
             'Pas de voitures sur l\'île : des ruelles de sable, des maisons colorées et des fleurs partout.',
             'Une ruelle de sable entre des maisons colorées aux volets de bois, avec des lanternes, un balcon vert et des bougainvilliers roses.',
             None, None, None, [
                 ('Les bougainvilliers', 'Trouvez les fleurs roses au fond de la ruelle.', 'Au centre, derrière les passants.', 'Les bougainvilliers, aux couleurs vives, fleurissent toute l\'année sur l\'île.', 0.574, 0.52, 6.0, True),
                 ('Une lanterne', 'Repérez une lanterne accrochée à un mur.', 'En haut à gauche.', 'Les lanternes et les façades coloniales rappellent les siècles où l\'île était un comptoir.', 0.083, 0.255, 6.0, True),
                 ('Le balcon vert', 'Trouvez le balcon en bois peint en vert.', 'À gauche, au-dessus de la ruelle.', 'Les balcons de bois des maisons de signares, les riches commerçantes métisses, sont typiques de Gorée.', 0.30, 0.319, 6.0, False),
             ]),
        ],
    },
    {
        'slug': 'le-cap-montagne-de-la-table', 'site': 'Montagne de la Table', 'iso': 'ZA',
        'titre': 'Le Cap, de la montagne de la Table au bout de l\'Afrique', 'difficulte': 2, 'duree': 9,
        'accroche': 'Trois arrêts en 360° : le sommet plat, les Douze Apôtres, puis Cape Point.',
        'introduction': 'Nous voici tout au sud du continent, au Cap. Je t\'emmène d\'abord au sommet de la montagne de la Table, puis jusqu\'à Cape Point, là où l\'Afrique finit. Fais glisser l\'image pour regarder autour de toi !',
        'arrets': [
            ('panoramas/za-montagne-de-la-table.jpg', 'panorama', 'Au sommet de la Table',
             'Nous sommes sur le plateau, à plus de 1 000 mètres. Tourne-toi vers la mer : la ville est à tes pieds.',
             'Panorama à 360 degrés depuis le sommet rocheux de la montagne de la Table : rochers, buissons, la ville du Cap et la mer au coucher du soleil.',
             0.66, 0.53, 'cap_nappe', [
                 ('Lion\'s Head', 'Trouvez le pic pointu qui se dresse au-dessus de la ville.', 'Tournez-vous vers le soleil couchant, un peu à droite.', 'Lion\'s Head (669 m) doit son nom à sa silhouette de lion couché, vue depuis la ville.', 0.695, 0.555, 7.0, True),
                 ('La station du téléphérique', 'Repérez le bâtiment au bord du plateau.', 'Il est sur l\'horizon, juste à gauche du soleil.', 'Le téléphérique, ouvert en 1929, monte au sommet en cinq minutes dans une cabine qui tourne sur elle-même.', 0.611, 0.505, 5.0, True),
                 ('La baie de la Table', 'Trouvez la grande baie où s\'étend la ville.', 'À droite, derrière Lion\'s Head.', 'La baie de la Table abrite le port du Cap ; Robben Island, où Nelson Mandela fut emprisonné, est au large.', 0.80, 0.53, 9.0, False),
             ]),
            ('sites/za-table-mountain.jpg', 'photo', 'Les Douze Apôtres',
             'Du bord ouest du plateau, une muraille de falaises file vers le sud le long de l\'océan.',
             'Vue depuis le bord de la montagne de la Table : une longue chaîne de falaises grises, l\'océan Atlantique et une ville côtière en contrebas.',
             None, None, None, [
                 ('Les Douze Apôtres', 'Trouvez la longue muraille de falaises.', 'Elle occupe toute la gauche de la photo.', 'Les Douze Apôtres prolongent la montagne de la Table vers le sud ; ils comptent en réalité plus de douze sommets.', 0.313, 0.465, 12.0, True),
                 ('Camps Bay', 'Repérez la ville au bord de la plage.', 'En bas à droite, au bord de l\'eau.', 'Camps Bay, quartier balnéaire du Cap, s\'étend au pied des Douze Apôtres.', 0.875, 0.605, 7.0, True),
                 ('Un petit nuage', 'Un petit nuage s\'accroche à un sommet : trouvez-le.', 'Tout au loin, au-dessus de la crête.', 'Ces nuages accrochés aux sommets annoncent souvent « la nappe » qui recouvre la montagne.', 0.525, 0.284, 4.0, False),
             ]),
            ('panoramas/za-cape-point-phare.jpg', 'panorama', 'Cape Point, le bout de l\'Afrique',
             'Nous voici au vieux phare de Cape Point. Les navigateurs portugais redoutaient ces eaux : tourne-toi vers l\'océan.',
             'Panorama à 360 degrés au pied d\'un phare noir et blanc, sur une pointe rocheuse au-dessus de l\'océan, avec une antenne et une plage en contrebas.',
             0.32, 0.55, 'cap_dias', [
                 ('Le vieux phare', 'Trouvez le phare noir et blanc.', 'Tournez-vous vers la droite.', 'Ce phare de 1860, bâti trop haut, était souvent caché par les nuages : on en construisit un autre plus bas en 1919.', 0.796, 0.233, 9.0, True),
                 ('L\'antenne', 'Repérez la grande antenne métallique.', 'Au centre, sur la colline.', 'Les antennes de Cape Point surveillent le trafic maritime, l\'un des plus denses autour de l\'Afrique.', 0.51, 0.466, 6.0, True),
                 ('La plage de Dias', 'Trouvez la petite plage en contrebas.', 'À gauche, au pied des falaises.', 'La plage porte le nom de Bartolomeu Dias, premier navigateur à doubler le cap en 1488.', 0.322, 0.637, 8.0, False),
             ]),
        ],
    },
]

# ─── Génération ──────────────────────────────────────────────────────────────
copies = []
lignes = ['BEGIN;', '']

lignes.append('-- ── Sites manquants (fiche pays résolue par code ISO2) ──')
for iso, nom, ville, lat, lon, desc in SITES:
    lignes.append(
        f"INSERT INTO country_profile.site_touristique (fiche_pays_id, nom, description, ville, latitude, longitude)\n"
        f"SELECT f.id, {sql(nom)}, {sql(desc)}, {sql(ville)}, {lat}, {lon}\n"
        f"  FROM country_profile.fiche_pays f JOIN shared.pays p ON p.id = f.pays_id\n"
        f" WHERE UPPER(p.code_iso2) = {sql(iso)}\n"
        f"   AND NOT EXISTS (SELECT 1 FROM country_profile.site_touristique s\n"
        f"                    WHERE s.fiche_pays_id = f.id AND s.nom = {sql(nom)} AND s.deleted_at IS NULL)\n"
        f" LIMIT 1;")
lignes.append('')

lignes.append('-- ── Épreuves des visites (saisies, jouables) ──')
for cle, (iso, enonce, props, bonne, expl, diff) in EPREUVES.items():
    tableau = 'ARRAY[' + ', '.join(sql(p) for p in props) + ']::text[]'
    lignes.append(
        f"INSERT INTO jeu.epreuve (module_code, enonce, propositions, bonne_reponse, explication, difficulte, theme, pays_id, origine, etat)\n"
        f"SELECT 'afripulse', {sql(enonce)}, {tableau}, {bonne}, {sql(expl)}, {diff}, 'Visites guidées',\n"
        f"       (SELECT id FROM shared.pays WHERE UPPER(code_iso2) = {sql(iso)} LIMIT 1), 'saisie', 'jouable'\n"
        f" WHERE NOT EXISTS (SELECT 1 FROM jeu.epreuve e WHERE e.enonce = {sql(enonce)});")
lignes.append('')

for v in VISITES:
    premier = v['arrets'][0][0]
    lignes.append(f"-- ── Visite : {v['titre']} ──")
    lignes.append(
        f"INSERT INTO jeu.visite (site_touristique_id, slug, titre, accroche, introduction, duree_minutes, difficulte, vignette_url, etat, publie_at)\n"
        f"SELECT s.id, {sql(v['slug'])}, {sql(v['titre'])}, {sql(v['accroche'])}, {sql(v['introduction'])}, {v['duree']}, {v['difficulte']},\n"
        f"       {sql(DOSSIER_SERVI + '/' + opaque(premier))}, 'publiee', NOW()\n"
        f"  FROM country_profile.site_touristique s\n"
        f"  JOIN country_profile.fiche_pays f ON f.id = s.fiche_pays_id JOIN shared.pays p ON p.id = f.pays_id\n"
        f" WHERE s.nom = {sql(v['site'])} AND UPPER(p.code_iso2) = {sql(v['iso'])} AND s.deleted_at IS NULL\n"
        f"   AND NOT EXISTS (SELECT 1 FROM jeu.visite x WHERE x.slug = {sql(v['slug'])} AND x.deleted_at IS NULL)\n"
        f" LIMIT 1;")
    for ordre, (fichier, nature, titre, narration, alt, vue_u, vue_v, ep, points) in enumerate(v['arrets'], start=1):
        m = CAT[fichier]
        larg, haut = m['largeur'], m['hauteur']
        copies.append(fichier)
        enonce = EPREUVES[ep][1] if ep else None
        lignes.append(
            f"INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur, texte_alternatif,\n"
            f"                              vue_u, vue_v, credit_auteur, licence, licence_libelle, credit_source_url, epreuve_id)\n"
            f"SELECT v.id, {ordre}, {sql(titre)}, {sql(narration)}, {sql(nature)}, {sql(DOSSIER_SERVI + '/' + opaque(fichier))}, {larg}, {haut}, {sql(alt)},\n"
            f"       {vue_u if vue_u is not None else 'NULL'}, {vue_v if vue_v is not None else 'NULL'}, {sql(m['auteur'][:250])}, {sql(licence_code(m['licence']))}, {sql(m['licence'][:40])}, {sql(m['url_source'])},\n"
            f"       {('(SELECT e.id FROM jeu.epreuve e WHERE e.enonce = ' + sql(enonce) + ' LIMIT 1)') if enonce else 'NULL'}\n"
            f"  FROM jeu.visite v WHERE v.slug = {sql(v['slug'])} AND v.deleted_at IS NULL\n"
            f"   AND NOT EXISTS (SELECT 1 FROM jeu.arret_visite a WHERE a.visite_id = v.id AND a.ordre = {ordre} AND a.deleted_at IS NULL);")
        for i, (lib, ind, renf, expl, u, vv, tol, obl) in enumerate(points, start=1):
            lignes.append(
                f"INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)\n"
                f"SELECT a.id, {i}, {sql(lib)}, {sql(ind)}, {sql(renf)}, {sql(expl)}, {u}, {vv}, {tol}, {'TRUE' if obl else 'FALSE'}\n"
                f"  FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id\n"
                f" WHERE v.slug = {sql(v['slug'])} AND a.ordre = {ordre} AND a.deleted_at IS NULL\n"
                f"   AND NOT EXISTS (SELECT 1 FROM jeu.point_interet p WHERE p.arret_id = a.id AND p.ordre = {i} AND p.deleted_at IS NULL);")
    lignes.append('')

lignes.append("""-- ── Gardes : une visite publiée sans crédit complet, ou absente, fait échouer le seed ──
DO $$
DECLARE manquantes int; sans_credit int;
BEGIN
  SELECT count(*) INTO sans_credit FROM jeu.arret_visite a JOIN jeu.visite v ON v.id = a.visite_id
   WHERE v.etat = 'publiee' AND v.deleted_at IS NULL AND a.deleted_at IS NULL
     AND (a.credit_auteur IS NULL OR a.licence IS NULL
          OR (a.licence <> 'cession' AND a.credit_source_url IS NULL));
  IF sans_credit > 0 THEN
    RAISE EXCEPTION '% arrêt(s) publié(s) sans crédit complet', sans_credit;
  END IF;
  SELECT __NB__ - count(*) INTO manquantes FROM jeu.visite WHERE slug = ANY(ARRAY[__SLUGS__]) AND deleted_at IS NULL;
  IF manquantes > 0 THEN
    RAISE EXCEPTION '% visite(s) non créée(s) : site ou fiche pays introuvable', manquantes;
  END IF;
END $$;

COMMIT;""".replace('__NB__', str(len(VISITES))).replace('__SLUGS__', ', '.join(sql(v['slug']) for v in VISITES)))

entete = f"""-- ============================================================================
--  CONTENU — 6 VISITES GUIDÉES DE DÉPART (feature 023, T030)
-- ============================================================================
--
--  GÉNÉRÉ par seeds/outils/generer_015_visites_depart.py : ne pas éditer à la
--  main, corriger le générateur puis relancer.
--
--  Médias libres (Wikimedia Commons : domaine public, CC0, CC BY, CC BY-SA),
--  licence vérifiée fichier par fichier (medias-jeu/LICENCES.md) ; chaque
--  arrêt porte son crédit. Points d'intérêt placés en regardant les images.
--
--  Ordre d'application (production comme local), après la migration 47 :
--    1. uafricas_backend/doc/bd/seeds/015_jeu_visites_depart.sh <conteneur du backend>
--    2. ./deploy.sh migrate uafricas_backend/doc/bd/seeds/015_jeu_visites_depart.sql
--       (local : docker exec -i uafricas_postgres psql -U uafricas -d africans_db \\
--                  -v ON_ERROR_STOP=1 < …/015_jeu_visites_depart.sql)
--
--  Idempotent, aucun UUID en dur : sites, épreuves, visites, arrêts et points
--  sont retrouvés par leur clé naturelle. Crée les sites manquants dans les
--  fiches pays (Éthiopie, Zimbabwe, Mali, Afrique du Sud).
-- ============================================================================

"""
SORTIE_SQL.write_text(entete + '\n'.join(lignes) + '\n', encoding='utf-8')
SORTIE_TSV.write_text(''.join(f'{f}\t{opaque(f)}\n' for f in sorted(set(copies))), encoding='utf-8')
n_arrets = sum(len(v['arrets']) for v in VISITES)
n_points = sum(len(a[8]) for v in VISITES for a in v['arrets'])
print(f'{len(VISITES)} visites, {n_arrets} arrêts, {n_points} points, {len(EPREUVES)} épreuves, {len(set(copies))} fichiers')
