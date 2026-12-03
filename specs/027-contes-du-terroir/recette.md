# Recette : Contes du terroir (027)

**Date** : 2026-12-03 · **Branche** : `027-contes-du-terroir` · **Environnement** : local (worktree, backend `uafricas_rust_027` sur 8091, frontend de dev du worktree sur 3001, base `uafricas_postgres` partagée).

**Outils** :
- trois scripts d'API, gardés hors du dépôt (dossier de travail de la session) et décrits plus bas ;
- le navigateur intégré, en bureau et en 375 px ;
- l'audit `africans-interface`.

Comptes de test locaux : `test-admin@test.com` (auteur, administrateur) et `martialdjezou@gmail.com` (membre).

## Résultat d'ensemble

| Lot | Vérifications | Échecs |
|---|---|---|
| Parcours membre par l'API (`recette_conte.py`) | 33 au premier passage, 27 au second (lecture déjà entamée) | 0 |
| Back-office par l'API (`recette_admin_contes.py`) | 39, rejoué deux fois | 0 |
| Compléments : indices, « passer », relecture mieux notée (`recette_conte_complements.py`) | 8 | 0 |
| Auteur ≠ relecteur, sans `CONTE_AUTO_RELECTURE` | 1 | 0 |
| Audit des clichés d'interface (pages et composants des contes, « Mes activités ») | 0 écart | — |

## Scénarios du quickstart

| # | Scénario | Résultat | Comment |
|---|---|---|---|
| 1 | Rejouer la migration 52 | OK | Deux passages sans erreur ni doublon. Corrigé à la recette : la 52 réécrivait `ck_partie_cadre` et `ck_gain_origine` avec une liste fermée, ce qui effaçait le cadre `decouverte` de la 53 à chaque rejeu ; elle ajoute désormais `conte` à la liste en place |
| 2 | Rejouer le seed de contenu | OK | `020_jeu_contes.sql` appliqué deux fois : 3 contes, 6 scènes et une relecture chacun, 19 personnages, aucun doublon. Après dérivation, revue et publication, le rejeu laisse les 3 contes publiés et servables (empreinte inchangée). `90_conte_essai.sql` se rejoue aussi sans doublon |
| 3 | Liste, carte, filtres | OK | Carte colorée (Ghana), cartes de conte, filtres région et pays. Le filtre par langue n'apparaît qu'à partir de deux langues : une seule en local |
| 4 | Veillée sans compte | OK | Navigateur et API : scènes entières, aucun détail caché, aucune ligne écrite |
| 5 | Provenance avant de commencer | OK | Navigateur |
| 6 | Commencer, formule d'ouverture | OK | Navigateur |
| 7 | Défilement, effet de profondeur, animations réduites | En partie | Défilement à la souris et au clavier, couches à 0,5× et 1,3× mesurées. Le mode « animations réduites » n'a pas été activé dans le navigateur de test. Corrigé à la recette : le défilement natif aux flèches ne se déclenchait pas, il est désormais géré par la scène (flèches, début, fin) |
| 8 | Fiche d'un personnage | OK | Souris et clavier |
| 9 | Aucun secret dans les échanges | OK | API : ni `vraie`, ni fragment `apres_pari`, ni position, ni tolérance avant le geste |
| 10 | Pari renvoyé | OK | La même révélation avec `deja_fait: true`, le premier choix conservé |
| 11 | Le récit est le même pour tous | OK par construction | Les fragments ne dépendent d'aucun pari (`composer_scene`). Pas de comparaison automatique entre deux comptes |
| 12 | 5 puis 10 essais manqués | OK | Indice renforcé à 5 essais, position toujours cachée ; « passer » à 10, position révélée |
| 13 | Visée juste | OK | API |
| 14 | Reprise | OK | Navigateur, bureau et 375 px |
| 15 | Voix et sous-titres | Non couvert | Le conte d'essai n'a pas de voix, et le conteneur local n'a pas ffmpeg pour en téléverser une. Le chemin de nettoyage (`services/audio.rs`) n'a donc pas été exécuté |
| 16 | Voix qui ne se charge pas | Non couvert | Même raison |
| 17 | Quiz et bilan | OK (API) | Quiz par les routes ordinaires des parties ; l'écran de bilan n'a été vu qu'en fin de veillée (morale, variantes) |
| 18 | Deux « terminer » simultanés | OK | Une seule prime de complétion dans `jeu.gain` |
| 19 | Relire en faisant mieux | OK | 0 → 3 étoiles : 45 points (3 × 15), aucune prime de complétion ; troisième lecture identique : 0 |
| 20 | Engagement | OK | 0 point, badge « Auditeur de la veillée » |
| 21 | Carnet et variantes | OK | Navigateur : carnet dans « Mes activités », mention « retiré à la demande de la source » ; carte des variantes en fin de veillée |
| 22 | Clavier et lecteur d'écran | En partie | Clavier : ordre de tabulation logique, focus sur le titre à chaque scène, fiche ouverte et fermée au clavier avec retour du focus, pari aux touches A–D et Entrée. Corrigé à la recette : Échap fermait la fiche ET ouvrait « Quitter le conte ? » (la modale partagée ne consommait pas l'Échap). **VoiceOver non testé** |
| 23 | 3G | OK par calcul | Le navigateur intégré ne bride pas le réseau. Mesuré : environ 6 Ko par scène d'essai (2 Ko compressés), soit moins de 2 s en « Slow 3G ». Le budget prévu de 450 Ko par scène aurait demandé environ 9 s : il est abaissé à **200 Ko** (alerte de l'éditeur, R6). Le premier affichage n'est pas mesurable sur le serveur de dev (scripts non optimisés) |
| 24 | Signalement | OK | 409 au second signalement, file d'administration, aucun retrait automatique |
| 25 | Soumission incomplète | OK | Manques nommés, dont le consentement d'une collecte orale |
| 26 | Licence non commerciale, faux MP3 | OK | Tous deux refusés ; SVG refusé aussi |
| 27 | Métadonnées retirées | OK | Fond JPEG sans EXIF, couche en WebP avec transparence |
| 28 | Placement et soumission | OK | API ; éditeur vu au navigateur (pari, personnages, zone de tolérance) |
| 29 | File de relecture sans permission | OK | 403 |
| 30 | Renvoi puis approbation | OK | Journal de deux décisions, codes d'audit présents |
| 31 | Auteur qui approuve son conte | OK | 403 sans `CONTE_AUTO_RELECTURE` |
| 32 | Publier sans quiz | OK | 409 avec le décompte, puis publication après dérivation et revue |
| 33 | Modifier un conte publié | OK | Renvoyé en relecture et retiré de la liste publique |
| 34 | Modifier une fiche de personnage | En partie | Aucun conte renvoyé en relecture. Le renvoi en revue des questions « personnage ↔ trait » n'a pas été provoqué (nom et trait inchangés) |
| 35 | Retrait « source » | OK | Voix supprimée du disque, adresses effacées, mention dans le carnet |
| 36 | Primes réglables | OK | Après fusion de la 024 : `prime_conte` et `prime_etoile_conte` lues et écrites par `/api/admin/jeu/regles` (40/12 relus en base, 1001 refusé en 400, autres colonnes inchangées), groupe « Contes du terroir » visible sur `/admin/activites/regles` |

## Corrigé après la recette

- **Questions des contes tirées hors des contes** (vu le 2026-12-03 sur le dossier principal : « Quiz par thème : Contes du terroir », « Quelle leçon le conte « Unanana… » transmet-il ? » sans l'avoir lu). Les épreuves du module `contes` passaient par `SERVABLE_SQL`, donc par les parties par thème, les défis, les duels, le Grand Quiz et le Vrai ou fake. Elles sont désormais réservées au quiz de fin de conte (`SERVABLE_CONTE_SQL`, sur le modèle du Pays mystère). Vérifié (`contes_reserves.py`) : module absent de `GET /api/jeu/modules`, partie par thème refusée (409), quiz de fin de conte toujours composé de 4 questions, aucun défi existant ne contient de question de conte.

## Non vérifié, à reprendre

- Voix (scénarios 15 et 16) : à jouer dans un environnement où ffmpeg est présent.
- VoiceOver (scénario 22).
- Mode « animations réduites » (scénario 7).
- Premier affichage en 3G sur une construction de production. Elle échoue aujourd'hui sur la branche de base, pour des imports cassés des Événements et de Vidafrica, sans rapport avec les contes ; le correctif est sur `fix/collision-use-evenements`.

## Données de recette laissées en base locale

- Les 3 contes du seed 020, publiés, avec 4 épreuves dérivées et revues chacun (module « contes »).
- Le conte d'essai « Anansi » (seed 90), retiré, avec ses épreuves saisies et dérivées.
- Deux contes de recette « Kalulu et le puits », retirés par la source.
- Des personnages de recette (Kalulu, Njovu, Kamba, en deux exemplaires).
- Des lectures des deux comptes de test.

La permission `conte.relire`, accordée au rôle `admin` le temps des tests, a été retirée.
