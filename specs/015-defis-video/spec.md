# Feature Specification : Défis vidéo

**Feature Branch** : `015-defis-video`

**Created** : 2026-10-04

**Status** : Draft

**Input** : deuxième format de concours après la bataille de photos (feature 014) : raconter un proverbe en vidéo, danser un rythme de sa région, présenter son village, filmer une recette courte.

## Contexte

La feature 014 a livré un moteur de concours complet : appel à participation, modération avant publication, vote à l'aveugle par confrontations de paires, résultats et récompenses, jury en option, signalement. Elle a été conçue pour accueillir d'autres formats **sans refaire ce cycle** : le vote, le dépouillement et les récompenses ne regardent jamais ce qui a été déposé, seulement qu'une participation existe.

Cette feature ajoute le format **vidéo**. Le cycle, ses règles et ses écrans d'administration restent ceux de la 014. Ce qui change tient au contenu lui-même :

- **déposer une vidéo**, dont la plateforme vérifie la durée (60 secondes au plus) ;
- **la confidentialité** : ne jamais publier la position où elle a été filmée ;
- **la regarder pour la juger** : on ne départage pas deux vidéos d'un coup d'œil comme deux photos.

Vocabulaire repris de la 014 : un **concours** est un appel à créations borné dans le temps ; une **participation**, la création déposée par un membre ; une **confrontation**, la présentation de deux participations à un votant.

## User Scenarios & Testing *(mandatory)*

### User Story 1 : Déposer une vidéo à un défi (Priority : P1)

Le défi « Racontez votre proverbe préféré » est ouvert. Un membre filme son proverbe au téléphone (45 secondes), le dépose avec une légende, et choisit l'image qui représentera sa vidéo dans la galerie. Il est prévenu que sa vidéo sera relue avant d'être publiée. Le lendemain, il apprend qu'elle est acceptée.

**Why this priority** : sans dépôt, pas de défi. C'est aussi là que se jouent les deux nouveautés délicates du format : la durée et la confidentialité.

**Independent Test** : avec un défi vidéo ouvert, déposer une vidéo valide puis des vidéos fautives (trop longue, trop lourde, illisible) ; vérifier l'état « en attente », les messages de refus, et l'absence de toute position géographique dans la vidéo publiée.

**Acceptance Scenarios** :

1. **Given** un défi vidéo en appel à participation, **When** un membre connecté dépose une vidéo de 60 secondes au plus, dans un format courant des téléphones et sous le poids maximal, **Then** sa participation est enregistrée « en attente de relecture ».
2. **Given** une vidéo de plus de 60 secondes, **When** le membre la dépose, **Then** elle est refusée avec sa durée et la durée maximale, et il est invité à la raccourcir.
3. **Given** une vidéo trop lourde, illisible, ou dont la durée ne peut pas être établie, **When** le membre la dépose, **Then** elle est refusée avec un message qui dit quoi corriger (filmer moins longtemps ou en définition plus basse, changer de format).
4. **Given** une vidéo qui porte la position où elle a été filmée, **When** elle est publiée, **Then** la vidéo accessible aux autres membres ne contient plus cette position.
5. **Given** le dépôt, **When** le membre choisit l'image d'aperçu, **Then** il peut la prendre à n'importe quel moment de sa vidéo ; s'il ne choisit rien, la première image est retenue.
6. **Given** une participation en attente ou refusée, **When** le membre la remplace ou la retire, **Then** les règles de la 014 s'appliquent : remplacement tant qu'elle n'est pas publiée, retrait à tout moment, plafond de participations par membre respecté.

---

### User Story 2 : Programmer et modérer un défi vidéo (Priority : P1)

Un administrateur programme le défi « Dansez le rythme de votre région » en choisissant le format vidéo ; tous les réglages de la 014 s'offrent à lui. Pendant l'appel, il regarde chaque vidéo déposée avant de l'accepter ou de la refuser.

**Why this priority** : la modération avant publication est validée par le client (H3). Pour une vidéo, elle suppose de pouvoir la regarder dans la file de modération, pas seulement d'en voir l'image d'aperçu.

**Independent Test** : créer un défi au format vidéo, y déposer des vidéos, les regarder et les modérer depuis le back-office ; vérifier qu'une vidéo refusée n'est jamais visible du public.

**Acceptance Scenarios** :

1. **Given** le formulaire de création d'un concours, **When** l'administrateur choisit le format vidéo, **Then** le concours se programme avec les mêmes réglages qu'une bataille de photos.
2. **Given** le format d'un concours, **When** l'appel à participation est ouvert, **Then** il ne se change plus : un concours ne mélange jamais photos et vidéos.
3. **Given** une vidéo en attente dans la file de modération, **When** l'administrateur l'ouvre, **Then** il la regarde en entier, avec le son, avant d'accepter ou de refuser (motif obligatoire).
4. **Given** la file de modération, **When** elle contient des photos et des vidéos de concours différents, **Then** chaque participation s'affiche selon son format (image ou lecteur vidéo).

---

### User Story 3 : Voter en regardant les deux vidéos (Priority : P1)

Le vote est ouvert. Un membre voit deux vidéos l'une à côté de l'autre (l'une sous l'autre au téléphone), sans auteur ni compteur. Il lance la première, puis la seconde ; lancer l'une met l'autre en pause. Une fois qu'il les a regardées, il choisit sa préférée, et la paire suivante arrive.

**Why this priority** : c'est ce qui rend le vote juste pour ce format. Un vote en une seconde, juste après l'affichage de la paire, ne peut pas avoir jugé deux vidéos : le seuil de la 014 (1 seconde) n'a pas de sens ici.

**Independent Test** : avec un défi vidéo en vote, voter en regardant les vidéos, puis voter sans les lancer ou trop tôt ; vérifier que seuls les premiers votes comptent, et que le votant n'apprend jamais qu'un vote n'a pas compté.

**Acceptance Scenarios** :

1. **Given** une paire de vidéos affichée, **When** le votant n'a lancé aucune des deux, **Then** il ne peut pas encore choisir, et l'écran lui dit de les regarder.
2. **Given** une paire affichée, **When** il lance une vidéo alors que l'autre est en lecture, **Then** l'autre se met en pause : deux sons ne se superposent jamais.
3. **Given** une paire affichée, **When** le votant choisit avant que le délai minimal de visionnage soit écoulé, **Then** son vote est enregistré mais ne compte pas, et rien ne le lui signale (règle de la 014 pour les voix écartées).
4. **Given** les autres règles du vote de la 014 (jamais sa propre participation, jamais deux fois la même paire, même paire après un rechargement, aucun auteur ni décompte), **When** le concours est au format vidéo, **Then** elles s'appliquent à l'identique.

---

### User Story 4 : Découvrir les vidéos et les résultats (Priority : P2)

Pendant le défi, n'importe qui feuillette la galerie : des images d'aperçu, une vidéo qui se lance quand on la touche. À la clôture, le podium et le classement s'affichent avec les auteurs révélés, et chaque vidéo se regarde à la demande.

**Why this priority** : c'est la vitrine du défi. Elle vient après le dépôt, la modération et le vote, sans lesquels il n'y a rien à montrer.

**Independent Test** : parcourir la galerie d'un défi en cours puis terminé, sur téléphone et sur ordinateur ; vérifier qu'aucune vidéo ne démarre seule avec le son et que la page reste fluide avec plusieurs dizaines de vidéos.

**Acceptance Scenarios** :

1. **Given** la galerie d'un défi vidéo, **When** la page s'ouvre, **Then** elle montre les images d'aperçu, et aucune vidéo ne se lance seule avec le son.
2. **Given** une vidéo de la galerie, **When** le visiteur la lance, **Then** elle se lit avec ses contrôles (lecture, pause, volume, plein écran), aussi au clavier.
3. **Given** un défi terminé, **When** les résultats s'affichent, **Then** le podium et le classement présentent les vidéos comme la 014 présente les photos : rang, part de duels gagnés, auteur révélé.
4. **Given** une page de défi avec plusieurs dizaines de vidéos, **When** elle s'ouvre sur un téléphone, **Then** seules les images d'aperçu sont chargées d'emblée ; une vidéo ne se télécharge que si on la lance.

### Edge Cases

- **Vidéo filmée à la verticale** : elle s'affiche en entier, sans être recadrée, dans la galerie comme dans le vote.
- **Vidéo sans son** (une danse sur un rythme absent) : elle est acceptée ; la durée est la seule contrainte.
- **Vidéo d'exactement 60 secondes** ou d'une fraction au-dessus (60,4 s) : une tolérance d'une seconde évite de refuser une vidéo que le téléphone affiche comme « 1:00 ».
- **Connexion lente au moment du vote** : la vidéo met du temps à démarrer ; le délai minimal de visionnage ne pénalise pas le votant qui attend, et il peut voter dès que les conditions sont remplies.
- **Vidéo qui ne se lit pas sur l'appareil du votant** : il peut signaler qu'elle ne se lit pas et passer à la paire suivante, sans que la paire compte ; l'administrateur voit ces signalements dans le suivi du vote.
- **Dépôt interrompu** (réseau coupé à mi-envoi) : rien n'est enregistré, le membre recommence ; aucune participation incomplète n'apparaît en modération.
- **Défi photo et défi vidéo en même temps** : ils sont indépendants ; un membre peut participer aux deux.

## Requirements *(mandatory)*

### Functional Requirements

**Format de concours**

- **FR-001** : Un concours est au format « photo » ou « vidéo », choisi à sa création. Le format ne change plus une fois l'appel à participation ouvert.
- **FR-002** : Tous les réglages, règles et écrans d'un concours de la 014 valent pour le format vidéo : appel, modération avant publication, vote à l'aveugle, résultats, récompenses, jury, signalement, suivi du vote, annulation sous le seuil.
- **FR-003** : Un défi vidéo apparaît partout où un concours apparaît (espace Activités, page des concours, rail de son module de rattachement, « Mes activités »), avec une mention de son format.

**Dépôt**

- **FR-004** : Un membre dépose une vidéo de 60 secondes au plus (tolérance d'une seconde), dans un format courant des téléphones, et de 100 Mo au plus.
- **FR-005** : La durée est établie par la plateforme à partir du fichier lui-même. Si elle ne peut pas l'être, la vidéo est refusée comme illisible.
- **FR-006** : Un refus nomme sa cause et ce qu'il faut corriger : durée constatée et durée maximale, poids constaté et poids maximal, ou format non reconnu.
- **FR-007** : La vidéo publiée ne contient aucune information de localisation (coordonnées de l'endroit où elle a été filmée), quelle que soit la façon dont le téléphone l'a enregistrée.
- **FR-008** : Chaque vidéo a une image d'aperçu, choisie par le membre à n'importe quel moment de sa vidéo ; à défaut, sa première image.
- **FR-009** : La légende reste facultative, comme pour les photos (200 signes).
- **FR-010** : Les règles de remplacement, de retrait et de plafond de participations de la 014 s'appliquent : le remplacement d'une vidéo en attente refait toutes les vérifications du dépôt.
- **FR-011** : Un dépôt interrompu n'enregistre rien.

**Modération**

- **FR-012** : Dans la file de modération, une vidéo se regarde en entier, avec le son, avant la décision ; l'image d'aperçu y figure aussi.
- **FR-013** : La file de modération présente photos et vidéos ensemble, chacune selon son format.

**Vote**

- **FR-014** : Une confrontation présente deux vidéos du même défi, sans auteur ni décompte, avec leur image d'aperçu tant qu'elles ne sont pas lancées.
- **FR-015** : Le votant ne peut choisir qu'après avoir lancé chacune des deux vidéos.
- **FR-016** : Lancer une vidéo met l'autre en pause.
- **FR-017** : Un vote ne compte que si un délai minimal s'est écoulé depuis la présentation de la paire : la durée de la plus courte des deux vidéos, plafonnée à 20 secondes. En dessous, le vote est enregistré mais écarté, sans que le votant le sache (motif « trop rapide » de la 014).
- **FR-018** : Le votant peut déclarer qu'une vidéo ne se lit pas : la paire est écartée sans vote et une autre lui est présentée ; ces déclarations sont visibles dans le suivi du vote.
- **FR-019** : Toutes les autres règles du vote de la 014 s'appliquent sans changement.

**Galerie et résultats**

- **FR-020** : La galerie et les résultats affichent les images d'aperçu ; une vidéo ne se télécharge et ne se lit que si on la lance.
- **FR-021** : Aucune vidéo ne démarre seule avec le son, nulle part sur la plateforme.
- **FR-022** : Une vidéo se lit avec des contrôles accessibles au clavier (lecture, pause, volume, plein écran), et s'affiche en entier, verticale ou horizontale, sans recadrage.
- **FR-023** : Le podium et le classement présentent les vidéos comme la 014 présente les photos.

### Key Entities

- **Concours** (existant, 014) : son format admet désormais « vidéo ».
- **Participation** (existante, 014) : pour une vidéo, porte en plus sa durée, son image d'aperçu et son poids ; la vidéo publiée est débarrassée de toute localisation.
- **Confrontation** (existante, 014) : peut être écartée par une déclaration « ne se lit pas », distincte d'un vote.
- **Déclaration de lecture impossible** : confrontation, votant, participation concernée, date ; visible dans le suivi du vote.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001** : Un membre dépose une vidéo d'une minute et choisit son image d'aperçu en moins de 3 minutes, hors temps d'envoi du fichier.
- **SC-002** : Sur un jeu de contrôle, 100 % des vidéos de plus de 61 secondes sont refusées, et 100 % des vidéos valides de 60 secondes ou moins sont acceptées.
- **SC-003** : Sur un jeu de contrôle de vidéos géolocalisées de téléphones courants, aucune vidéo publiée ne contient la position d'origine : 100 %.
- **SC-004** : Dans un défi en vote, aucun vote donné avant le délai minimal de visionnage n'est compté : 100 %.
- **SC-005** : Une page de défi de 50 vidéos s'ouvre sur téléphone en moins de 3 secondes et ne télécharge aucune vidéo avant qu'on en lance une.
- **SC-006** : Aucune page de la plateforme ne fait démarrer une vidéo avec le son sans action du visiteur.
- **SC-007** : Un administrateur modère une vidéo d'une minute (regarder, décider) en moins de 90 secondes.
- **SC-008** : Les points d'engagement et le statut des membres sont strictement identiques avant et après un défi vidéo, comme pour la 014.

## Clarifications

### Décisions reprises de la 014 (validées par le client le 2026-10-04)

- **Gagnant** → vote communautaire à l'aveugle par confrontations de paires, jury en option. Les J'aime ne désignent pas le gagnant.
- **Récompenses** → score de jeu et réputation, distinction « Lauréat » ; aucun point d'engagement ; pas de J'aime sur les participations.
- **Modération** → avant publication, signalement ensuite (au-delà de 10, la participation est suspendue).
- **Durée d'une vidéo** → 60 secondes au plus.

## Assumptions

- La feature 014 est livrée ou fusionnée avant celle-ci ; ses règles de concours ne sont pas modifiées.
- Le poids maximal de 100 Mo couvre une minute filmée en 1080p par un téléphone courant ; une vidéo en 4K dépasse ce poids et le message de refus invite à filmer en 1080p.
- Les formats acceptés sont ceux qu'enregistrent les téléphones courants (MP4 et MOV, ainsi que WebM) ; la plateforme ne convertit pas les vidéos.
- Le délai minimal de visionnage (FR-017) est mesuré par la plateforme, pas par l'appareil du votant ; il est réglable si l'usage montre qu'il est trop strict ou trop souple.
- La déclaration « ne se lit pas » ne compte pas comme un vote et ne pénalise ni le votant ni la vidéo ; plusieurs déclarations sur une même vidéo alertent l'administrateur, qui peut la vérifier.
- La relecture d'une vidéo par l'équipe prend plus de temps que celle d'une photo : le délai annoncé aux membres pour la publication est le même que pour les photos, à convenir avec l'équipe du client.

## Dépendances

- **Feature 014 — Jeux variés et concours communautaires** : cycle des concours, modération, vote à l'aveugle, classement, récompenses, jury, signalement, suivi du vote.
- **Dépôt de fichiers des membres** : stockage local de la plateforme, déjà employé par Vidafrica pour les vidéos et par la 014 pour les photos.
