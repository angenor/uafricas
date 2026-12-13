# Feature Specification: Ligues entre amis, notifications du jeu, tournois en vidéo

**Feature Branch**: `024-ligues-amis-notifications` · **Created**: 2026-12-03 · **Status**: Draft

**Input**: Lot 8 de la gamification : les reports des lots 2 à 4.

## Décisions du porteur du projet (2026-12-03)

- **Ligues entre amis : les deux formes.** D'office, un classement de la semaine entre le membre et ses amis. En plus, des ligues privées nommées, rejointes par un code.
- **Notifications : cloche ET e-mail.** Pour écrire à un membre qui ne revient pas, il faut une **tournée périodique côté serveur**. C'est la première exception à la règle « aucune tâche de fond » du jeu, acceptée en connaissance de cause. Tout le reste du jeu reste résolu à la lecture.
- **Tournois en vidéo** : l'interdiction « vidéo ⇒ vote à l'aveugle » est levée.

Décisions héritées : H2 (aucun point d'engagement), la bonne réponse ne part jamais avant la réponse, une voix ne compte que si elle respecte l'anti-fraude du concours.

## User Stories

### US1 — Classement des amis (P1)

Sur la page de sa ligue, le membre voit un second classement : lui et ses amis, triés sur le score de jeu gagné pendant la semaine en cours, puis la semaine précédente. Il n'y a ni montée ni descente.

1. Un membre sans ami voit une invitation à en ajouter, avec un lien vers l'annuaire.
2. Les amis bloqués d'un côté ou de l'autre n'apparaissent pas.

### US2 — Ligues privées (P1)

Le membre crée une ligue (« La famille »). Un code de 6 caractères la rejoint, partagé par lien. La ligue a son classement de la semaine, celui de la semaine précédente, et ses vainqueurs passés.

1. Au plus 50 membres par ligue et 10 ligues par membre.
2. Le créateur peut renommer, régénérer le code ou supprimer la ligue ; un membre peut la quitter.
3. Un code faux ou une ligue pleine est refusé clairement.

### US3 — Notifications de fin de semaine (P1)

Le membre reçoit, dans la cloche et par e-mail :

- **le résultat de sa ligue** quand la semaine se termine (montée, maintien ou descente, avec son rang) ;
- **sa série d'activité en danger** : une série d'au moins 3 jours, rien joué aujourd'hui, aucun gel en réserve, à partir de 17 h UTC ;
- **son tournoi** : sa photo ou sa vidéo entre en match (avec le tour), puis gagne ou est éliminée.

Chaque notification part **une seule fois** (journal à clé unique), même si la tournée tourne plusieurs fois ou sur plusieurs instances. Chaque e-mail porte un lien de **désabonnement** des e-mails du jeu, sans connexion. Le membre peut aussi les couper et les rétablir depuis son espace. Les notifications de la cloche restent.

### US4 — Tournois en vidéo (P2)

Un défi vidéo peut choisir le mode tournoi. Chaque match montre les deux vidéos. Une voix ne compte que si le votant a vu le match depuis au moins `min(durée la plus courte, 20 s)`, mesuré par le serveur depuis sa première ouverture du match. Sinon, elle est enregistrée sans compter, comme au vote à l'aveugle.

## Requirements

- **FR-001** : Le classement des amis compte le score de jeu non annulé de la semaine UTC, comme les ligues.
- **FR-002** : Le code d'une ligue privée a 6 caractères, sans caractères ambigus (pas de 0, O, 1, I), et il est unique.
- **FR-003** : La tournée tourne toutes les 15 minutes par défaut (`JEU_TOURNEE_MINUTES`, 0 la désactive). Elle peut aussi être lancée par un administrateur.
- **FR-004** : Une notification est journalisée avant tout envoi. Un échec d'e-mail est noté dans le journal, sans nouvelle tentative automatique.
- **FR-005** : Aucun e-mail ne part vers un compte non vérifié, suspendu, ou désabonné des e-mails du jeu.
- **FR-006** : La tournée fige le résultat de ligue comme le fait le placement de la semaine suivante. Les deux chemins donnent le même résultat.
- **FR-007** : Les auteurs d'une participation ne sont jamais révélés dans une notification à un tiers.

## Hors périmètre

Notifications poussées sur mobile, résumé hebdomadaire général, ligues privées entre non-amis par recherche de nom.
