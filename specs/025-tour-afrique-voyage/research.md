# Research: Le Tour d'Afrique en voyage

Décisions de la phase 0. Chaque entrée : décision, raison, alternatives écartées.

## R1. Anti-fuite : ce que le décor peut montrer, et quand

**Décision**

1. L'**arrivée** sert la photo, son crédit, le salut et sa traduction, les habitants. Elle ne sert **ni les souvenirs ni le nom de la langue du salut**.
2. Pendant une **rencontre**, la photo est floutée et assombrie, l'ambiance s'arrête, le salut n'est pas affiché. Une épreuve qui porte son propre média le montre comme aujourd'hui.
3. Une bonne réponse montre un souvenir **emballé** (animation de paquet, sans contenu). Les souvenirs gagnés et la langue du salut partent dans le **bilan d'étape**, renvoyé par le serveur une fois la partie terminée.
4. La photo du décor peut être **rattachée à un site touristique** du pays (`site_touristique_id`). `composer_etape` écarte alors les épreuves dont `type_source = 'site_touristique'` et `source_id` est ce site.

**Raison** : la règle du jeu est que la bonne réponse ne part jamais avant la réponse. Une étape tire 5 épreuves du même pays : un souvenir « thiéboudienne » montré après la 1ʳᵉ réponse soufflerait une 3ᵉ épreuve « Quel est le plat national du Sénégal ? » ; « Bonjour, en bambara » soufflerait « Quelle langue parle-t-on surtout au Mali ? ». Retarder au bilan règle les deux sans filtrage sémantique fragile. Pour la photo, l'exclusion par site est exacte et bon marché (une condition de plus dans le tirage existant).

5. Toute épreuve dont la bonne réponse est **le pays de l'étape lui-même** est écartée (« De quel pays vient ce plat ? », « Désignez sur la carte le pays dont la capitale est Bamako », « Lequel est le plus peuplé ? » quand le pays est parmi les choix). Mesuré sur le Mali : environ deux tiers des épreuves jouables étaient dans ce cas ; aucun des 55 pays ne passe sous le seuil de 5 épreuves. La même règle vaut pour la Journée d'un pays.

**Alternatives écartées** : filtrer les épreuves dont la réponse ressemble au nom d'un souvenir (fragile, faux positifs) ; ne jamais montrer de photo de site (perd l'essentiel de l'immersion) ; montrer le souvenir déballé après chaque bonne réponse (fuite démontrée ci-dessus).

## R2. Passeport et sac : calculés, pas stockés

**Décision** : le passeport = les lignes de `jeu.etape_tour` du joueur avec `etoiles ≥ 1` (`premiere_reussite_at` = date du tampon, `etoiles` = meilleure note). Le sac = pour chaque pays du passeport, les souvenirs **publiés** de son décor de rang ≤ `etoiles`.

**Raison** : la spec interdit un nouvel état de score (FR-003) ; les deux colonnes existent déjà (migration 44, `ck_etape_reussite` garantit la date dès la 1ʳᵉ étoile). Une amélioration de note ajoute donc des souvenirs sans écriture supplémentaire, et un décor modifié se reflète partout.

**Alternatives écartées** : table `souvenir_obtenu` (état dupliqué, à réconcilier quand le décor change) ; un souvenir par bonne réponse (5 par étape, ne survit pas au rejeu sans état).

## R3. Position du pion

**Décision** : le pion est sur le pays réussi dont l'étape a été mise à jour le plus récemment (`etape_tour.updated_at`, `etoiles ≥ 1`), sinon sur le pays de départ. Au retour d'une étape, la page reçoit `?arrivee=<iso>` et pose le pion sur ce pays même s'il n'a pas été réussi (on revient de là où l'on était).

**Raison** : « dernier pays atteint » sans nouvelle colonne ; `updated_at` existe déjà. Le paramètre d'URL couvre le cas d'une étape ratée.

**Alternatives écartées** : stocker une position (nouvel état, à synchroniser) ; `premiere_reussite_at` (ignore un pays rejoué récemment).

## R4. Le trajet animé

**Décision** : côté client uniquement. Les centres des pays sont pris sur la carte SVG existante (`CommonCarteAfriqueValeurs`, `getBBox()` de chaque tracé). Le trajet est une courbe quadratique en pointillés entre les deux centres ; le pion suit la courbe (`getPointAtLength`) sur 2 s par `requestAnimationFrame`. Avec `prefers-reduced-motion: reduce`, le pion change de pays sans trajet. Le bruit de route (`trajet.mp3`) suit le réglage de son du jeu (`useSonsJeu`).

**Raison** : aucune donnée nouvelle, aucune dépendance ; la carte et ses tracés existent.

**Alternatives écartées** : coordonnées de capitales en base (`shared.pays.latitude/longitude` existent mais la carte est une projection SVG : il faudrait une transformation) ; bibliothèque d'animation (dépendance inutile).

## R5. Les habitants

**Décision** : 8 illustrations SVG dessinées dans le style du griot (`public/images/jeu/habitants/`), plus un habitant **générique**, déclarées dans `jeu.habitant` avec nom d'affichage, alternative texte et crédit « Équipe UAfricas ». Le back-office peut ajouter un habitant **en image matricielle** (PNG/JPEG/WebP réencodés par `image_validation`), jamais en SVG téléversé.

**Raison** : la spec veut des illustrations remplaçables sous licence libre, pas des photos de personnes réelles. Un SVG téléversé peut porter du script (XSS) : seules les illustrations du dépôt, relues, sont en SVG.

**Alternatives écartées** : photos de personnes (droit à l'image) ; avatars générés (licence et style incertains).

## R6. Photos de décor

**Décision** : photos libres déjà présentes (`public/medias-jeu/sites`, `visites`, `panoramas`) référencées par leur chemin public, avec le crédit repris de `catalogue.json`. Couverture actuelle des 19 pays visés : 14 ont une photo (BF, BJ, CI, CV, GH, ML, MR, NE, NG, SN, TG, ET, ZW, ZA). **5 photos à trouver** sur Wikimedia Commons (GM, GN, GW, LR, SL), réduites à 1600 px, métadonnées retirées, ajoutées au catalogue avec leur crédit. Photos téléversées au back-office : `uploads/jeu/decors/<uuid>.jpg`, ≤ 1600 px, réencodées sans EXIF.

**Raison** : réutilise une chaîne de crédits éprouvée (seeds 014/015) ; aucune image externe servie.

## R7. Sons

**Décision** : ambiance facultative, prise parmi les sons libres existants **hors enregistrements de langue** (`ambiance-marche-diafarabe` pour le Mali, `ambiance-savane`, `djembe-boucle`, `kora-metro`, `balafon-senoufo`, `mbira`, `talking-drum`, `pluie-tropicale`). `trajet.mp3` est synthétisé avec ffmpeg comme les sons de `public/sons/jeu` (propriété de la plateforme). Tous les sons se chargent après le premier geste (`useSonsJeu`).

**Raison** : un son `langue-*` sert déjà de média d'épreuve (« Quelle langue entendez-vous ? ») : le jouer à l'arrivée donnerait la réponse.

## R8. Saluts de départ (à faire valider)

Saisis dans `tour_decors.json`, chacun avec sa langue et sa source, **à faire confirmer par un locuteur** avant publication en production. Choisis pour ne pas reprendre un énoncé d'épreuve existant (« E kaaro » est déjà une épreuve Afrolang : le Nigeria prend « Ẹ káàbọ̀ »).

| Pays | Salut | Traduction | Langue |
|---|---|---|---|
| Bénin | A fɔ̀n ganji à ? | Bien réveillé ? (bonjour) | fon |
| Burkina Faso | Ne y windiga | Bonjour | mooré |
| Cap-Vert | Bon dia ! | Bonjour ! | créole cap-verdien |
| Côte d'Ivoire | I ni sɔgɔma | Bonjour (le matin) | dioula |
| Gambie | Kaira be ? | La paix est-elle là ? | mandinka |
| Ghana | Akwaaba | Bienvenue | twi |
| Guinée | Jam waali ? | As-tu passé la nuit en paix ? | pular |
| Guinée-Bissau | Bon dia ! | Bonjour ! | kriol |
| Liberia | How da body? | Comment ça va ? | anglais libérien |
| Mali | I ni ce ! | Bonjour ! | bambara |
| Mauritanie | Salam alaykoum | La paix soit sur vous | hassaniya |
| Niger | Sannu ! | Bonjour ! | haoussa |
| Nigeria | Ẹ káàbọ̀ ! | Bienvenue ! | yoruba |
| Sénégal | Nanga def ? | Comment vas-tu ? | wolof |
| Sierra Leone | Kushɛ ! | Bonjour ! | krio |
| Togo | Woezɔ ! | Bienvenue ! | éwé |
| Éthiopie | Selam ! | Bonjour (paix) ! | amharique |
| Zimbabwe | Mhoro ! | Bonjour ! | shona |
| Afrique du Sud | Sawubona ! | Bonjour (je te vois) ! | zoulou |

Repli sans salut : « Bienvenue ! » sans langue.

## R9. Souvenirs de départ

**Décision** : 1 à 3 souvenirs par pays, choisis parmi les médias libres du jeu (`public/medias-jeu/culture`, `sites`) et complétés au besoin sur Wikimedia Commons. Les 13 images culturelles existantes couvrent déjà une partie des pays (thiéboudienne et kora pour le Sénégal, kente pour le Ghana, injera pour l'Éthiopie, mbira pour le Zimbabwe, attiéké et masque sénoufo pour la Côte d'Ivoire, bogolan et balafon pour le Mali…). Un décor est **complet** avec au moins 1 souvenir ; 3 est la cible.

## R10. Habillage de la partie

**Décision** : `pages/activites/partie/[id].vue` détecte `cadre === 'etape'` (la partie porte déjà `pays_etape`) et charge le décor du pays. `RencontreHabillage` entoure la `CarteEpreuve` immersive : fond flouté, habitant du rang (1→h1, 2→h2, 3→h3, 4→h1, 5→h2), énoncé dans sa bulle. L'écran de fin d'étape gagne le tampon, les souvenirs déballés, la langue du salut et « Retour à la carte » (`/activites/tour-afrique?arrivee=<iso>`).

**Raison** : le moteur de partie (horloge, correction, score, reprise) reste unique — aucun second écran de jeu à maintenir.

## R11. Page du Tour

**Décision** : `tour-afrique/index.vue` passe sur `africans-jeu` et devient la carte du voyage ; l'arrivée est un état de la même page (pas de nouvelle route). La fiche de pays et la liste existantes deviennent la **liste alternative** (FR-009), ouverte par un bouton.
