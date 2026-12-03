# Quickstart — vérifier les visites guidées (023)

## Prérequis (local)

- Conteneurs `uafricas_postgres` (port 5433) et `uafricas_rust` (backend 8080) démarrés, frontend sur 3000 (voir la mémoire « Environnement local »).
- Migrations jusqu'à 46 appliquées, puis :

```bash
docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 < uafricas_backend/doc/bd/schemas/47_jeu_visites.sql
```

```bash
uafricas_backend/doc/bd/seeds/015_jeu_visites_depart.sh uafricas_rust
```

```bash
docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 < uafricas_backend/doc/bd/seeds/015_jeu_visites_depart.sql
```

- Backend recompilé et relancé ; comptes `test-admin@test.com` et `martialdjezou@gmail.com` (mot de passe des comptes de test locaux).

## Scénarios

| # | Action | Attendu | Couvre |
|---|---|---|---|
| 1 | Déconnecté, ouvrir `/activites/visites` | Carte avec 6 pays colorés, 6 visites listées ; « Commencer » demande la connexion | US2, FR-016, SC-008 |
| 2 | Filtrer par pays « Mali » | Seules Djenné et Tombouctou restent | US2 |
| 3 | Ouvrir la fiche du site Lalibela dans Opportunité Afrique | Bouton « Visiter » vers la visite | FR-023 |
| 4 | Connecté, commencer « Lalibela » | Plein écran, introduction du griot, arrêt 1 avec ses missions | US1-1, FR-017 |
| 5 | Ouvrir les outils réseau, lire la réponse de `POST …/tentatives` | Aucun `u`/`v` ni `libelle` pour les points `a_trouver`, aucun crédit avant résolution | FR-007, SC-003, R7 |
| 6 | Viser à côté, puis sur le détail | « Cherchez encore », puis repère + explication | US1-2 |
| 7 | Viser 10 fois à côté | Indice renforcé après 5, « Passer » après 10, visée suivante refusée | FR-008 |
| 8 | Ouvrir le quiz avant d'avoir traité les points (appel direct à `…/quiz`) | 409 | R3 |
| 9 | Répondre au quiz | Correction habituelle (horloge serveur, explication, crédit de la photo) | FR-009 |
| 10 | Quitter à l'arrêt 2, rouvrir la visite | Reprise à l'arrêt 2 | US1-6, FR-011 |
| 11 | Finir la visite | Étoiles, gain 50 + 20 × étoiles, tampon, crédits de tous les arrêts, lien vers la fiche | US1-4, FR-012, FR-013 |
| 12 | Envoyer deux fois `…/terminer` en parallèle (curl) | Un seul crédit par clé dans `jeu.gain` | SC-005 |
| 13 | Refaire la visite avec moins d'étoiles | Gain 0 ; avec plus : seulement les étoiles nouvelles | US1-5 |
| 14 | `/mon-compte/activites` → carnet | 1 tampon, date, meilleure note | US4, FR-022 |
| 15 | Mode explorateur de la visite terminée | Tous les points visibles, aucun minuteur, aucune requête d'écriture | FR-021 |
| 16 | Visite du Cap sur téléphone (outils réseau en « Slow 3G ») | Premier arrêt visible < 8 s ; « Activer le mouvement » demande la permission | SC-002, FR-019 |
| 17 | Faire une visite au clavier seul | Orienter, viser, répondre, franchir sans souris | FR-020, SC-007 |
| 18 | Admin : créer une visite de 3 arrêts, téléverser un panorama 3000 × 2000 | Refus « deux fois plus large que haut » | US3-3 |
| 19 | Admin : téléverser un vrai panorama, placer 2 points en cliquant, lier une épreuve, publier sans crédit | Refus listant l'arrêt sans crédit ; publication après ajout | US3-1, FR-027 |
| 20 | Vérifier le fichier servi | Nom opaque, 4096 px max, aucune métadonnée EXIF/GPS | FR-025 |
| 21 | `SELECT … FROM audit…` après ces actions | Une ligne par création, publication, modification | FR-028 |
| 22 | `SELECT … FROM engagement.mouvement_points` pour le membre | Aucun point d'engagement gagné par la visite ; badge « Visiteur » attribué | FR-014 |

## Production

1. Appliquer `47_jeu_visites.sql` (additive) avant le déploiement : `./deploy.sh migrate uafricas_backend/doc/bd/schemas/47_jeu_visites.sql`.
2. Pousser, puis `./deploy.sh update`.
3. Sur le VPS (`/opt/uafricas`) : `uafricas_backend/doc/bd/seeds/015_jeu_visites_depart.sh uafricas_backend`.
4. `./deploy.sh migrate uafricas_backend/doc/bd/seeds/015_jeu_visites_depart.sql`.
