# Recette locale : ligues, tournois et Bataille des alliances (017)

## Prérequis

- Environnement local du Lot 1 : conteneurs, backend sur 8080, frontend sur 3000, seeds 95 à 99.
- Migration :

  ```bash
  docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 < uafricas_backend/doc/bd/schemas/41_jeu_ligues_tournois_alliances.sql
  ```

  À jouer deux fois (idempotence).
- **Comptes jetables** `votantN@recette.test` : inscrits par l'API, puis activés en SQL. L'ancienneté se règle avec `created_at`.

## 1. Ligues (US1)

1. Faire gagner du score à 12 comptes cette semaine : parties jouées, ou `jeu.gain` inséré par `crediter`.
   - **Attendu** : une seule ligue Baobab de 12 membres, classée par score.
   - **Zones** : 3 en montée (12 / 4), 2 en descente (12 / 6).
2. Décaler tous les gains et places d'une semaine en arrière (`UPDATE … - INTERVAL '7 days'`), puis faire gagner à nouveau.
   - **Attendu** : les 3 premiers de l'ancienne ligue sont en Niger, les 2 derniers restent en Baobab (plancher), les autres en Baobab ; `resultat` est figé sur les places de la semaine précédente.
3. Un membre absent pendant 2 semaines pleines revient.
   - **Attendu** : il descend de 2 divisions, bornées.
4. `GET /api/jeu/moi/tableau`.
   - **Attendu** : ligue, rang, zone, fin de semaine, résultat de la semaine précédente.

## 2. Séries (US2)

1. Simuler les jours en modifiant `dernier_jour_activite`, puis appeler une activité (un vote de bataille, par exemple).

   | Situation | Attendu |
   |---|---|
   | J − 1 | +1 |
   | Série de 6, puis J − 1 | 7 et un gel |
   | 2 gels, J − 3 (2 jours manqués) | les 2 gels consommés, la série continue |
   | 0 gel, J − 2 | série à 1 |

2. Faire une activité de chaque type (partie, défi, vote de bataille, Vrai ou fake, vote de concours, vote de match, réplique, vote de joute).
   - **Attendu** : chacune compte pour la journée.

## 3. Titres (US3)

- `GET /api/jeu/modules/afripulse/titres` après des parties de 3 comptes : l'un avec un gros score sur un seul jour, l'autre assidu sur 5 jours simulés.
  - **Attendu** : le premier est Champion, le second Légende locale.

## 4. Tournoi (US4, US5)

1. Créer un concours tournoi à 8 places. Déposer et faire accepter 6 photos, puis passer `vote_debut` dans le passé.
   - **Attendu** : pas de qualification. Tableau de 8 places : les 2 meilleures têtes de série exemptées, 2 matchs réels au premier tour, la phase vaut `tableau`.
2. Voter avec plusieurs comptes, dont un compte récent (voix non comptée) et l'auteur d'une photo du match (403). Envoyer 5 votes simultanés (une seule voix).
3. Faire échoir chaque tour (`UPDATE jeu.match_tournoi SET echeance_at = NOW() - INTERVAL '1 minute' …`) et recharger la page du concours.
   - **Attendu** : un seul tour suivant créé, même avec deux lectures simultanées. En cas d'égalité, la meilleure tête de série passe.
4. Après la finale.
   - **Attendu** : `resultat_concours` = vainqueur 1, finaliste 2, demi-finalistes 3 ; primes et distinction « Lauréat » versées ; carte de podium dans le fil.
5. Concours à 8 places avec 12 photos.
   - **Attendu** : qualification par le vote à l'aveugle, puis les 8 premières dans le tableau.
6. Fil pendant un tour.
   - **Attendu** : au plus 2 cartes `match_tournoi`, d'abord les matchs non votés.

## 5. Page Activités (US6)

- Connecté, puis visiteur, sur ordinateur puis sur téléphone (375 px).
  - **Attendu** : ordre « En ce moment », batailles et joutes, défis, modules ; rail avec ligue, série et concours ; aucun débordement horizontal.

## 6. Bataille des alliances (US7)

1. Créer l'alliance « Sérères et Peuls », puis une joute de 3 manches de 12 h, et la publier.
2. Compte A : réplique au camp `a`, manche 1. Tenter ensuite le camp `b`.
   - **Attendu** : 409.
3. Compte B : réplique au camp `b`.
   - **Attendu** : avant modération, invisible pour A ; après acceptation, visible.
4. Voter :
   - pour sa propre réplique : refusé (403) ;
   - 5 votes simultanés : une seule voix ;
   - compte récent : voix non comptée.
5. Faire échoir la manche 1.
   - **Attendu** : réplique gagnante désignée, manche 2 ouverte. Rejet d'une réplique : l'auteur voit le motif et peut en soumettre une autre.
6. Après la 3ᵉ manche.
   - **Attendu** : camp vainqueur ou nul ; carte de résultat dans le fil.
7. Verser la réplique gagnante dans Codimoi.
   - **Attendu** : publication Codimoi au nom de l'auteur ; un second versement est refusé (409).
8. 11 signalements sur une réplique.
   - **Attendu** : `suspendue`.
9. Semaine suivante.
   - **Attendu** : « Griot de la semaine » dans `GET /api/jeu/moi/tableau` et sur la page Activités.
