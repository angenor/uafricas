# Research — 028 Les Découvertes

## R1 — Pas de réemploi des visites guidées
- **Decision** : tables propres `jeu.decouverte` + `jeu.etape_decouverte`.
- **Rationale** : `jeu.visite` exige un `site_touristique` (NOT NULL) et ses arrêts sont des photos/panoramas à points d'intérêt ; une découverte est un objet expliqué par un schéma à états.
- **Alternatives** : détourner les visites (site fictif) — fausse la donnée ; `jsonb` des étapes dans la découverte — illisible au back-office et sans contrainte d'ordre.

## R2 — L'épreuve est une partie du moteur
- **Decision** : nouveau cadre de partie `decouverte` (série = épreuves jouables de la découverte, ordre aléatoire), servi par l'écran de partie existant ; score « à la découverte seulement », comme `etape`, `pose`, `visite`.
- **Rationale** : horloge, anti-fuite, correction, griot et crédit déjà faits et testés ; la découverte se rejoue sans gonfler le Championship.
- **Rattachement** : colonne `jeu.epreuve.decouverte_id` (FK, `ON DELETE SET NULL`). Les épreuves appartiennent au module `decouvertes` : une partie « Découvertes » mélangée passe par `POST /api/jeu/parties { module: 'decouvertes' }` sans route neuve.
- **Cadre** : la 027 (Contes du terroir) redéfinit aussi `ck_partie_cadre` dans sa migration 52. La migration 53 n'écrase pas la liste : un bloc `DO` lit la contrainte en place et y ajoute `decouverte`, quel que soit l'ordre d'application.

## R3 — Schéma SVG à états, dessiné pour la plateforme
- **Decision** : un SVG par découverte sous `public/images/jeu/decouvertes/<slug>.svg`, au trait, groupes `<g data-n="k">` (k = rang d'étape). La page charge le fichier, l'insère et marque `vu` (k < courante) et `courant` (k = courante) ; le CSS du composant éteint ce qui n'est pas encore vu. Couleurs par `var(--color-af-*)`.
- **Rationale** : aucune image tierce (pas de droits ni de téléchargement), recolorable par les jetons, animable, léger (< 10 Ko).
- **Sécurité** : fichiers statiques du dépôt, jamais saisis par un membre ; insérés seulement depuis `/images/jeu/decouvertes/`.

## R4 — « Comprise » calculée, « Parcourue » locale
- **Decision** : comprise = pour chaque découverte, toutes ses épreuves jouables ont au moins une réponse `bonne` du membre (agrégat SQL à la lecture). Parcourue = ensemble de slugs en `localStorage` (try/catch).
- **Rationale** : aucune table de progression ; FR-013/FR-014.

## R5 — Contenu vérifié
Faits vérifiés (Wikipédia FR/EN, presse, Science 1978) avant rédaction. Corrections retenues :
- **Ishango** : ~20 000 ans, datation discutée ; lieu de conservation incertain entre Bruxelles (IRSNB) et Tervuren → ne pas le nommer. Calendrier lunaire et nombres premiers : hypothèses discutées, « probablement un outil de comptage ».
- **Haya** : acier carboné il y a 1 500 à 2 000 ans selon Schmidt & Avery (1978) ; préchauffage et températures contestés (Rehder, même numéro de *Science*) → pas de chiffre de température, pas de « supérieur à l'Europe ».
- **Djéser** : ~2670–2650 av. J.-C., 6 degrés (4 dans un premier état), Imhotep par tradition ; « plus ancien édifice colossal en pierre taillée d'Égypte ».
- **Al-Qarawiyyin** : 859 par tradition (Ibn Abi Zar, XIVᵉ s.) ; UNESCO et Guinness : plus ancien établissement d'enseignement en activité ; enseignement attesté au XIIᵉ s., université d'État en 1963.
- **Tombouctou** : manuscrits surtout des XVIIᵉ–XIXᵉ s., les plus anciens du XIIIᵉ ; ~350 000 évacués vers Bamako en 2012–2013 sous la conduite d'Abdel Kader Haidara.
- **Cormack** : né en 1924 à Johannesburg, Nobel de médecine 1979 avec Hounsfield, base mathématique (1963–64).
- **Zewail** : né en 1946 à Damanhour, Nobel de chimie 1999, spectroscopie femtoseconde pompe-sonde, mort en 2016.
- **Zang** : Cardiopad, Rolex Award (jeune lauréat) 2014, Africa Prize 2016 ; pas de « première tablette médicale africaine ».
- **Kamkwamba** : vers 2002, à 14 ans ; bois de gommier bleu, pièces de vélo, dynamo ; le livre *Using Energy* ; lumière et radio ; la pompe du village est solaire, à ne pas confondre.
- **Diop** : laboratoire de radiocarbone de l'IFAN, créé en 1963, opérationnel en 1966 ; « l'un des premiers d'Afrique ».

## R6 — Inventeurs afro-descendants et inventions récentes (demande d'Issa du 2026-12-03)
Migration 58 : une découverte porte SOIT un pays d'Afrique, SOIT le pays de naissance d'un inventeur afro-descendant ; la révélation l'affiche sans drapeau africain, et sa troisième épreuve est un second choix au lieu de la carte. Faits retenus (Wikipédia FR/EN, National Inventors Hall of Fame), à faire relire avant la production :
- **Lewis Howard Latimer** : né en 1848 à Chelsea (Massachusetts), parents ayant fui l'esclavage en Virginie ; dessins de la demande de brevet du téléphone de Bell (1876) ; brevet d'une lampe avec Joseph Nichols (1881) puis d'un procédé de fabrication des filaments de carbone (1882), fibres cuites dans une enveloppe de carton ; chez Edison à partir de 1884 ; mort en 1928. Pas de « inventeur de l'ampoule ».
- **Gladys West** : née en 1930 en Virginie ; à Dahlgren dès 1956 ; traitement des données de Seasat puis Geosat, rapport de 1986 ; modèles du géoïde à la base du calcul des positions GPS ; temple de la renommée des pionniers de l'espace de l'US Air Force en 2018. Pas de « inventrice du GPS ».
- **Marian Croak** : née en 1955 à New York ; Bell Labs / AT&T dès 1982 ; plus de 200 brevets, une grande partie sur la VoIP ; don par SMS après Katrina (2005) ; National Inventors Hall of Fame 2022. Pas de « inventrice d'internet ».

Personnalités ajoutées aux fiches pays par le seed 019 (créées si absentes, puis rattachées) : Imhotep, Fatima al-Fihri, Allan MacLeod Cormack, Ahmed Zewail, Arthur Zang, William Kamkwamba. Les attributions « selon la tradition » restent formulées ainsi dans leur biographie.
