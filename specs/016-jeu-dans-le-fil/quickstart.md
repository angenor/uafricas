# Recette locale : le jeu entre dans le fil (016)

## Prérequis

- Conteneurs `uafricas_postgres` et `uafricas_rust` démarrés (voir la mémoire projet « environnement local ») ; backend sur 8080, frontend `corepack pnpm dev` sur 3000.
- Seeds locaux 99, 98, 95 appliqués : comptes de test, fiches Afripulse avec recettes et sites illustrés, factchecks tranchés.
- Épreuves FactCheck dérivées et acceptées (`/admin/activites/revue`), dont au moins 3 de forme `vrai_ou_faux`.
- Migration appliquée :

  ```bash
  docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 < uafricas_backend/doc/bd/schemas/40_jeu_fil.sql
  ```

  À rejouer une seconde fois pour vérifier qu'elle est idempotente (aucune erreur).

## Scénarios

### 1. Créer et publier une bataille (US3)

1. Avec `test-admin`, ouvrir `/admin/activites/batailles`, puis créer « Plats d'Afrique » avec une manche de 6 h.
2. Ajouter 3 photos de recettes par le sélecteur, puis 1 photo déposée (un JPEG avec coordonnées GPS).
   - **Attendu** : la photo déposée et sa vignette n'ont plus d'EXIF (`exiftool` ou `identify -verbose` ne montre ni GPS ni appareil) ; la vignette pèse moins de 80 Ko.
3. Publier avec une seule photo dans une autre bataille.
   - **Attendu** : 409.
4. Publier « Plats d'Afrique ».
   - **Attendu** : une manche n° 1 s'ouvre à la lecture suivante, opposant les rangs 1 et 2.

### 2. Voter depuis le fil (US1, US6)

1. Visiteur non connecté sur `/`.
   - **Attendu** : la carte « Qui l'emporte ? » apparaît après la 2ᵉ publication. On y voit le nombre de voix, mais aucun pourcentage.
2. Taper une photo.
   - **Attendu** : redirection vers `/login?redirect=…#carte-jeu-…`. Après connexion avec le 2ᵉ compte de test, retour sur la carte, sans vote automatique.
3. Taper une photo.
   - **Attendu** : pourcentages, nombre de voix et pays majoritaire affichés ; un second tap ne change rien.
4. Envoyer 5 fois de suite la même requête de vote :

   ```bash
   for i in 1 2 3 4 5; do curl -s -X POST localhost:8080/api/jeu/batailles/$B/voter -H "Authorization: Bearer $T" -H 'Content-Type: application/json' -d "{\"manche_id\":\"$M\",\"photo_id\":\"$P\"}" & done; wait
   ```

   - **Attendu** : une seule ligne dans `jeu.voix_bataille` pour ce membre et cette manche (SC-004).
5. Filtre « Activités » du fil.
   - **Attendu** : seules les cartes de jeu s'affichent. Filtre « Codimoi » : aucune carte de jeu.

### 3. Roi de la colline (US2)

1. Forcer l'échéance de la manche :

   ```sql
   UPDATE jeu.manche_bataille SET echeance_at = NOW() - interval '1 minute' WHERE close_at IS NULL;
   ```

2. Recharger le fil.
   - **Attendu** : la manche n° 1 est close (une seule fois, même si deux onglets rechargent en même temps). Le gagnant affronte la photo de rang 3 et sa `serie` vaut 1. Une carte « résultat de manche » est disponible.
3. Égalité : manche à 1 voix partout, puis échéance.
   - **Attendu** : le tenant reste, sans victoire ajoutée.
4. Épuiser la file.
   - **Attendu** : bataille `terminee`, `champion_id` posé, carte « fin de bataille » dans le fil.
5. Ajouter une photo.
   - **Attendu** : la bataille repasse `publiee` et la photo affronte le champion.
6. `/activites/batailles/{id}`.
   - **Attendu** : classement par cote Elo, historique des manches.

### 4. Anti-fraude (FR-010, SC-005)

1. Inscrire un compte APRÈS l'ouverture de la manche, l'activer, puis voter.
   - **Attendu** : `comptee = FALSE`. Le score affiché et les cotes Elo sont inchangés. Le votant voit un écran identique à celui des autres.

### 5. Retrait et source dépubliée (FR-014)

1. Suspendre la recette du tenant (`suspendu = TRUE`), puis recharger le fil.
   - **Attendu** : manche `annulee`, le challenger devient tenant sans victoire.

### 6. Vrai ou fake ? (US4)

1. Membre connecté : répondre à la carte.
   - **Attendu** : bonne réponse, explication, part de la communauté, lien vers la vérification. Une ligne `jeu.partie` de cadre `fil` et une ligne `jeu.reponse`. Si la réponse est bonne : un `jeu.gain` (clé `reponse:{id}`) et aucun mouvement dans `engagement.mouvement_points` (FR-028).
2. Rejouer la même réponse.
   - **Attendu** : 409 avec la même correction, sans nouveau gain.
3. Lancer une partie FactCheck.
   - **Attendu** : l'épreuve déjà répondue n'est jamais servie.

### 7. Résultats (US5)

1. Terminer un duel entre les deux comptes de test (amis dans le seed 95).
   - **Attendu** : carte « duel » dans le fil de chacun ; aucune carte pour `test-admin` s'il n'est pas leur ami, ni pour un visiteur.
2. Concours dont les résultats sont publiés.
   - **Attendu** : carte « podium », visible par tous.

### 8. Robustesse et poids (FR-026, SC-006)

1. Arrêter le backend jeu, c'est-à-dire faire répondre 500 à `/api/jeu/fil` (renommer temporairement la route).
   - **Attendu** : le fil s'affiche sans carte de jeu.
2. Outils de développement, onglet Réseau : comparer le poids du fil avec et sans cartes de jeu.
   - **Attendu** : moins de 30 % d'écart.
