# Feature Specification: Quatre regards, un mot

**Feature Branch**: `026-quatre-regards-un-mot`

**Created**: 2026-12-03

**Status**: Draft

**Input**: User description: "Lot B de specs/analyse-immersion-activites.md : « Quatre regards, un mot ». Nouveau type d'épreuve du jeu : 4 photos réelles et créditées montrent un même mot (culture, sciences, langues africaines) ; le joueur compose le mot à partir d'une réserve de lettres (lettres du mot + intrus, stockées mélangées). Le mot n'est jamais envoyé au client avant la réponse ; comparaison normalisée côté serveur (accents, casse, tirets, espaces). Indice payant pris sur le score de l'épreuve (révéler une lettre ou retirer les intrus), jamais sur l'engagement. Crédits des 4 photos et explication (« pourquoi ces 4 images », traduction si mot en langue africaine) servis à la correction seulement, avec lien vers la ressource d'origine. Médias copiés sous uploads/jeu avec noms opaques et EXIF retirées. Saisie au back-office (4 emplacements, aperçu joueur, revue : aucune image ne montre le mot écrit). L'épreuve se joue partout où se joue une épreuve (partie, défis, duels, Tour) via evaluer et SERVABLE_SQL existants. Habillage selon DESIGN.md (direction Carnet de route). Premier contenu : une vingtaine d'épreuves tirées de la médiathèque libre (public/medias-jeu), seed idempotent et crédité. 0 point d'engagement."

## Contexte

Les épreuves actuelles posent une question et proposent des réponses (choix, carte, ordre, paires). « Quatre regards, un mot » renverse le geste : il n'y a pas de question écrite. Quatre photos réelles montrent chacune un aspect d'une même chose ; le joueur trouve ce qui les relie et l'écrit avec une réserve de lettres. Exemple : la grande mosquée de Djenné, la mosquée Djingareyber de Tombouctou, le minaret d'Agadez et les takienta du Koutammakou mènent à **BANCO**, la terre crue.

Le savoir passe par la correction : pourquoi ces quatre images, ce que le mot veut dire, d'où viennent les photos. C'est la mécanique de jeux de mots en images bien connus ; seuls la mécanique et le principe sont repris, ni nom ni habillage d'un jeu existant.

Maquette de référence : `specs/maquettes-activites/directions-visuelles.html`, direction A (écran 2). Habillage : `DESIGN.md`.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Trouver le mot derrière quatre photos (Priority: P1)

Pendant une partie, le joueur reçoit une épreuve « Quatre regards, un mot ». Il voit quatre photos en grille, une rangée de cases vides (une par lettre du mot) et une réserve de lettres en dessous. Il touche des lettres de la réserve : elles remplissent les cases dans l'ordre. Il touche une case remplie pour rendre sa lettre à la réserve. Quand toutes les cases sont remplies, il valide. La correction lui montre le mot, s'il a juste ou faux, l'explication des quatre images et le crédit de chaque photo.

**Why this priority**: c'est le jeu lui-même. Sans lui, rien d'autre n'a de sens ; avec lui seul, une partie peut déjà servir ces épreuves.

**Independent Test**: lancer une partie qui contient une épreuve de ce type, composer le bon mot puis un mauvais mot sur une seconde épreuve, vérifier les deux corrections, le score et que le mot n'apparaît dans aucune donnée reçue avant la validation.

**Acceptance Scenarios**:

1. **Given** une épreuve « Quatre regards, un mot » servie dans une partie, **When** l'écran s'affiche, **Then** le joueur voit quatre photos, autant de cases que de lettres du mot, et une réserve de lettres comprenant les lettres du mot et des lettres intruses, dans un ordre qui ne révèle pas le mot.
2. **Given** la réserve, **When** le joueur touche une lettre, **Then** elle remplit la première case vide et disparaît de la réserve ; **When** il touche une case remplie, **Then** la lettre retourne dans la réserve à sa place d'origine.
3. **Given** toutes les cases remplies, **When** le joueur valide, **Then** la réponse est jugée par le serveur et la correction montre le mot attendu, le verdict, l'explication et les crédits des quatre photos.
4. **Given** un mot attendu « Baobab », **When** le joueur compose « BAOBAB », **Then** la réponse est juste (la casse, les accents, les tirets et les espaces ne comptent pas).
5. **Given** le chronomètre de l'épreuve, **When** le temps s'écoule avant la validation, **Then** l'épreuve est comptée sans réponse comme toute autre épreuve, et la correction s'affiche.
6. **Given** un clavier physique, **When** le joueur tape une lettre présente dans la réserve, **Then** elle se place comme s'il l'avait touchée ; Retour arrière rend la dernière lettre ; Entrée valide quand les cases sont pleines.

---

### User Story 2 - Acheter un indice (Priority: P2)

Bloqué, le joueur peut acheter un indice : **révéler une lettre** (la prochaine lettre juste se place dans sa case et ne peut plus être retirée) ou **retirer les intrus** (les lettres qui n'appartiennent pas au mot quittent la réserve). Chaque indice a un coût affiché, retiré du score que l'épreuve peut rapporter.

**Why this priority**: les mots en langue africaine ou de sciences peuvent bloquer ; l'indice évite l'abandon. Le jeu reste jouable sans lui.

**Independent Test**: sur une épreuve, acheter « révéler une lettre » puis « retirer les intrus », répondre juste, vérifier que le score gagné est diminué exactement des coûts affichés et que les points d'engagement ne bougent pas.

**Acceptance Scenarios**:

1. **Given** une épreuve en cours, **When** le joueur demande « révéler une lettre », **Then** une lettre juste se place dans sa case, verrouillée, et le coût affiché est retiré du score maximum de l'épreuve.
2. **Given** une épreuve en cours, **When** le joueur demande « retirer les intrus », **Then** seules les lettres du mot restent dans la réserve, et ce coût est retiré du score maximum.
3. **Given** des indices achetés qui coûtent plus que le score de l'épreuve, **When** le joueur répond juste, **Then** il gagne 0 de score, jamais un score négatif.
4. **Given** un indice acheté, **When** le joueur recharge la page ou revient dans la partie, **Then** l'indice reste appliqué et son coût reste compté (pas de rachat gratuit, pas de double facturation).
5. **Given** n'importe quel indice, **When** il est acheté, **Then** aucun point d'engagement n'est retiré ni ajouté.

---

### User Story 3 - Créer une épreuve au back-office (Priority: P2)

Un administrateur crée une épreuve « Quatre regards, un mot » : il dépose ou choisit quatre photos, saisit pour chacune son crédit (auteur, licence, lien source), saisit le mot, l'explication, la langue et la traduction si le mot n'est pas en français, le pays ou la région liés, et le nombre de lettres intruses. Un aperçu lui montre l'écran tel que le joueur le verra. L'épreuve suit ensuite la revue habituelle avant d'être servie ; la revue lui demande de confirmer qu'aucune photo ne montre le mot écrit.

**Why this priority**: sans saisie, le contenu dépend d'un seed ; le back-office rend le jeu vivant. Le seed suffit pour la première mise en service.

**Independent Test**: créer une épreuve avec quatre photos, vérifier l'aperçu, la passer en revue, la retrouver servie dans une partie, et vérifier que les fichiers servis n'ont ni nom parlant ni métadonnées.

**Acceptance Scenarios**:

1. **Given** le formulaire, **When** l'administrateur enregistre avec moins de quatre photos, sans crédit pour l'une d'elles, ou sans mot, **Then** l'enregistrement est refusé avec un message qui dit quoi compléter.
2. **Given** des photos déposées, **When** l'épreuve est enregistrée, **Then** chaque photo est conservée sous un nom qui ne dit rien de son contenu et sans métadonnées (auteur, lieu, appareil).
3. **Given** une épreuve enregistrée, **When** l'administrateur ouvre l'aperçu, **Then** il voit les quatre photos, les cases et une réserve mélangée, comme le joueur.
4. **Given** la revue, **When** l'administrateur valide l'épreuve, **Then** il doit cocher « aucune photo ne montre le mot écrit » ; sans cette case, la validation est refusée.
5. **Given** un mot modifié après publication, **When** l'administrateur enregistre, **Then** la réserve de lettres est recalculée et l'épreuve repasse en revue.

---

### User Story 4 - Premier contenu sourcé (Priority: P3)

À la mise en service, une vingtaine d'épreuves existent déjà, construites à partir de la médiathèque libre de la plateforme : architecture, instruments, plats, tissus, paysages, sciences, mots de langues africaines. Chaque photo est créditée, chaque explication est rédigée.

**Why this priority**: un nouveau type d'épreuve sans contenu n'est jamais tiré. Mais le contenu peut suivre le code.

**Independent Test**: appliquer le contenu deux fois, vérifier qu'il n'y a pas de doublon, que les ~20 épreuves sont servables et que chaque photo porte un crédit complet.

**Acceptance Scenarios**:

1. **Given** une base vierge de ce contenu, **When** le contenu de départ est appliqué, **Then** environ 20 épreuves existent, publiées et revues, réparties sur au moins 4 thèmes.
2. **Given** le contenu déjà appliqué, **When** il est rejoué, **Then** aucune épreuve ni aucune photo n'est créée en double.
3. **Given** une épreuve de départ dont le mot est en langue africaine, **When** la correction s'affiche, **Then** elle montre la langue et la traduction française.

### Edge Cases

- **Lettre répétée** : un mot comme BAOBAB a deux B et deux A ; la réserve contient autant d'exemplaires que le mot en demande, et toucher l'un ou l'autre est équivalent.
- **Mot composé ou à espace** (« pain de singe », « Grand-Bassam ») : les cases ne montrent que les lettres ; espaces et tirets ne se saisissent pas et ne comptent pas.
- **Mot accentué** (« Éthiopie ») : la réserve présente des lettres sans accent ; « ETHIOPIE » est juste.
- **Mot trop long ou trop court** : le mot fait de 3 à 12 lettres ; au-delà, l'écran mobile ne tient plus, en deçà le jeu n'a pas d'intérêt.
- **Photo absente** (fichier supprimé, chargement en échec) : l'épreuve n'est plus servie tant qu'il ne lui reste pas quatre photos valides ; si l'échec survient en cours de partie, une case grisée remplace la photo et le jeu continue.
- **Réponse incomplète** : le bouton « Valider » reste inactif tant qu'une case est vide ; à l'écoulement du temps, l'épreuve est comptée sans réponse, comme les autres types.
- **Réponse forgée** : une réponse qui utilise une lettre absente de la réserve, la même lettre deux fois ou un nombre de lettres différent du mot est refusée comme mal formée, sans être enregistrée, comme pour les autres types.
- **Duel ou défi** : les deux joueurs reçoivent exactement la même réserve dans le même ordre, pour que l'épreuve soit équitable. En duel, les indices ne sont pas proposés : le duel se gagne au nombre de bonnes réponses, un indice y serait gratuit.
- **Indice « révéler une lettre » quand une seule lettre manque** : la lettre se place, les cases sont pleines, le joueur doit encore valider.
- **Mode de lecture d'écran** : chaque photo a un texte alternatif qui la décrit sans donner le mot ; les lettres de la réserve et les cases sont annoncées.

## Requirements *(mandatory)*

### Functional Requirements

**Jouer**

- **FR-001**: Le système DOIT proposer un type d'épreuve « Quatre regards, un mot » composé de quatre photos, d'un mot attendu, d'une réserve de lettres et d'une explication.
- **FR-002**: Le mot attendu NE DOIT JAMAIS être transmis au joueur avant sa réponse ou l'écoulement du temps, ni en clair, ni dans un nom de fichier, ni dans un texte alternatif, ni dans un crédit.
- **FR-003**: La réserve DOIT contenir toutes les lettres du mot (répétitions comprises) et un nombre fixé de lettres intruses, conservées dans un ordre mélangé ; elle est la même pour tous les joueurs d'une même épreuve.
- **FR-004**: Le jugement DOIT être fait par le serveur, en ignorant casse, accents, espaces, tirets et apostrophes.
- **FR-005**: Le joueur DOIT pouvoir placer et retirer des lettres au toucher, à la souris et au clavier ; « Valider » n'est actif que lorsque toutes les cases sont remplies.
- **FR-006**: L'épreuve DOIT se jouer partout où une épreuve est servie (partie, défis, duels, étapes du Tour d'Afrique), avec le même chronomètre, la même correction et le même calcul de score que les autres types, et un temps de réponse majoré comme les épreuves d'ordre et de paires.
- **FR-007**: L'épreuve NE DOIT PAS être servie au Grand Quiz ni au Vrai ou fake (formats réservés aux questions à choix).
- **FR-023**: Une entrée dédiée « Quatre regards, un mot » DOIT permettre de lancer une partie composée de ces seules épreuves, depuis la page des activités.

**Indices**

- **FR-008**: Hors duel, le joueur DOIT pouvoir acheter, par épreuve, l’indice « révéler une lettre » jusqu’à 2 fois et l’indice « retirer les intrus » une fois.
- **FR-009**: Le coût de chaque indice DOIT être affiché avant l'achat et retiré du score que l'épreuve peut rapporter, sans jamais rendre ce score négatif ni toucher aux points d'engagement.
- **FR-010**: Les indices achetés DOIVENT être enregistrés côté serveur : ils survivent à un rechargement, ne sont jamais facturés deux fois et sont pris en compte au jugement.
- **FR-011**: Une lettre révélée par indice NE DOIT PAS pouvoir être retirée de sa case.

**Correction**

- **FR-012**: La correction DOIT montrer le mot attendu, le verdict, l'explication (« pourquoi ces quatre images »), et, si le mot n'est pas en français, sa langue et sa traduction.
- **FR-013**: Les crédits des quatre photos (auteur, licence, lien vers la source) et le lien vers la ressource d'origine sur la plateforme (fiche pays, leçon de langue, etc.) DOIVENT n'être servis qu'à la correction.

**Contenu et médias**

- **FR-014**: Chaque photo DOIT être conservée par la plateforme (jamais servie depuis un site tiers), sous un nom opaque, sans métadonnées, et refusée si elle n'est pas une image valide.
- **FR-015**: Une épreuve NE DOIT être servie que si ses quatre photos sont présentes, créditées et valides, et si elle a été revue.
- **FR-016**: Le mot DOIT compter de 3 à 12 lettres après normalisation ; la réserve compte au plus 16 lettres.

**Back-office**

- **FR-017**: Un administrateur DOIT pouvoir créer, modifier, prévisualiser et retirer une épreuve de ce type, avec saisie du crédit de chaque photo, du mot, de l'explication, de la langue et de la traduction, du pays ou de la région liés, du thème et du nombre d'intrus.
- **FR-018**: La validation en revue DOIT exiger la confirmation explicite qu'aucune photo ne montre le mot écrit.
- **FR-019**: Modifier le mot ou les photos d'une épreuve publiée DOIT recalculer la réserve et renvoyer l'épreuve en revue.

**Contenu de départ et règles transverses**

- **FR-020**: Un contenu de départ d'environ 20 épreuves, sur au moins 4 thèmes et au moins 3 mots en langue africaine, DOIT être fourni, rejouable sans doublon et entièrement crédité.
- **FR-021**: L'épreuve NE DOIT créditer aucun point d'engagement ; seul le score de jeu est concerné.
- **FR-022**: L'écran de jeu DOIT suivre la direction « Carnet de route » de `DESIGN.md` et rester utilisable sur un écran de 375 px de large sans défilement horizontal.

### Key Entities

- **Épreuve « Quatre regards, un mot »** : une épreuve du jeu, avec son mot attendu (jamais servi avant la réponse), sa réserve de lettres mélangée, son nombre d'intrus, son explication, sa langue et sa traduction éventuelles, son thème, son pays ou sa région, son lien vers une ressource de la plateforme, son état de revue.
- **Photo d'épreuve** : une des quatre images d'une épreuve, avec sa position (1 à 4), son fichier conservé sous nom opaque, son texte alternatif neutre, son crédit (auteur, licence, lien source).
- **Indice acheté** : pour un joueur et une épreuve dans une partie, le type d'indice, le nombre d'achats et le coût retenu ; il s'applique au jugement et au score.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Dans 100 % des échanges observés avant la validation, aucune donnée reçue par le navigateur ne contient le mot attendu, ni sous forme lisible ni sous forme de nom de fichier.
- **SC-002**: Un joueur compose et valide un mot de 6 lettres en moins de 30 secondes sur téléphone, sans aide, une fois la réponse trouvée.
- **SC-003**: Au moins 20 épreuves sont jouables dès la mise en service, et chacune de leurs 80 photos affiche un crédit complet à la correction.
- **SC-004**: Rejouer le contenu de départ ne crée aucun doublon (même nombre d'épreuves et de photos avant et après).
- **SC-005**: Sur 50 réponses justes avec indices, le score gagné est toujours égal au score de l'épreuve moins les coûts affichés, jamais négatif, et le solde d'engagement des joueurs reste inchangé.
- **SC-006**: Un administrateur crée une épreuve complète (photos, crédits, mot, explication) et l'envoie en revue en moins de 5 minutes.

## Assumptions

- **Coûts des indices** : « révéler une lettre » coûte 25 % du score de l’épreuve, « retirer les intrus » 30 %, arrondi au point le plus proche (les scores de base valent 1 à 3) ; ajustables au paramétrage du jeu.
- **Intrus** : 4 lettres intruses par défaut, tirées parmi les lettres fréquentes en français, sans compléter un autre mot évident ; réglable de 2 à 6 par épreuve.
- **Temps** : même majoration que les épreuves d'ordre et de paires ; aucun chronomètre propre.
- **Langue des lettres** : alphabet latin sans accents (A–Z). Les mots en langue africaine s'écrivent dans leur transcription latine usuelle ; les caractères hors A–Z (ɛ, ɔ, ŋ) sont exclus du premier contenu.
- **Revue** : le circuit de revue existant des épreuves (`/admin/activites/revue`) est réutilisé, avec la case de confirmation en plus.
- **Médiathèque** : le contenu de départ ne puise que dans des photos déjà sous licence libre et déjà créditées dans la médiathèque de la plateforme ; les photos manquantes sont ajoutées avec le même circuit (catalogue + licences).
- **Nom** : « Quatre regards, un mot ». Aucune reprise du nom, des visuels ou des niveaux d'un jeu commercial existant.
- **Hors périmètre** : génération automatique d'épreuves à partir des fiches pays (pourra venir comme une nouvelle forme de dérivation), classement propre à ce jeu au-delà de ce que donne un module.
