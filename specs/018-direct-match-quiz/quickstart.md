# Recette locale : le direct (018)

Prérequis : l'environnement des lots précédents, la migration 42 jouée deux fois, et les comptes jetables `votantN@recette.test`.

## Match en direct

1. Créer et publier un match qui commence dans 1 minute, pour 3 minutes, avec un sprint de 60 s.
   - **Attendu** : phase `a_venir`, carte dans le fil avec compte à rebours, vote refusé (409).
2. Avancer le début : `UPDATE jeu.match_direct SET debut_at = NOW() - INTERVAL '10 seconds'`.
   - **Attendu** : phase `en_cours`.
   - 3 comptes votent : `points_a`/`points_b` à jour.
   - 5 votes simultanés d'un même compte : une seule voix.
   - Un compte récent : voix non comptée.
3. Placer le match dans son sprint, en décalant le début pour qu'il reste moins de 60 s.
   - **Attendu** : phase `sprint`, une voix vaut 2.
4. Dépasser la fin.
   - **Attendu** : phase `termine`, vainqueur fixé une seule fois, carte de résultat dans le fil.

## Grand Quiz

1. Créer un quiz de 5 questions (8 s plus 3 s de pause) sur FactCheck et Afripulse, puis le publier.
   - **Attendu** : 5 épreuves tirées, refus s'il n'y en a pas assez.
2. Inscrire 4 comptes, avancer le début, puis dérouler en décalant `debut_at` question par question :
   - A répond juste partout ;
   - B répond faux à la question 2 ;
   - C ne répond pas à la question 1 ;
   - D répond juste puis s'arrête.
3. **Attendus** :
   - aucune bonne réponse dans l'état en phase `question` ;
   - révélation en phase `revelation` ;
   - éliminations : B à 2, C à 1, D à la question où il a arrêté ;
   - réponse hors délai refusée ;
   - à la fin : A vainqueur, classement des pays, `jeu.gain` pour chaque bonne réponse, aucun mouvement d'engagement en points.

## Vidéo

1. Créer un match au format `createurs` avec deux comptes.
2. `GET /jeton` :
   - créateur : `peut_publier: true` ;
   - autre membre : `false` ;
   - hors de la fenêtre : 409.
3. Dans la page, vérifier les deux tuiles vidéo, puis la bascule « score seul ».
