# Feature Specification: Visites guidées de sites africains

**Feature Branch**: `023-visites-guidees`

**Created**: 2026-12-03

**Status**: Draft

**Input**: User description: "Visites guidées de sites touristiques africains dans la partie Activités (Lot 3 des maquettes specs/maquettes-activites/, recherche détaillée dans specs/recherche-visites-guidees.md). Une visite est un parcours éditorialisé sur un site déjà présent dans country_profile.site_touristique : une suite d'arrêts (panorama 360° ou photo), chacun avec la narration du griot, des points d'intérêt à retrouver dans l'image (jugés par le serveur, position jamais envoyée avant la trouvaille), et éventuellement une épreuve de jeu existante. Fin de visite : étoiles, prime de score de jeu à la première complétion seulement, tampon dans un carnet de voyage. Chaque arrêt porte obligatoirement son crédit. Back-office : créer une visite, téléverser un panorama, placer les points en cliquant dans la vue, lier des épreuves. Côté membre : liste sur une carte d'Afrique, page plein écran, mode explorateur, lien vers la fiche du site. Contraintes : mobile en 3G, gyroscope sur demande, accessibilité, 0 point d'engagement. Premier contenu : Lalibela, Grand Zimbabwe, Djenné, Tombouctou, île de Gorée, montagne de la Table."

## Contexte

Les maquettes présentées le 2026-12-03 (`specs/maquettes-activites/`) proposent un mode de jeu nouveau : **visiter un site** comme on le ferait avec un guide, arrêt par arrêt, en regardant autour de soi. La note `specs/recherche-visites-guidees.md` compare les visionneuses 360°, liste les sources de contenu utilisables et propose un modèle de données ; cette spec en retient le **quoi** et le **pourquoi**.

**Ce qui existe déjà et que la visite réutilise, sans le recréer** :

| Existant | Ce que la visite en tire |
|---|---|
| Fiches de sites touristiques (Opportunité Afrique) : nom, description, 5 photos, coordonnées | Une visite **s'attache** à une fiche ; la fiche gagne « Visiter » et la visite renvoie à la fiche |
| Moteur d'épreuves (choix, carte, ordre, paires), horloge et correction tenues par le serveur | Le quiz d'un arrêt **est** une épreuve ordinaire |
| Étoiles du Tour d'Afrique (100 / 80 / 60 %), primes par étoile idempotentes | Même règle pour noter une visite |
| Écran de partie plein écran, griot, sons, écran de fin (Lot 1) | Même gabarit et mêmes réactions |
| Crédit des médias montré à la correction (Lot 2, migration 46) | Même exigence d'attribution, étendue aux arrêts |

### Décisions héritées

- **H2** (2026-10-04) : le jeu ne crédite **aucun point d'engagement**. Seuls le score de jeu et la réputation bougent, et tout gain passe par le crédit à clé d'idempotence.
- **Aucune tâche de fond** : progression, étoiles et tampons se calculent à l'action ou à la lecture.
- **Rien de ce qui part avec la question ne trahit la réponse** : ni la position d'un point d'intérêt avant qu'il soit trouvé, ni un nom de fichier, ni une métadonnée d'image.
- **Droits** : seules des sources libres (Wikimedia Commons, Mapillary) ou des prises de vue cédées par écrit sont hébergées. Zamani, CyArk, Google : lien sortant seulement.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Faire une visite guidée (Priority: P1)

Un membre ouvre la visite « Lalibela, les églises taillées dans le roc ». Le griot présente le lieu en deux ou trois phrases. Le membre commence : le premier arrêt s'affiche en plein écran. S'il s'agit d'un panorama, il fait glisser la vue (ou tourne son téléphone, s'il l'a autorisé) pour regarder autour de lui ; s'il s'agit d'une photo, il peut l'agrandir et la parcourir. Une mission s'affiche : « Trouvez la croix taillée dans le toit ». Il touche l'endroit où il pense la voir. S'il a juste, un repère apparaît à cet endroit avec une courte explication ; sinon, un message l'encourage à chercher encore. Une fois les détails trouvés, l'arrêt propose une question (« Au XIIᵉ siècle, sous quel roi ces églises ont-elles été creusées ? »), sous minuteur, corrigée comme toute épreuve. Il passe à l'arrêt suivant. Au dernier arrêt, un écran de fin lui donne ses étoiles, son gain de score et le tampon du site dans son carnet.

**Why this priority**: c'est la promesse du mode. Sans ce parcours, rien d'autre n'a de sens ; avec lui seul (une visite saisie à la main), la valeur est démontrable.

**Independent Test**: avec une visite publiée de 3 arrêts (un panorama, deux photos), dont 2 points d'intérêt et 1 quiz, un membre la termine de bout en bout et reçoit étoiles, gain et tampon.

**Acceptance Scenarios**:

1. **Given** une visite publiée, **When** le membre l'ouvre, **Then** il voit le titre, le pays, la durée estimée, le nombre d'arrêts, l'introduction du griot et les crédits, avant de commencer.
2. **Given** un arrêt avec un point d'intérêt, **When** le membre touche un endroit à l'intérieur de la tolérance du point, **Then** le serveur confirme la trouvaille et la page affiche le repère et son explication ; **When** il touche ailleurs, **Then** rien n'est révélé de la position du point.
3. **Given** un arrêt avec un quiz, **When** le membre répond, **Then** la correction suit les règles habituelles (horloge du serveur, bonne réponse jamais envoyée avant la réponse, explication).
4. **Given** le dernier arrêt franchi, **When** la visite se termine, **Then** le membre voit ses étoiles (part des points obligatoires trouvés et des quiz réussis), son gain et le tampon du site.
5. **Given** une visite déjà terminée, **When** le membre la refait et obtient plus d'étoiles, **Then** il reçoit seulement la prime des étoiles nouvelles ; **When** il la refait sans faire mieux, **Then** il ne gagne rien.
6. **Given** un membre qui quitte au deuxième arrêt, **When** il revient plus tard, **Then** la visite reprend au premier arrêt non franchi.

---

### User Story 2 - Trouver une visite (Priority: P1)

Depuis Activités, un membre ou un visiteur ouvre « Visites guidées ». Une carte d'Afrique colore les pays qui ont au moins une visite ; une liste à côté présente chaque visite (vignette, titre, pays, durée, difficulté, étoiles déjà obtenues). Il filtre par pays ou par région et ouvre une visite. Depuis la fiche d'un site dans Opportunité Afrique, un bouton « Visiter » mène à la visite du site quand elle existe.

**Why this priority**: une visite introuvable n'est jamais jouée. C'est aussi la vitrine montrée au client.

**Independent Test**: avec 6 visites publiées dans 6 pays, la carte colore ces 6 pays, le filtre par pays ne garde que les bonnes visites, et la fiche de chaque site affiche « Visiter ».

**Acceptance Scenarios**:

1. **Given** des visites publiées, **When** un visiteur non connecté ouvre la liste, **Then** il voit la carte et la liste ; **When** il commence une visite, **Then** il est invité à se connecter.
2. **Given** un pays sans visite, **When** on survole ce pays, **Then** il n'est pas proposé comme filtre actif.
3. **Given** une visite retirée par l'administration, **When** on ouvre la liste, **Then** elle n'y figure plus, et le bouton « Visiter » disparaît de la fiche du site.

---

### User Story 3 - Créer une visite (Priority: P2)

Un administrateur crée une visite à partir d'une fiche de site. Il ajoute des arrêts dans l'ordre : pour chacun, il téléverse un panorama ou une photo (ou en choisit une parmi les 5 photos de la fiche), saisit le titre, la narration du griot et le crédit (auteur, licence, lien source). Il place les points d'intérêt en cliquant directement dans la vue, saisit l'indice et l'explication, règle la tolérance. Il lie, s'il le veut, une épreuve existante (de préférence une épreuve déjà tirée de ce site). Il prévisualise, puis publie.

**Why this priority**: sans outil de saisie, chaque visite demande un développeur. Le parcours membre (US1) peut toutefois être démontré avec un contenu semé, d'où P2.

**Independent Test**: un administrateur crée de zéro une visite de 3 arrêts avec 2 points et 1 quiz, la publie, et un membre peut la jouer (US1).

**Acceptance Scenarios**:

1. **Given** un arrêt sans crédit, **When** l'administrateur tente de publier la visite, **Then** la publication est refusée et l'arrêt fautif est signalé.
2. **Given** un panorama téléversé, **When** il est enregistré, **Then** il est réduit à 4096 px de large au plus, réencodé, ses métadonnées (dont la géolocalisation) retirées, et servi sous un nom qui ne dit rien de son contenu.
3. **Given** un fichier qui n'est pas une image, ou un panorama dont les proportions ne sont pas celles d'un 360° (2 pour 1), **When** l'administrateur le téléverse comme panorama, **Then** il est refusé avec un message qui dit pourquoi ; une photo ordinaire reste acceptée comme arrêt « photo ».
4. **Given** une visite publiée, **When** l'administrateur la modifie, **Then** les progressions et les tampons déjà obtenus par les membres sont conservés.
5. **Given** chaque création, modification, publication ou retrait, **Then** l'action est journalisée.

---

### User Story 4 - Explorer librement et tenir son carnet (Priority: P3)

Une fois une visite terminée, le membre peut la revoir en mode explorateur : tous les arrêts accessibles dans n'importe quel ordre, tous les points visibles avec leurs explications, sans minuteur ni gain. Dans son espace « Mes activités », un carnet de voyage montre les tampons des sites visités, avec la date et les étoiles.

**Why this priority**: prolonge l'intérêt et donne une raison de revenir, sans être nécessaire à la démonstration.

**Independent Test**: après une visite terminée, le mode explorateur montre tous les points, n'envoie aucune réponse au serveur et ne rapporte rien ; le carnet affiche un tampon.

**Acceptance Scenarios**:

1. **Given** une visite non terminée, **When** le membre cherche le mode explorateur, **Then** il n'y a pas accès.
2. **Given** le carnet, **When** le membre a terminé 3 visites, **Then** 3 tampons s'affichent, chacun avec son site, son pays, sa date de première complétion et sa meilleure note.

---

### Edge Cases

- **Un point d'intérêt visé en rafale** : au-delà de 10 essais manqués sur un arrêt, l'arrêt propose un indice plus précis puis la possibilité de passer ; un point passé compte comme non trouvé dans les étoiles. Cela empêche de balayer l'image pour trouver tous les points.
- **Une épreuve liée retirée ou devenue injouable** : le quiz de l'arrêt est sauté sans pénalité et sort du calcul des étoiles (même règle que les épreuves injouables du Tour).
- **Un panorama qui ne se charge pas** (réseau, appareil sans affichage 3D) : l'arrêt bascule sur une vue photo à plat de la même image ; s'il ne se charge pas du tout, le membre peut déclarer l'arrêt illisible, qui sort du calcul des étoiles.
- **Un arrêt modifié pendant qu'un membre le joue** : ce qui a déjà été trouvé reste acquis ; un point supprimé ne compte plus.
- **Une visite retirée en cours de partie** : le membre qui l'avait commencée peut la finir ; elle disparaît de la liste pour les autres.
- **Une fiche de site supprimée** : la visite ne peut plus être publiée ; une visite publiée est retirée et ses tampons restent dans les carnets.
- **Le gyroscope refusé ou absent** : la navigation au doigt, à la souris et au clavier reste complète.
- **Une même épreuve déjà rencontrée ailleurs** : elle ne rapporte de score qu'à sa première découverte, comme dans le Tour d'Afrique.

## Requirements *(mandatory)*

### Functional Requirements

**Visite et arrêts**

- **FR-001**: Une visite DOIT être rattachée à une fiche de site touristique existante, et porter un titre, une accroche, l'introduction du griot, une durée estimée, une difficulté (1 à 3) et un état (brouillon, publiée, retirée).
- **FR-002**: Une visite DOIT comporter de 1 à 12 arrêts ordonnés. Chaque arrêt est soit un **panorama 360°**, soit une **photo**, et porte un titre, la narration du griot et un texte de remplacement décrivant l'image.
- **FR-003**: Chaque arrêt DOIT porter un crédit complet (auteur, licence, lien source). Une visite dont un arrêt n'a pas de crédit NE DOIT PAS pouvoir être publiée.
- **FR-004**: Les licences acceptées DOIVENT se limiter à : domaine public, CC0, CC BY, CC BY-SA, ou cession de droits écrite. Une licence « pas d'utilisation commerciale » ou « pas de modification » DOIT être refusée.
- **FR-005**: Le crédit de chaque arrêt DOIT être visible pendant la visite, et le lien source accessible. Le crédit d'un arrêt NE DOIT PAS révéler la réponse d'une mission ou d'un quiz avant la réponse ; si c'est le cas, il n'est affiché qu'après la résolution de l'arrêt.

**Points d'intérêt**

- **FR-006**: Un arrêt PEUT porter de 0 à 5 points d'intérêt, chacun avec un libellé, un indice, une explication, une position dans l'image, une tolérance et un caractère obligatoire ou facultatif.
- **FR-007**: La position d'un point d'intérêt NE DOIT JAMAIS être envoyée au navigateur du membre avant qu'il l'ait trouvé (ou passé). Le membre envoie l'endroit qu'il vise ; seul le serveur décide si le point est trouvé.
- **FR-008**: Un même membre NE PEUT PAS viser plus de 10 fois sans succès sur un arrêt sans que la page lui propose un indice renforcé puis de passer le point (voir Cas limites).

**Quiz d'arrêt**

- **FR-009**: Un arrêt PEUT être lié à une épreuve existante, jouée sous horloge du serveur et corrigée par le moteur d'épreuves habituel ; aucune autre règle de correction n'est introduite.
- **FR-010**: Une épreuve liée retirée, injouable ou dont le média ne se charge pas DOIT être sautée sans pénalité et exclue du calcul des étoiles.

**Progression, étoiles et gains**

- **FR-011**: La progression d'un membre (arrêts franchis, points trouvés, quiz joués) DOIT être conservée pour qu'il reprenne là où il s'est arrêté.
- **FR-012**: Les étoiles d'une visite DOIVENT se calculer comme celles du Tour d'Afrique (3 étoiles à 100 %, 2 à 80 %, 1 à 60 %) sur la part des points obligatoires trouvés et des quiz réussis, les éléments injouables exclus.
- **FR-013**: La première complétion d'une visite DOIT rapporter une prime de score de jeu, et chaque étoile obtenue pour la première fois sa prime. Ces gains DOIVENT être idempotents : refaire une visite sans faire mieux ne rapporte rien, quel que soit le nombre de tentatives ou de requêtes simultanées.
- **FR-014**: Une visite NE DOIT créditer AUCUN point d'engagement. Une distinction « Visiteur » est attribuée aux paliers de 1, 10 et 25 visites terminées, à 0 point.
- **FR-015**: Les montants des primes DOIVENT être réglables par l'administration dans le paramétrage du jeu, sans livraison.

**Parcours membre**

- **FR-016**: La liste des visites DOIT être consultable sans compte (carte d'Afrique colorée par pays ayant une visite, liste filtrable par pays, région et difficulté). Commencer une visite DOIT demander un compte.
- **FR-017**: La visite DOIT se jouer en plein écran, avec les repères de l'écran de partie : quitter avec confirmation, progression par arrêt, son coupable, griot.
- **FR-018**: Les arrêts DOIVENT être chargés un par un : seul l'arrêt courant est téléchargé, le suivant au plus tôt quand le membre termine le courant.
- **FR-019**: L'orientation par le mouvement du téléphone NE DOIT s'activer qu'à la demande explicite du membre.
- **FR-020**: Toute la visite DOIT être jouable au clavier : orienter la vue, viser, passer à l'arrêt suivant, répondre au quiz. Chaque arrêt DOIT offrir son texte de remplacement aux lecteurs d'écran.
- **FR-021**: Une fois une visite terminée, le membre DOIT pouvoir la revoir en mode explorateur : arrêts dans n'importe quel ordre, points visibles, sans minuteur ni gain.
- **FR-022**: Le carnet de voyage DOIT montrer un tampon par visite terminée (site, pays, date de première complétion, meilleure note).
- **FR-023**: La fiche d'un site DOIT proposer « Visiter » quand une visite publiée lui est rattachée, et la visite DOIT renvoyer à la fiche (« Préparer un vrai voyage »).

**Back-office**

- **FR-024**: L'administration DOIT pouvoir créer, modifier, ordonner, prévisualiser, publier et retirer une visite et ses arrêts.
- **FR-025**: Un panorama téléversé DOIT être vérifié (vraie image, proportions 2 pour 1, taille raisonnable), réduit à 4096 px de large au plus, réencodé, débarrassé de toutes ses métadonnées et servi sous un nom opaque. Une photo d'arrêt suit les mêmes règles, sans contrainte de proportions.
- **FR-026**: Un arrêt photo DOIT pouvoir réutiliser l'une des photos déjà présentes sur la fiche du site.
- **FR-027**: L'administrateur DOIT pouvoir placer un point d'intérêt en cliquant dans la vue de l'arrêt, puis ajuster sa tolérance en voyant la zone couverte.
- **FR-028**: Toute création, modification, publication et tout retrait DOIT être journalisé dans l'audit.

**Contenu de départ**

- **FR-029**: Le lancement DOIT comprendre 6 visites publiées : Lalibela, Grand Zimbabwe, Djenné, Tombouctou, île de Gorée et montagne de la Table, chacune d'au moins 3 arrêts, 2 points d'intérêt et 1 quiz, avec des médias aux licences vérifiées. Ce contenu DOIT pouvoir être installé en production comme en local, de façon rejouable.

### Key Entities

- **Visite** : un parcours sur un site touristique. Titre, accroche, introduction du griot, durée, difficulté, état, prime. Rattachée à une fiche de site.
- **Arrêt** : une étape de la visite, dans un ordre. Nature (panorama ou photo), média, texte de remplacement, narration, orientation de départ, crédit (auteur, licence, source), quiz lié facultatif.
- **Point d'intérêt** : un détail à retrouver dans un arrêt. Libellé, indice, explication, position, tolérance, obligatoire ou non. Sa position est un secret tant qu'il n'est pas trouvé.
- **Progression de visite** : ce qu'un membre a accompli dans une visite. Arrêts franchis, points trouvés ou passés, quiz joués, meilleures étoiles, date de première complétion.
- **Tampon** : la trace d'une visite terminée dans le carnet du membre. Il se déduit de la progression, il n'est pas une donnée séparée.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Un membre qui découvre le mode termine une visite de 3 à 5 arrêts en moins de 10 minutes, sans aide extérieure.
- **SC-002**: Sur un téléphone en 3G, le premier arrêt d'une visite est visible en moins de 8 secondes, et chaque arrêt suivant en moins de 6 secondes.
- **SC-003**: Aucun point d'intérêt n'est localisable en lisant les échanges entre la page et le serveur avant sa trouvaille (vérifié en recette sur les 6 visites de départ).
- **SC-004**: 100 % des arrêts publiés ont un crédit complet et une licence de la liste autorisée.
- **SC-005**: Refaire 5 fois une même visite, y compris avec des requêtes envoyées en double, ne crédite jamais deux fois la même prime.
- **SC-006**: Un administrateur crée et publie une visite de 3 arrêts avec 2 points et 1 quiz en moins de 20 minutes.
- **SC-007**: Une visite entière se joue sans souris ni écran tactile, au clavier seul.
- **SC-008**: Les 6 visites de départ sont jouables au lancement, dans 6 pays différents.

## Assumptions

- **Arrêts photo pour la plupart des sites de départ** : la collecte du 2026-12-03 n'a trouvé aucun panorama 360° libre pour l'Éthiopie, le Mali, le Zimbabwe ni le Sénégal hors plage de Ouakam. Les visites de Lalibela, Djenné, Tombouctou, Grand Zimbabwe et Gorée commenceront donc par des **arrêts photo** (Commons, photos des fiches), la montagne de la Table par des **panoramas** déjà collectés. Les panoramas propres viendront de prises de vue cédées, hors de cette feature.
- **Création réservée à l'administration** : les propositions de visites par les membres (avec modération et cession de droits) sont hors de cette feature.
- **Lien avec le Tour d'Afrique et la Journée d'un pays hors périmètre** : une visite n'ouvre pas d'étape du Tour et n'est pas multipliée par la Journée dans cette feature ; ces branchements font l'objet d'une suite.
- **Pas d'audio enregistré obligatoire** : la narration du griot est un texte ; un enregistrement audio par arrêt est facultatif.
- **Pas de tuiles multirésolution** : la limite de 4096 px suffit aux objectifs de SC-002 ; le découpage en tuiles est hors périmètre.
- **Prime par défaut** : 50 points de score de jeu à la première complétion et 20 par étoile nouvelle, réglables (FR-015).
- **Les épreuves liées sont des épreuves existantes** : la saisie d'un quiz se fait dans l'écran de revue des épreuves actuel, pas dans l'éditeur de visite.
- **Dépendances** : fiches de sites touristiques (Opportunité Afrique), moteur d'épreuves et crédit idempotent du jeu, règle des étoiles du Tour d'Afrique, écran de partie plein écran (Lot 1), crédit des médias (Lot 2).
