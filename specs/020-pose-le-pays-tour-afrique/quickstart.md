# Quickstart : recette de la feature 020

## Prérequis

- Base locale avec les seeds `99`, `98`, `95` et `94` (CLAUDE.md, « Seeds locaux »), puis la migration :

```bash
docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 < uafricas_backend/doc/bd/schemas/44_jeu_tour_afrique.sql
```

- Backend relancé, frontend `pnpm dev`, connexion en `test-admin@test.com`.
- Contrats : [contracts/api.md](contracts/api.md). Modèle : [data-model.md](data-model.md).

## 0. Migration

1. Rejouer la migration une seconde fois : elle passe sans erreur (idempotence).
2. `SELECT count(DISTINCT pays_id) FROM jeu.voisinage;` donne 55. La garde de connexité n'a pas levé d'exception.

## A. Vivier et « Pose le pays » (US4, US1)

1. Admin → Activités → Dérivation : lancer `carte_nom` et `carte_drapeau`. Au plus une épreuve par pays et par forme ; une relance n'ajoute aucun doublon. En valider pour l'Afrique de l'Ouest.
2. Membre → `/activites/pose-le-pays` : choisir « Afrique de l'Ouest × drapeau ». Seuls les pays de la région sont cliquables, les autres sont grisés, et la carte est cadrée sur la région.
3. Cliquer le bon pays : il s'allume en vert et la question suivante s'enchaîne. Cliquer un mauvais pays : il s'affiche en rouge et le bon en vert.
4. Jouer au clavier par la liste : même délai, même correction (SC-005).
5. Finir la série : le récapitulatif montre la carte colorée, le score, le temps et « Nouveau record ».
6. Journal des gains : un gain par bonne réponse, aucun point d'engagement.
7. Rejouer la même combinaison : aucun gain sur les épreuves déjà jouées. Le record n'est remplacé que si le résultat est meilleur.
8. Combinaison à moins de 3 épreuves : grisée. Un `POST` forcé renvoie 409.

## B. Le Tour d'Afrique (US2)

1. Avec un compte dont le pays d'origine est le Sénégal, ouvrir `/activites/tour-afrique` : le Sénégal est ouvert, ses voisins sont voilés, et `jeu.tour` a une ligne.
2. Compte sans pays d'origine ni de résidence : le départ est `regles.pays_depart_tour_id`.
3. Jouer l'étape avec 5 bonnes réponses : 3 étoiles. La Gambie, le Mali, la Mauritanie, la Guinée, la Guinée-Bissau et le Cap-Vert s'ouvrent ou passent « bientôt ». La prime vaut 3 × `prime_etoile_tour`.
4. Rejouer avec 3 bonnes réponses : l'étape garde 3 étoiles, et aucune prime n'est versée.
5. Rendre un pays non prêt (passer ses épreuves en revue) : il devient « bientôt », et ses voisins restent atteignables à travers lui.
6. `POST /api/jeu/tour/etapes` sur un pays voilé : 409.
7. Recharger depuis un autre navigateur : le plateau est identique.
8. Après 10 pays réussis, le badge « Voyageur » apparaît sur `/mon-compte/engagement`, sans points.
9. Journée d'un pays programmée aujourd'hui sur un pays d'étape : les bonnes réponses neuves sont multipliées.

## C. Habillage (US3)

1. Une bonne réponse joue un son court, et le griot passe en « bravo ». Une erreur fait trembler la carte et met le griot en « oups ». Une série de 3 bonnes réponses le met en « serie ».
2. Couper le son, recharger : le son reste coupé. Onglet Réseau : aucun `.mp3` n'est chargé avant le premier clic.
3. Activer « Réduire les animations » (système) : aucune animation, et les couleurs et textes suffisent.
4. Écran de fin d'étape : les étoiles apparaissent une à une, avec « Rejouer » et « Étape suivante ».
5. Remplacer `public/images/jeu/griot/bravo.svg` par une autre image : elle s'affiche sans autre changement.
6. Les fichiers `LICENCES.md` couvrent chaque son et chaque image ajoutés.

## D. Couverture (US4)

1. `/admin/activites/couverture-tour` : 55 lignes, avec les décomptes par type et le statut « prêt » ou « bientôt ». Le résumé est cohérent avec le plateau.
2. Valider une épreuve sur un pays « bientôt » jusqu'à 5 : il passe « prêt », ici comme sur le plateau, sans autre action.

## Téléphone (SC-007)

En 375 px, désigner 10 pays d'Afrique de l'Ouest au doigt : la région est cadrée, et les micro-États passent par la liste.
