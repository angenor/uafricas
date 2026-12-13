# Quickstart — 026 Quatre regards, un mot

## Prérequis

- Postgres local (`uafricas_postgres`), backend sur 8080, frontend sur 3000.
- Migration appliquée :

```bash
docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 < uafricas_backend/doc/bd/schemas/51_jeu_quatre_regards.sql
```

- Contenu de départ (copie des images puis SQL) :

```bash
uafricas_backend/doc/bd/seeds/018_jeu_quatre_regards.sh <conteneur du backend>
```

```bash
docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 < uafricas_backend/doc/bd/seeds/018_jeu_quatre_regards.sql
```

## Scénarios

1. **Idempotence du contenu** — rejouer le `.sh` et le `.sql` ; `SELECT count(*) FROM jeu.epreuve WHERE type_reponse = 'mot'` est inchangé (≈ 20), et `ls uploads/jeu/images | wc -l` aussi.
2. **Partie dédiée** — `/activites/regards` → « Jouer » : une partie de 10 épreuves `mot`. Dans l'onglet réseau, aucune réponse avant validation ne contient le mot (chercher « BANCO », « banco ») ; les URL d'image sont des UUID.
3. **Jeu** — composer le mot à la souris, au toucher, au clavier (lettres, Retour arrière, Entrée) ; « Valider » inactif tant qu'une case est vide ; correction avec mot, explication, 4 crédits, lien.
4. **Normalisation** — sur un mot accentué ou composé, la réponse en lettres nues est juste.
5. **Réponse forgée** — `POST …/repondre` avec une clé inconnue ou répétée → `400`, aucune ligne dans `jeu.reponse`.
6. **Indices** — acheter « lettre » ×2 puis « intrus », recharger la page : l'état revient ; un 3ᵉ « lettre » → `409` ; répondre juste : `score_gagne = base × (100 − 80) / 100`, et le solde d'engagement est inchangé (`engagement.mouvement_points` sans nouvelle ligne).
7. **Duel** — dans un duel différé contenant une épreuve `mot`, aucun bouton d'indice ; `POST …/indices` → `409`.
8. **Back-office** — créer une épreuve (4 photos déposées, crédits, mot) ; aperçu joueur ; publier sans la case « aucune photo ne montre le mot écrit » → refus ; avec → `jouable`. Modifier le mot → `a_revoir`, case décochée.
9. **Mobile** — 375 px : quatre photos, cases et réserve visibles sans défilement horizontal ; direction « Carnet de route ».
