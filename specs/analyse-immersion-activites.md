# Analyse — un continent où l'on entre, pas une liste de jeux

Date : 2026-12-03. Statut : proposition à arbitrer, rien n'est codé.

Demande : ajouter « 4 images, un mot », un parcours des **découvertes** (inventeurs africains et leurs inventions expliquées), une **gastronomie** où l'on cuisine pour comprendre un plat, des **routes** à parcourir comme le Tour ; relier toutes les activités par une même immersion qui porte la vision de la plateforme ; retirer l'aspect « fait par une IA ».

---

## 1. Ce qui existe déjà et qu'on réutilise

| Brique | Où | Ce qu'elle apporte aux nouveaux jeux |
|---|---|---|
| Épreuve, partie, horloge serveur, `evaluer`, `crediter` | `services/jeu.rs`, schéma `jeu` | Tout nouveau jeu est une **forme d'épreuve** ou un **cadre de partie** : anti-fuite, score, idempotence déjà réglés |
| Réponses carte, ordre, paires | `jeu/Reponse{Carte,Ordre,Paires}.vue` | « Remettre les étapes d'une recette / d'une invention dans l'ordre », « associer inventeur ↔ invention » existent déjà |
| Écran plein écran, HUD, barre d'action, griot, sons | `layouts/africans-jeu.vue`, `HudPartie`, `BarreAction`, `ludique/Griot`, `useSonsJeu` | La coquille immersive commune |
| Voyage du Tour (025) | `jeu/voyage/{CarteVoyage,ArriveeVoyage,RencontreHabillage,TamponPays}` | Pion, trajet animé, arrivée en grand, habitants qui posent les questions, passeport, sac de souvenirs |
| Visites guidées (023) | `jeu/visite/{VisionneusePanorama,PhotoExplorable,MissionsArret}` | Photo Sphere Viewer (panoramas 360°), photo explorable avec points d'intérêt |
| Fiches pays réelles (016) | `country_profile.{site_touristique,recette_culinaire,personnalite_connue}` | 110 sites, 54 recettes avec `ingredients TEXT[]`, 108 personnalités dont le domaine `scientifique`, photos libres créditées |
| Médiathèque libre | `public/medias-jeu/catalogue.json` (≈ 2 500 lignes), noms opaques, EXIF retirées | Matière première de « 4 images, un mot » |
| Crédit des médias servi à la correction | migration 46 | Règle à garder : un nom d'auteur ou de fichier trahit la réponse |

Conclusion : **aucun des quatre jeux demandés n'exige un nouveau moteur.** Il faut des formes d'épreuve, du contenu structuré et une mise en scène. Le vrai chantier est le **lien entre les activités** (section 3) et la **direction artistique** (section 5).

---

## 2. Les quatre jeux

### 2.1 « Quatre regards, un mot » (le principe de 4 images, un mot)

Le nom « 4 Images 1 Mot » appartient à un jeu existant : on reprend la mécanique, pas le nom ni l'habillage.

**Partie** : 4 photos montrent un même mot (« baobab », « indigo », « fonio », « kora », « zéro », « fer »). Le joueur compose le mot à partir d'une réserve de lettres. Thèmes : culture, sciences, langues (le mot en wolof, swahili, bambara… avec la traduction à la correction, passerelle vers Afrolang).

**Technique**
- Nouvelle forme `quatre_images` dans `jeu.epreuve` : 4 médias (copiés sous `uploads/jeu/`, noms opaques, comme la 014), `reponse` = le mot, `valeurs.reserve` = lettres du mot + intrus, **mélangées au stockage** (même règle que l'ordre et les paires).
- La réserve révèle forcément les lettres : c'est le principe du jeu, accepté. Le mot lui-même ne part jamais avant la réponse.
- Comparaison normalisée côté serveur (accents, casse, tirets) dans `evaluer`.
- Indice payant : révéler une lettre ou retirer les intrus, coût pris sur le score de l'épreuve (pas sur l'engagement).
- Le crédit des 4 photos et l'explication (« pourquoi ces 4 images ») s'affichent à la correction, avec un lien vers la fiche pays ou la ressource d'origine.
- Saisie admin : formulaire à 4 emplacements dans `/admin/activites/epreuves`, avec un aperçu « ce que voit le joueur ».

**Point de vigilance** : les 4 images doivent mener au mot **sans le montrer écrit** (pas de panneau, pas de légende incrustée). C'est une case à cocher à la revue.

### 2.2 « Les Découvertes » — l'atelier des inventeurs

**Idée** : un lieu, pas une liste. Le joueur entre dans un **atelier** (ou un cabinet de curiosités) : des objets posés sur des établis. Il en prend un, l'inventeur le lui raconte, il le fait fonctionner, puis il est interrogé.

**Déroulé d'une découverte**
1. **L'objet** en grand (photo réelle ou schéma), sans le nom de l'inventeur.
2. **Comment ça marche** : schéma SVG animé pas à pas que le joueur manipule (un curseur qui fait circuler la lumière dans une fibre, l'air dans un four haya, le courant dans l'éolienne de Kamkwamba). Une étape = une phrase + un état du schéma.
3. **Qui, où, quand** : l'inventeur, son pays sur la carte, son époque sur une frise.
4. **Épreuves** : ordre (étapes du fonctionnement), paires (inventeur ↔ invention), carte (où est-ce né ?), choix.
5. **Le carnet** : la découverte rejoint le carnet du joueur (voir 3.2).

**Premier contenu possible** (chaque fiche à sourcer : Wikidata + une référence, comme le seed 016) :
- Os d'Ishango (RDC, ~20 000 ans) et os de Lebombo — comptage et calendrier.
- Acier haya au four préchauffé (Tanzanie, il y a ~2 000 ans).
- Imhotep et la pyramide à degrés de Djéser (Égypte).
- Fatima al-Fihri et l'université al-Qarawiyyin (Maroc, 859).
- Manuscrits de Tombouctou : astronomie, médecine, mathématiques (Mali).
- Allan Cormack, la tomodensitométrie (Afrique du Sud, Nobel 1979).
- Ahmed Zewail, la femtochimie (Égypte, Nobel 1999).
- Cheikh Anta Diop et le laboratoire de datation au carbone 14 de l'IFAN (Sénégal).
- Arthur Zang, le Cardiopad (Cameroun).
- William Kamkwamba, l'éolienne de récupération (Malawi).

Les affirmations souvent gonflées sur internet (« inventeur de la fibre optique », « père d'Internet ») sont écartées : on ne publie que ce qu'une source sérieuse soutient. C'est la crédibilité de la plateforme.

**Technique**
- Table `jeu.decouverte` (objet, inventeur facultatif lié à `country_profile.personnalite_connue`, pays, période, sources, média, crédit) + `jeu.decouverte_etape` (ordre, texte, état du schéma).
- Le schéma : un fichier SVG par découverte, ses états pilotés par des classes CSS (`data-etape="3"`). Pas de bibliothèque d'animation indispensable ; GSAP (gratuit, y compris ses extensions, depuis 2025) seulement si une animation de tracé l'exige.
- Les épreuves sont **dérivées** de la fiche (comme les 22 formes actuelles), puis revues dans `/admin/activites/revue`.
- L'atelier : une illustration en couches (fond, établis, objets cliquables) ou, plus simple au départ, la `PhotoExplorable` existante avec points d'intérêt.

### 2.3 « En cuisine » — comprendre un plat en le préparant

**Déroulé d'une recette** (thiéboudienne, injera, ndolé, attiéké poisson, couscous, bobotie…)
1. **Au marché** : un étal en photo, une liste à la main ; le joueur met dans son panier les bons ingrédients parmi des intrus. Chaque ingrédient retourné montre son **origine** : le mil, le fonio, l'igname, le niébé, le gombo, le café, le riz africain (*Oryza glaberrima*) sont africains ; le manioc, le maïs, l'arachide, le piment, la tomate sont arrivés des Amériques. Cette carte des échanges est le vrai savoir du jeu.
2. **Le geste** : 3 ou 4 gestes courts en glisser-déposer ou en appui long — piler, tamiser, faire revenir, laisser mijoter (une jauge à arrêter dans la bonne zone). Sons de cuisine réels.
3. **L'ordre** : remettre les étapes dans l'ordre (`ReponseOrdre`).
4. **L'histoire du plat** : d'où il vient, qui le cuisine, à quelle occasion ; la photo réelle du plat et son crédit.
5. **Prolongement** : le concours photo existant « Mon plat » (014), les recettes des membres dans Afripulse.

**Technique**
- La recette 016 n'a que `ingredients TEXT[]`. Il faut : un référentiel `country_profile.ingredient` (nom, nom local, origine géographique, photo libre) + `recette_ingredient` + `recette_etape` (ordre, texte, geste facultatif). Migration additive.
- La cuisine : une scène 2D en couches (plan de travail, ustensiles, ingrédients) en SVG et images détourées. Glisser-déposer par Pointer Events natifs (souris, doigt, clavier en repli), pas de moteur de jeu.
- Le score passe par `crediter` comme partout ; un geste raté coûte des points, ne bloque pas la recette.
- Moteur 2D (PixiJS) seulement si on veut un jour des particules (vapeur, flammes) en nombre : non nécessaire au départ.

### 2.4 « Les routes » — parcourir une route historique

Le Tour d'Afrique (020/025) traverse les **pays**. Les routes traversent l'**histoire** : chaque route est un récit linéaire de 5 à 8 villes-étapes.

**Routes candidates**
- La route de l'or et du sel : Taghaza → Tombouctou → Djenné → Gao.
- La côte swahilie et la mousson : Kilwa → Zanzibar → Mombasa → Lamu (les boutres).
- Le Nil : d'Assouan au delta.
- La route de la kola, du Sahel à la forêt.
- La mémoire de la traite (Gorée, Ouidah, Cape Coast) : traitée en **visite de mémoire**, sans score ni chronomètre, ton grave. Ne pas en faire un jeu.

**Technique**
- Réutilise `CarteVoyage` (pion, trajet en pointillés), `ArriveeVoyage` et `RencontreHabillage` du 025. Le trajet suit une **polyligne de la route** (points lat/lon) et non le graphe des pays voisins.
- Tables `jeu.route` + `jeu.route_etape` (ordre, ville, lat/lon, récit, décor, épreuves rattachées). Progression calculée à la lecture depuis les étapes réussies, comme le plateau du Tour.
- Une ville-étape peut ouvrir une **visite guidée** existante (Tombouctou, Djenné, Gorée en ont déjà une : 015).
- Ce qu'on transporte compte : la caravane charge du sel, revient avec de l'or — le sac de souvenirs change de sens.

---

## 3. Le lien d'immersion entre les activités

C'est la demande principale : passer d'une activité à l'autre sans « sortir » du monde, et que ce monde porte la vision de la plateforme.

### 3.1 Un seul monde : le continent comme menu

Aujourd'hui `/activites` est une page de tuiles : chaque jeu est une île. Proposition : **la carte du continent devient l'entrée**, et les activités deviennent des **lieux**.
- Le Tour et les routes se jouent **sur** la carte.
- L'atelier des Découvertes, la cuisine, le marché sont des lieux **posés dans un pays** (l'atelier change de pays selon la découverte, la cuisine selon la recette).
- Les défis du jour, la journée d'un pays, le Grand Quiz apparaissent sur la carte là où ils se passent.
- La page à tuiles reste pour qui veut aller vite (accessibilité, connexion lente) : une bascule « Carte / Liste », mémorisée.

### 3.2 Un fil commun : le carnet de route

Le passeport et le sac du 025 deviennent **communs à toutes les activités** :
- **Passeport** : un tampon par pays où l'on a réussi quelque chose (Tour, route, recette, découverte).
- **Carnet** : les découvertes comprises, les plats cuisinés, les mots trouvés, les routes parcourues. Chaque entrée renvoie à sa fiche (Afripulse, Vidafrica, Afrolang).
- **Sac** : les souvenirs.

Tout est **dérivé à la lecture** des parties réussies, sans table de stock (même principe que le passeport du 025) : pas de double vérité, pas de tâche de fond. Aucun point d'engagement (décision H2 de la 014).

### 3.3 Des transitions qui ne coupent pas

- **View Transitions API** (Nuxt : `experimental.viewTransition: true`) : la vignette du pays devient la photo plein écran de l'arrivée, le tampon vole vers le passeport. Repli sans animation sur les navigateurs qui ne la gèrent pas et avec `prefers-reduced-motion`.
- **Gabarit persistant** `africans-jeu` pour toutes les activités : le HUD et le son ne se rechargent pas entre deux écrans.
- **Son continu** : `useSonsJeu` garde l'ambiance d'un pays d'un écran à l'autre et la fond enchaînée au changement de pays.
- **Une seule voix** : le griot présente, félicite, relance, dans toutes les activités. Ses textes sont écrits par une personne, avec un ton, pas générés.

### 3.4 Des passerelles vers toute la plateforme

Le jeu est une porte d'entrée vers la plateforme, pas un module fermé :
- Chaque correction propose « En savoir plus » vers la fiche pays, la vidéo Vidafrica, la leçon Afrolang, l'émission télé.
- Dans l'autre sens, chaque fiche pays, recette ou personnalité propose « Jouer » (la recette, la découverte, l'étape du Tour).
- Ce qu'un membre apporte (recette, photo, récit Mémoire des familles) peut devenir, après revue, une épreuve ou une étape : la communauté nourrit le jeu.

---

## 4. Briques techniques — récapitulatif

| Besoin | Choix | Nouveau ? |
|---|---|---|
| Plein écran, HUD, sons, griot | `africans-jeu`, `HudPartie`, `useSonsJeu`, `Griot` | Existant |
| Transitions entre écrans | View Transitions API via Nuxt | Option Nuxt, aucune dépendance |
| Schémas animés (découvertes) | SVG + états CSS ; GSAP si besoin | GSAP facultatif (gratuit) |
| Cuisine, marché, atelier | Scènes 2D SVG/images en couches, Pointer Events | Aucune dépendance |
| Panoramas 360° | Photo Sphere Viewer | Existant (023) |
| Carte, trajets, tampons | `CarteAfriqueValeurs`, `CarteVoyage` | Existant (020/025) |
| Animations du griot plus vivantes | Rive (runtime MIT) | Facultatif, à décider plus tard |
| Images légères en 3G | AVIF/WebP, `srcset`, chargement différé, ffmpeg déjà dans l'image | Existant |
| Contenu sourcé | seeds générés + `catalogue.json` + `LICENCES.md` | Méthode existante (014–016) |

À éviter : un moteur 3D complet ou Unity/WebGL pour ces jeux. Le coût de chargement sur mobile africain annulerait l'immersion.

---

## 5. Retirer la touche « IA »

### 5.1 Ce que montre le code aujourd'hui (`components/jeu` + `pages/activites`)

| Motif | Occurrences | Lecture |
|---|---|---|
| Dégradés `bg-gradient`/`bg-linear` | 25 dans 17 fichiers | Le premier signe d'une interface générée. À remplacer par des aplats et de la vraie photo |
| Flou `blur-3xl`/`backdrop-blur` | 14 dans 10 fichiers | Verre dépoli et halos « pour la profondeur » : à retirer sauf sur une barre posée sur une photo |
| `rounded-2xl`/`rounded-3xl` | 20 dans 14 fichiers | Arrondis XXL partout : passer à 2 valeurs d'arrondi |
| `shadow-lg/xl/2xl` | 7 dans 7 fichiers | Ombre seulement pour ce qui flotte (modale, feuille) |
| `animate-pulse`/`animate-bounce` | 42 dans 33 fichiers | Garder les squelettes de chargement ; retirer les rebonds décoratifs |
| Police d'interface `--font-af: "Inter"` | global | Inter est la police par défaut de toutes les interfaces générées |

### 5.2 Direction proposée : la matière plutôt que l'effet

- **Du réel** : photos documentaires créditées, sons enregistrés, objets réels. C'est déjà la règle du rôle de curateur ; on l'étend à l'habillage.
- **Des objets du voyage** : papier du carnet, encre, tampons, étiquettes de bagage, cartels de musée. Ils portent l'identité sans motif décoratif.
- **Une typographie avec du caractère** pour les titres du jeu (garder Oswald ou choisir un caractère d'affiche), un texte lisible pour le reste ; deux familles au plus.
- **Peu de couleurs** : le chocolat de la marque, l'or réservé aux récompenses, l'indigo aux duels (déjà dans `main.css`) ; aplats, pas de dégradé.
- **Le mouvement sert l'action** : le pion voyage, le tampon frappe, le paquet s'ouvre. Rien ne flotte ni ne clignote pour rien. 150–300 ms, `prefers-reduced-motion` respecté.
- **Les mots** : retours précis (« Le fonio pousse en 60 jours, sans engrais ») plutôt que « Bravo ! Incroyable ! ». Pas de « Découvrez », « immersif », « révolutionnaire » dans l'interface.
- **Éviter les clichés africains** autant que les clichés IA : pas de motif wax en fond, pas de coucher de soleil sur la savane avec silhouette d'acacia, pas de typographie « tribale ».

### 5.3 Méthode

1. Écrire `DESIGN.md` à la racine (jetons, polices, règles, direction photo) : il n'existe pas encore, et c'est ce qui empêche le style de dériver d'une session à l'autre.
2. Montrer **trois directions** côte à côte sur un même écran (l'arrivée dans un pays + une épreuve) avant de toucher au code :
   - **Carnet de route** : papier, encre, tampons, photo documentaire, clair.
   - **Musée de nuit** : fond sombre, objets éclairés, cartels, sobre (proche du thème nuit de la Télé).
   - **Marché** : couleurs franches en aplat, photos serrées, énergique.
3. Après choix, passer les 30+ composants du jeu par lots, avec captures à 375, 768 et 1 440 px.

---

## 6. Découpage proposé

| Lot | Contenu | Pourquoi dans cet ordre | Migration |
|---|---|---|---|
| A | `DESIGN.md`, 3 directions, nettoyage des clichés du module jeu | Tout le reste s'habille avec | Aucune |
| B | « Quatre regards, un mot » | Le plus simple : une forme d'épreuve + du contenu | Additive (forme) |
| C | Carnet de route commun + carte comme entrée + transitions | Le lien demandé ; profite des lots suivants | Aucune (dérivé à la lecture) |
| D | Les Découvertes (10 premières fiches) | Contenu à sourcer avec soin | Additive |
| E | En cuisine (6 recettes, référentiel des ingrédients) | Le plus d'interactions à concevoir | Additive |
| F | Les routes (or et sel, côte swahilie) | S'appuie sur le 025 terminé | Additive |

Chaque lot suit le cycle habituel : spec → plan → tâches → implémentation, seeds idempotents et crédités.

## 7. Décisions à prendre

1. **Direction visuelle** : Carnet de route, Musée de nuit ou Marché (après la planche des trois directions) ?
2. **Entrée des activités** : la carte devient l'entrée par défaut, ou une simple bascule à côté des tuiles ?
3. **Mémoire de la traite** : visite de mémoire sans score (recommandé), ou exclue des routes ?
4. **Nom du jeu de mots** : « Quatre regards, un mot », « Le mot caché », autre ?
5. **Ordre des lots** : commencer par A puis B (recommandé), ou par les Découvertes ?
