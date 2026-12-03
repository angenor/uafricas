# Feature Specification: Contes du terroir — la veillée du griot

**Feature Branch**: `027-contes-du-terroir`

**Created**: 2026-12-03

**Status**: Draft

**Input**: User description: "Contes du terroir (« la veillée du griot ») — nouvelle activité de la partie Activités. Mettre en scène les contes des cultures et communautés africaines : un conte découpé en 5 à 8 scènes illustrées (style théâtre d'ombres, décor en couches plus large que l'écran que le joueur parcourt), narration du griot (texte français + audio du conteur, langue d'origine si disponible, sous-titres), personnages à découvrir en les touchant, « Le saviez-vous ? » ludiques, paris sur la suite qui ne modifient JAMAIS le conte (aucun embranchement : garder la source), morale reliée à un proverbe Codimoi, quiz final avec les épreuves existantes, carnet de contes, variantes du même conte chez d'autres peuples. Provenance obligatoire par conte, droits cédés par écrit, contes sacrés exclus, relecture culturelle avant publication. Réutilise le squelette des visites guidées (spec 023). 0 point d'engagement, aucune tâche de fond, mobile 3G, accessibilité. MVP : 3 contes de 6 scènes."

## Contexte

Les contes africains se transmettent à l'oral, à la veillée, et se perdent quand les aînés ne sont plus là pour les dire. Cette activité les **met en scène** pour les faire découvrir de façon ludique, sans les déformer, et en gardant pour chacun **la trace de sa source** : de quel peuple il vient, dans quelle langue, qui l'a raconté, qui l'a recueilli.

Le nom retenu est **« Contes du terroir »**, sous-titré **« la veillée du griot »**. Le griot, déjà la voix unique des activités, y retrouve son rôle d'origine : celui qui raconte.

**Ce qui existe déjà et que le conte réutilise, sans le recréer** :

| Existant | Ce que le conte en tire |
|---|---|
| Visites guidées (spec 023) : arrêts ordonnés, points d'intérêt jugés par le serveur, épreuves liées, étoiles, prime à la première complétion, tampon | Même squelette : un arrêt devient une **scène**, un point d'intérêt devient un **détail caché**, le tampon devient l'entrée du **carnet de contes** |
| Moteur d'épreuves (choix, ordre, paires, carte), horloge et correction tenues par le serveur, dérivation puis revue | Le quiz final **est** une suite d'épreuves ordinaires, dérivées du conte publié puis revues |
| Écran de partie plein écran, griot, sons, direction « Carnet de route » | Même gabarit, même voix, même identité visuelle |
| Codimoi (proverbes attribués à un peuple) | La morale d'un conte peut renvoyer à un proverbe |
| Crédit des médias (Lot 2, Lot A) | Même exigence d'attribution, étendue aux textes, voix et illustrations |
| Carte d'Afrique colorée par pays | La liste des contes et les variantes |

### Décisions héritées

- **H2** (2026-10-04) : le jeu ne crédite **aucun point d'engagement**. Seuls le score de jeu et la réputation bougent, et tout gain passe par le crédit à clé d'idempotence.
- **Aucune tâche de fond** : progression, étoiles et carnet se calculent à l'action ou à la lecture.
- **Rien de ce qui part avec la question ne trahit la réponse** : ni la suite d'un pari avant que le joueur ait parié, ni la position d'un détail caché avant qu'il l'ait trouvé, ni un nom de fichier.
- **Droits** : seules des sources libres ou cédées par écrit sont hébergées (licences de la spec 023, FR-004).

### Principe propre à cette activité : garder la source

Le conte **ne change jamais** selon ce que fait le joueur. Il n'y a ni embranchement ni fin alternative. Le joueur **parie** sur la suite, puis le conte révèle ce qui se passe réellement. Un conte à plusieurs fins serait un conte déformé.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Vivre un conte à la veillée (Priority: P1)

Un membre ouvre « Anansi et la boîte aux histoires ». Avant de commencer, il voit d'où vient le conte : peuple akan, Ghana, langue twi, raconté par tel conteur, recueilli par tel collecteur, et à quelle occasion on le dit. Le griot ouvre la veillée avec la formule traditionnelle d'ouverture.

La première scène s'affiche en plein écran : un décor en ombres plus large que l'écran. Le membre le fait défiler du doigt, à la souris ou aux flèches. Il touche Anansi : une fiche s'ouvre (nom, nom en twi, trait — la ruse —, ce qu'il symbolise dans la tradition akan). La narration se déroule, en texte et, quand elle existe, en voix enregistrée.

Un « Le saviez-vous ? » explique ce qu'est le « dieu du ciel » Nyame pour les Akan. Plus loin, le griot demande : « Comment Anansi va-t-il capturer le python ? ». Le membre choisit parmi trois suites, puis le conte révèle la vraie. Sa réponse ne change rien au récit.

À la fin, le griot dit la morale et la formule de clôture. Le conte renvoie au proverbe akan qui porte la même leçon. Un court quiz suit (remettre les scènes dans l'ordre, associer chaque personnage à son trait). Puis vient l'écran de fin : étoiles, gain, et l'entrée du conte dans le carnet du membre.

**Why this priority**: c'est la promesse de l'activité. Avec ce seul parcours et un conte semé, la valeur est démontrable au client.

**Independent Test**: avec un conte publié de 6 scènes (3 personnages, 2 paris, 2 détails cachés, 3 épreuves au quiz), un membre le termine de bout en bout et reçoit étoiles, gain et entrée dans le carnet.

**Acceptance Scenarios**:

1. **Given** un conte publié, **When** le membre l'ouvre, **Then** il voit, avant de commencer, le titre, le peuple, la langue, le ou les pays, la durée estimée, le conteur, le collecteur, le contexte de récit et les crédits.
2. **Given** une scène, **When** le membre touche un personnage, **Then** sa fiche s'ouvre sans interrompre la narration plus de temps qu'il ne le souhaite.
3. **Given** un pari, **When** le membre choisit une suite, **Then** le serveur enregistre ce choix comme définitif et renvoie alors seulement la vraie suite ; **When** il a mal parié, **Then** le récit continue exactement comme s'il avait bien parié.
4. **Given** une scène avec un détail caché, **When** le membre touche un endroit dans la tolérance du détail, **Then** le serveur confirme la trouvaille et la page affiche le détail et son explication ; **When** il touche ailleurs, **Then** rien n'est révélé de la position du détail.
5. **Given** la dernière scène franchie, **When** le quiz final se termine, **Then** le membre voit ses étoiles, son gain, le nombre de suites devinées et l'entrée du conte dans son carnet.
6. **Given** un conte déjà terminé, **When** le membre le refait et obtient plus d'étoiles, **Then** il ne reçoit que la prime des étoiles nouvelles ; **When** il ne fait pas mieux, **Then** il ne gagne rien.
7. **Given** un membre qui quitte à la troisième scène, **When** il revient, **Then** le conte reprend à la première scène non franchie.

---

### User Story 2 - Écouter un conte sans compte et trouver un conte (Priority: P1)

Depuis Activités, un membre ou un visiteur ouvre « Contes du terroir ». Une carte d'Afrique colore les pays dont au moins un conte est publié. Une liste à côté présente chaque conte : illustration, titre, peuple, pays, durée, et les étoiles déjà obtenues pour un membre. Il filtre par région, pays ou langue.

Un visiteur sans compte peut **écouter et lire le conte entier** en mode veillée : scènes, narration, personnages, « Le saviez-vous ? » et provenance. Il ne parie pas, ne cherche pas les détails, ne joue pas le quiz et ne gagne rien. À la fin, il est invité à se connecter pour jouer.

**Why this priority**: l'objectif premier est de transmettre. Un conte réservé aux comptes transmettrait moins. Et un conte introuvable n'est jamais joué.

**Independent Test**: avec 3 contes publiés dans 3 pays, la carte colore ces 3 pays, le filtre par langue ne garde que les bons contes, et un visiteur déconnecté lit un conte de bout en bout sans qu'aucun gain ne soit enregistré.

**Acceptance Scenarios**:

1. **Given** des contes publiés, **When** un visiteur ouvre la liste, **Then** il voit la carte et la liste ; **When** il ouvre un conte, **Then** il peut le suivre en entier en mode veillée.
2. **Given** le mode veillée, **When** le visiteur arrive à un pari, **Then** la suite est simplement racontée, sans question.
3. **Given** un conte retiré, **When** on ouvre la liste, **Then** il n'y figure plus.

---

### User Story 3 - Publier un conte avec sa source et sa relecture culturelle (Priority: P2)

Un administrateur crée un conte. Il saisit d'abord sa **provenance** :
- peuple ou communauté, langue, pays et région ;
- type de source (collecte orale, archive, réécriture) et références consultées ;
- conteur et collecteur, avec leur consentement et la date ;
- licence ;
- formules d'ouverture et de clôture ;
- contexte : quand et pourquoi on le raconte.

Il crée ou reprend les **personnages** du répertoire. Lièvre, hyène, tortue, araignée reviennent d'un conte à l'autre dans une même tradition.

Il compose les **scènes** dans l'ordre. Pour chacune :
- il choisit le décor en couches et place les personnages en cliquant dans la vue ;
- il écrit la narration en fragments et joint, s'il l'a, l'enregistrement du conteur ;
- il ajoute au besoin un « Le saviez-vous ? », un pari (2 à 4 suites, dont la vraie) et des détails cachés.

Il saisit la morale, la relie à un proverbe s'il en existe un, ajoute les variantes connues chez d'autres peuples et prévisualise. Il **soumet à la relecture**. Un relecteur culturel désigné lit le conte, atteste qu'il n'est ni sacré ni initiatique et qu'il respecte la tradition, puis l'approuve ou le renvoie avec un motif. Seul un conte approuvé peut être publié.

**Why this priority**: sans outil de saisie et sans relecture, chaque conte demande un développeur et aucune garantie culturelle n'existe. Le parcours membre (US1) peut toutefois être démontré avec un contenu semé, d'où P2.

**Independent Test**: un administrateur crée de zéro un conte de 5 scènes, le soumet ; un relecteur le renvoie avec un motif, puis l'approuve après correction ; le conte est publié et un membre peut le jouer (US1).

**Acceptance Scenarios**:

1. **Given** un conte sans peuple d'origine, sans langue, sans type de source ou sans licence, **When** l'administrateur le soumet à la relecture, **Then** la soumission est refusée et le champ manquant est signalé.
2. **Given** un conte de type « collecte orale », **When** le consentement du conteur n'est pas renseigné, **Then** la soumission est refusée.
3. **Given** une illustration, une voix ou un texte sous licence « pas d'utilisation commerciale » ou « pas de modification », **When** l'administrateur l'enregistre, **Then** il est refusé.
4. **Given** un conte en relecture, **When** le relecteur le renvoie, **Then** l'auteur voit le motif et le conte redevient modifiable ; **When** le relecteur l'approuve, **Then** son nom, sa qualité et la date d'approbation sont conservés et affichés avec la provenance.
5. **Given** un conte publié, **When** l'administrateur en modifie le texte, les scènes, la morale ou la provenance, **Then** le conte repasse en relecture et n'est plus proposé aux nouveaux lecteurs jusqu'à la nouvelle approbation ; les membres qui l'avaient commencé peuvent le finir.
6. **Given** chaque création, modification, soumission, approbation, renvoi, publication ou retrait, **Then** l'action est journalisée.

---

### User Story 4 - Tenir son carnet de contes et découvrir les variantes (Priority: P3)

Dans « Mes activités », le carnet de contes montre une entrée par conte terminé : l'illustration, le peuple, la morale, la date et la meilleure note. En fin de conte et depuis le carnet, le membre voit les **variantes** : « Ce conte se raconte aussi chez les Wolof, avec Leuk le lièvre », chaque variante avec son peuple, un court résumé de ce qui change et sa source. Les pays concernés sont mis en évidence sur une carte.

Un conte terminé peut être revu en mode veillée, sans quiz ni gain.

**Why this priority**: prolonge l'intérêt et montre la parenté des cultures, sans être nécessaire à la démonstration.

**Independent Test**: après un conte terminé qui porte 2 variantes, le carnet affiche son entrée et la carte des variantes met en évidence les pays des 3 versions.

**Acceptance Scenarios**:

1. **Given** 3 contes terminés, **When** le membre ouvre son carnet, **Then** 3 entrées s'affichent, chacune avec son peuple, sa morale, sa date de première complétion et sa meilleure note.
2. **Given** un conte avec variantes, **When** le membre ouvre les variantes, **Then** chacune affiche son peuple, ce qui la distingue et sa source.

---

### Edge Cases

- **Un détail caché visé en rafale** : même règle que les visites guidées. Au-delà de 10 essais manqués sur une scène, un indice renforcé est proposé, puis la possibilité de passer ; un détail passé compte comme non trouvé.
- **Un pari envoyé deux fois ou après la révélation** : seul le premier choix compte ; le pari ne peut pas être rejoué dans la même lecture.
- **L'enregistrement audio ne se charge pas** : la narration reste lisible en texte et la scène reste jouable ; aucune scène n'exige l'audio.
- **Une épreuve du quiz retirée ou injouable** : elle est sautée sans pénalité et sort du calcul des étoiles.
- **Un conte sans épreuve jouable au quiz** : il ne peut pas être publié. Les étoiles n'auraient pas de base.
- **Un conteur ou une communauté retire son consentement** : l'administration retire le conte, l'enregistrement de la voix n'est plus servi, et les entrées déjà inscrites dans les carnets restent avec la mention « retiré à la demande de la source ».
- **Un conte signalé comme sacré ou inexact après publication** : un membre peut le signaler ; l'administration est prévenue et peut le renvoyer en relecture. Il n'y a jamais de retrait automatique sur un seul signalement.
- **Un personnage du répertoire modifié** : la modification se voit dans tous les contes où il apparaît, et ces contes ne repassent pas en relecture. La fiche d'un personnage ne raconte pas le conte.
- **Un peuple présent dans plusieurs pays** : le conte porte plusieurs pays et colore chacun sur la carte.
- **Un appareil qui demande moins d'animations** : le défilement en couches devient un défilement simple, sans effet de profondeur.

## Requirements *(mandatory)*

### Functional Requirements

**Conte et provenance**

- **FR-001**: Un conte DOIT porter un titre, une accroche, une durée estimée, une illustration de couverture, une morale et un état (brouillon, en relecture, approuvé, publié, retiré).
- **FR-002**: Un conte DOIT porter sa provenance complète :
  - le peuple ou la communauté d'origine, la langue, au moins un pays (ou une région quand le peuple n'est pas rattachable à un pays) ;
  - le type de source (collecte orale, archive, réécriture) et les références consultées ;
  - la licence du texte et le contexte de récit (quand et pourquoi on le raconte).
  La formule d'ouverture et la formule de clôture sont facultatives, mais affichées quand elles existent.
- **FR-003**: Un conte de type « collecte orale » DOIT nommer son conteur et son collecteur, la date de collecte et l'attestation de leur consentement. Un conte de type « réécriture » DOIT citer les sources de la trame et nommer l'auteur de la réécriture.
- **FR-004**: Aucune version écrite protégée par le droit d'auteur NE DOIT être reprise telle quelle. Le texte publié est soit une réécriture pour UAfricas, soit une collecte cédée, soit une archive du domaine public.
- **FR-005**: Les licences acceptées pour les textes, illustrations, décors et voix DOIVENT être celles des visites guidées : domaine public, CC0, CC BY, CC BY-SA, ou cession de droits écrite. Toute autre licence DOIT être refusée.
- **FR-006**: La provenance et les crédits (texte, illustrations, voix) DOIVENT être visibles avant de commencer et accessibles pendant tout le conte.
- **FR-007**: Un conte PEUT être relié à un proverbe Codimoi publié qui porte la même leçon. Le proverbe s'affiche avec la morale.

**Scènes, personnages, détails**

- **FR-008**: Un conte DOIT comporter de 5 à 8 scènes ordonnées. Chaque scène porte :
  - un décor en couches (fond, plan médian, avant-plan), plus large que l'écran et parcouru par le joueur ;
  - une narration en un ou plusieurs fragments de texte ;
  - un texte de remplacement décrivant la scène ;
  - les personnages présents et leur position.
- **FR-009**: Une scène PEUT porter un enregistrement de la voix du conteur. Quand il existe, le texte de la narration DOIT s'afficher en sous-titre pendant l'écoute. Quand une version en langue d'origine existe, le joueur DOIT pouvoir choisir de l'écouter avec le sous-titre français.
- **FR-010**: Les personnages DOIVENT appartenir à un répertoire réutilisable d'un conte à l'autre. Chacun porte un nom, son nom en langue, un trait, une symbolique dans la tradition, une silhouette et sa provenance culturelle. Toucher un personnage DOIT ouvrir sa fiche.
- **FR-011**: Une scène PEUT porter un « Le saviez-vous ? » : un court texte d'explication (symbolique, contexte, mot en langue avec sa traduction).
- **FR-012**: Une scène PEUT porter de 0 à 3 détails cachés, avec les mêmes règles que les points d'intérêt des visites guidées. Leur position NE DOIT JAMAIS être envoyée au navigateur avant leur trouvaille. Seul le serveur décide si un détail est trouvé.

**Paris sur la suite**

- **FR-013**: Une scène PEUT porter un pari : une question et 2 à 4 suites possibles, dont une seule est la vraie. Un conte porte au plus un pari par scène.
- **FR-014**: La vraie suite NE DOIT être envoyée au navigateur qu'après le choix du joueur. Le choix est définitif pour cette lecture.
- **FR-015**: Un pari NE DOIT JAMAIS modifier la suite du récit. Le conte est identique pour tous les joueurs, quels que soient leurs paris.
- **FR-016**: Les paris NE DOIVENT PAS entrer dans le calcul des étoiles ni rapporter de score. L'écran de fin affiche le nombre de suites devinées.

**Quiz final, étoiles et gains**

- **FR-017**: Un conte DOIT se terminer par un quiz de 3 à 5 épreuves ordinaires, jouées sous l'horloge du serveur et corrigées par le moteur d'épreuves habituel.
- **FR-018**: Les épreuves du quiz DOIVENT pouvoir être dérivées du conte publié, puis revues avant d'être servies, comme les autres modules. Formes visées :
  - remettre des scènes dans l'ordre ;
  - associer des personnages à leur trait ;
  - retrouver la morale parmi plusieurs ;
  - situer le peuple d'origine sur la carte.
  L'administration PEUT aussi lier des épreuves saisies à la main.
- **FR-019**: Les étoiles DOIVENT se calculer comme celles du Tour d'Afrique (3 à 100 %, 2 à 80 %, 1 à 60 %) sur la part des épreuves du quiz réussies et des détails cachés trouvés, les éléments injouables exclus.
- **FR-020**: La première complétion d'un conte DOIT rapporter une prime de score de jeu, et chaque étoile obtenue pour la première fois sa prime. Ces gains DOIVENT être idempotents, quel que soit le nombre de lectures ou de requêtes simultanées.
- **FR-021**: Un conte NE DOIT créditer AUCUN point d'engagement. Une distinction « Gardien des contes » est attribuée aux paliers de 1, 5 et 15 contes terminés, à 0 point.
- **FR-022**: Les montants des primes DOIVENT être réglables par l'administration dans le paramétrage du jeu, sans livraison.

**Parcours**

- **FR-023**: La liste des contes DOIT être consultable sans compte : carte d'Afrique colorée par pays ayant un conte publié, liste filtrable par région, pays et langue.
- **FR-024**: Un visiteur sans compte DOIT pouvoir suivre un conte publié en entier en mode veillée (scènes, narration, voix, personnages, « Le saviez-vous ? », provenance, variantes), sans pari, sans détail caché, sans quiz et sans gain. Jouer DOIT demander un compte.
- **FR-025**: Le conte DOIT se jouer en plein écran, avec les repères de l'écran de partie : quitter avec confirmation, progression par scène, son coupable, griot.
- **FR-026**: La progression d'un membre (scènes franchies, paris faits, détails trouvés, quiz joué) DOIT être conservée pour qu'il reprenne là où il s'est arrêté.
- **FR-027**: Les scènes DOIVENT être chargées une par une : seule la scène courante est téléchargée, la suivante au plus tôt quand le joueur termine la courante.
- **FR-028**: Tout le conte DOIT être jouable au clavier : parcourir le décor, ouvrir une fiche de personnage, parier, viser un détail, passer à la scène suivante, répondre au quiz. Chaque scène DOIT offrir son texte de remplacement et sa narration complète aux lecteurs d'écran.
- **FR-029**: Quand l'appareil demande moins d'animations, le décor DOIT se parcourir sans effet de profondeur ni animation de personnage.
- **FR-030**: Le carnet de contes DOIT montrer une entrée par conte terminé (illustration, peuple, morale, date de première complétion, meilleure note).
- **FR-031**: Un conte DOIT pouvoir porter des variantes : une autre version du même récit chez un autre peuple, avec ce peuple, ses pays, un court résumé de ce qui change et sa source. Les variantes DOIVENT s'afficher en fin de conte et depuis le carnet, avec les pays concernés mis en évidence sur une carte.
- **FR-032**: Un membre DOIT pouvoir signaler un conte (sacré, inexact, irrespectueux, droits) avec un motif. Le signalement prévient l'administration ; il ne retire jamais le conte automatiquement.

**Back-office et relecture culturelle**

- **FR-033**: L'administration DOIT pouvoir créer, modifier, ordonner, prévisualiser et soumettre un conte, ses scènes, ses personnages du répertoire et ses variantes.
- **FR-034**: L'administrateur DOIT pouvoir placer un personnage ou un détail caché en cliquant dans la vue de la scène, puis régler la tolérance d'un détail en voyant la zone couverte.
- **FR-035**: Les illustrations, décors et enregistrements téléversés DOIVENT être vérifiés (vrai fichier image ou son), réencodés, débarrassés de toutes leurs métadonnées et servis sous un nom opaque.
- **FR-036**: Un conte NE DOIT être publié qu'après l'approbation d'un relecteur culturel. Le relecteur est une personne à qui l'administration a donné ce droit, avec sa qualité (par exemple : conteur, chercheur, membre de la communauté).
- **FR-037**: L'approbation DOIT comporter l'attestation que le conte n'est ni sacré ni initiatique et peut être dit publiquement, ainsi que le nom du relecteur, sa qualité et la date. Le renvoi DOIT comporter un motif lisible par l'auteur.
- **FR-038**: Toute modification du texte, des scènes, de la morale ou de la provenance d'un conte publié DOIT le repasser en relecture et le retirer des nouvelles lectures jusqu'à la nouvelle approbation.
- **FR-039**: Toute création, modification, soumission, approbation, renvoi, publication et tout retrait DOIT être journalisé dans l'audit.
- **FR-040**: Un conte retiré à la demande de sa source DOIT cesser d'être servi, voix comprise, tout en laissant dans les carnets une entrée qui en garde la mention.

**Contenu de départ**

- **FR-041**: Le lancement DOIT comprendre 3 contes publiés, de 3 régions différentes (Afrique de l'Ouest, Afrique centrale ou de l'Est, Afrique australe). Chacun compte 6 scènes, au moins 3 personnages, 2 paris, 2 détails cachés, 3 épreuves au quiz, une provenance complète, des droits vérifiés et une approbation de relecture. Ce contenu DOIT pouvoir être installé en production comme en local, de façon rejouable.

### Key Entities

- **Conte** : un récit d'une tradition. Titre, accroche, durée, couverture, morale, proverbe lié facultatif, état. Porte sa provenance et sa relecture.
- **Provenance** : d'où vient le conte. Peuple ou communauté, langue, pays ou région, type de source, références, conteur, collecteur, date, consentement, licence, formules d'ouverture et de clôture, contexte de récit.
- **Relecture** : l'avis culturel sur une version du conte. Relecteur, qualité, attestation, décision (approuvé ou renvoyé), motif, date.
- **Personnage** : une figure du répertoire, réutilisable entre contes. Nom, nom en langue, trait, symbolique, silhouette, tradition.
- **Scène** : une étape du conte, dans un ordre. Décor en couches, fragments de narration, voix facultative (française, en langue d'origine), texte de remplacement, personnages placés, « Le saviez-vous ? », pari et détails cachés facultatifs.
- **Pari** : une question sur la suite, avec 2 à 4 suites, dont la vraie. Elle reste secrète jusqu'au choix.
- **Détail caché** : un élément à retrouver dans une scène. Libellé, explication, position, tolérance. Sa position reste secrète jusqu'à la trouvaille.
- **Variante** : la version du même conte chez un autre peuple. Peuple, pays, résumé de la différence, source.
- **Lecture** : ce qu'un membre a accompli dans un conte. Scènes franchies, paris, détails trouvés ou passés, quiz joué, meilleures étoiles, date de première complétion.
- **Entrée de carnet** : la trace d'un conte terminé. Elle se déduit de la lecture et n'est pas une donnée séparée.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Un membre qui découvre l'activité termine un conte de 6 scènes, quiz compris, en moins de 12 minutes, sans aide extérieure.
- **SC-002**: Sur un téléphone en 3G, la première scène d'un conte est visible en moins de 8 secondes, et chaque scène suivante en moins de 5 secondes.
- **SC-003**: Aucune vraie suite de pari ni aucune position de détail caché ne se lit dans les échanges entre la page et le serveur avant le choix ou la trouvaille (vérifié en recette sur les 3 contes de départ).
- **SC-004**: 100 % des contes publiés ont une provenance complète, une licence autorisée pour chaque texte, illustration et voix, et une approbation de relecture datée et nominative.
- **SC-005**: Deux membres qui parient différemment sur un même conte lisent exactement le même récit (vérifié en recette).
- **SC-006**: Relire 5 fois un même conte, y compris avec des requêtes envoyées en double, ne crédite jamais deux fois la même prime.
- **SC-007**: Un conte entier se joue au clavier seul, et se suit en entier avec un lecteur d'écran.
- **SC-008**: Un administrateur compose et soumet un conte de 6 scènes à partir d'un texte et d'illustrations prêts en moins de 45 minutes.
- **SC-009**: Les 3 contes de départ sont jouables au lancement, dans 3 régions différentes.

## Assumptions

- **Contes de départ proposés, à confirmer par le client et le relecteur** :
  - Ouest : « Anansi et la boîte aux histoires » (Akan, Ghana) ;
  - Est : un conte d'Abunuwasi (Swahili, Kenya et Tanzanie) ;
  - Australe : un conte de Kalulu le lièvre (Chewa et Bemba, Malawi et Zambie).
  Leuk le lièvre et Bouki l'hyène (Wolof) servent de variante au conte d'Anansi ou de quatrième conte. Tous sont **réécrits pour UAfricas** à partir de leur trame traditionnelle ; aucune version publiée protégée n'est reprise (Birago Diop, *La Belle Histoire de Leuk-le-Lièvre*).
- **Style visuel** : théâtre d'ombres (silhouettes découpées sur des fonds à motifs textiles), conforme à la direction « Carnet de route ». Il est peu coûteux, cohérent d'un conte à l'autre et léger en 3G. Les illustrations sont commandées à des illustrateurs africains avec cession écrite, ou tirées de sources libres.
- **Voix facultative** : le texte est obligatoire ; l'enregistrement du conteur est recommandé, mais un conte sans voix reste publiable. La version en langue d'origine est facultative.
- **Relecteur culturel** : un droit donné par l'administration à une personne, sans nouveau type de compte. Le choix des relecteurs revient au client. Un même administrateur peut être auteur et relecteur en local ; en production, le client désigne des personnes distinctes.
- **Pas de versionnement** : un conte publié modifié repasse en relecture et disparaît des nouvelles lectures jusqu'à la nouvelle approbation (FR-038), plutôt que de garder deux versions en parallèle.
- **Personnages animés simplement** : silhouettes fixes ou à quelques poses, sans animation image par image ni outil d'animation dédié.
- **Primes par défaut** : 30 points de score de jeu à la première complétion et 15 par étoile nouvelle, réglables (FR-022).
- **Hors périmètre (lots suivants)** :
  - collecte par les membres (« Racontez un conte de chez vous », branchée sur Mémoire des familles, avec modération et cession) ;
  - carte complète des variantes à l'échelle du continent ;
  - narration intégrale en langues locales ;
  - « Conte de la semaine » et lien avec la Journée d'un pays ou le Tour d'Afrique.
- **Dépendances** :
  - moteur d'épreuves, dérivation et revue, crédit idempotent du jeu ;
  - règle des étoiles du Tour d'Afrique ;
  - mécanique des points d'intérêt des visites guidées (spec 023) ;
  - écran de partie plein écran, griot et sons ;
  - Codimoi (proverbes attribués à un peuple) ;
  - crédit des médias ;
  - carte d'Afrique colorée ;
  - audit.
