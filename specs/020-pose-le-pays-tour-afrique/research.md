# Research: « Pose le pays » et « Le Tour d'Afrique »

Chaque décision s'appuie sur le moteur existant (`services/jeu.rs`) : `SERVABLE_SQL`, `serie_variee_sql`, `composer_serie`, `presenter_suivante`, `repondre`, `inscrire_reponse`, `terminer`, `crediter`, `apres_fin_de_partie`.

## R1. Une série « Pose le pays » et une étape du Tour SONT des parties

**Decision** : deux cadres nouveaux sur `jeu.partie`, `pose` et `etape`. Ils empruntent tout le chemin existant : présentation, horloge serveur, `evaluer`, correction, clôture, multiplicateur de la Journée d'un pays. `repondre` termine déjà la partie sur `epreuve_ids.len()`, si bien qu'une série de 7 ou de 5 épreuves ne demande aucun changement.

- `pose` : `module_code = 'afripulse'`, colonnes nouvelles `zone` et `indice`.
- `etape` : `module_code = NULL` (comme un défi multi-modules), `pays_id` = le pays de l'étape.

**Rationale** : la règle « la bonne réponse ne part jamais avant la réponse » est déjà tenue. Un second moteur serait un second endroit où la casser.

**Alternatives considered** : une table `serie_pose` dédiée, écartée parce qu'elle dupliquerait l'horloge et la correction. Le cadre `libre` avec un filtre, écarté parce qu'il ne peut ni rejouer ni porter une zone.

**Conséquence** : une partie `pose` ou `etape` ne clôt pas la partie libre en cours, et inversement. Elle clôt seulement une partie ouverte de **son** cadre, avec le même motif anti-triche que `creer_partie`.

## R2. Le score ne se gagne qu'une fois par épreuve

**Decision** : dans les cadres `pose` et `etape`, une bonne réponse crédite le score habituel (avec le multiplicateur de la journée) **seulement si le membre n'avait jamais répondu à cette épreuve**, dans aucun cadre. La clé d'idempotence est `decouverte:{uid}:{epreuve_id}`. Le tirage met les épreuves neuves en tête (`priorite` de `serie_variee_sql` = « déjà répondue »), mais rejouer reste possible.

**Rationale** : « Pose le pays » se rejoue pour battre son record, et une étape se rejoue pour gagner une étoile. Sans cette règle, rejouer la même série de 10 drapeaux ferait monter le Championship sans fin. La partie libre exclut déjà toute épreuve répondue, quel que soit le cadre : les deux chemins ne se recouvrent donc pas.

**Écart avec la spec** : la US2 n° 6 et la FR-014 disaient « le score de jeu habituel » à chaque rejeu. Elles sont amendées en « à une épreuve encore jamais jouée ».

## R3. Étoiles : des proportions, pas des comptes

**Decision** : `etoiles = 3 si bonnes = n ; 2 si bonnes ≥ 0,8·n ; 1 si bonnes ≥ 0,6·n ; 0 sinon`, où `n` compte les épreuves de l'étape **sans** issue `injouable`. Sur 5 épreuves, cela donne bien 5, 4 et 3 bonnes réponses, et une épreuve neutralisée garde les mêmes proportions (cas limite de la spec).

Les étoiles se calculent dans `terminer`, pour une partie `etape`, sous le même verrou que la partie. Elles mettent à jour `jeu.etape_tour` seulement si elles dépassent la note en place (`GREATEST`).

**Prime d'étoile** : pour chaque k de 1 à `etoiles`, `crediter(prime_etoile_tour, 'tour', …, "tour:{uid}:{pays}:{k}")`. Atteindre 3 étoiles après 1 ne verse que les primes 2 et 3. `jeu.regles` gagne `prime_etoile_tour` (défaut 5) et `ck_gain_origine` s'élargit à `tour`.

## R4. Le plateau se calcule à la lecture

**Decision** : on ne stocke que le **départ** (`jeu.tour`) et les **étapes réussies ou tentées** (`jeu.etape_tour`). L'état de chaque pays se déduit à chaque lecture :

1. `pret` : le pays a au moins 5 épreuves servables. C'est un `GROUP BY e.pays_id` sur `SERVABLE_SQL`, une seule requête pour les 55 pays.
2. `ouvert` : un parcours en largeur (en Rust, 55 nœuds) part du départ et de chaque pays réussi. Il ouvre leurs voisins, et **traverse** tout pays non prêt (FR-011) en ouvrant ses voisins à son tour.
3. État affiché : `reussi` (étoiles ≥ 1), sinon `bientot` (non prêt), sinon `ouvert`, sinon `voile`.

**Rationale** : aucune tâche de fond. Un pays qui devient prêt après l'ajout d'épreuves change d'état tout seul, sans recalcul ni migration de données.

Le lancement d'une étape refait ce calcul côté serveur : une étape voilée ou non prête est refusée en 409.

## R5. Départ

**Decision** : à la première lecture du Tour, `INSERT INTO jeu.tour … ON CONFLICT DO NOTHING` avec `COALESCE(pays_origine_id, pays_residence_id)` s'il est africain, sinon `regles.pays_depart_tour_id`. Ce dernier est un paramètre nouveau, sans valeur par défaut au schéma : la migration le renseigne avec le Sénégal, modifiable depuis le paramétrage du jeu. Le départ est figé ensuite. Un départ non prêt est traversé comme tout pays non prêt (R4), si bien que ses voisins sont ouverts d'emblée.

## R6. Voisinage : une table de référence semée par la migration

**Decision** : `jeu.voisinage (pays_id, voisin_id)`, symétrique (chaque paire insérée dans les deux sens), semée par codes ISO2 résolus sur `shared.pays.code_iso2`. On ne met aucun UUID en dur, conformément à la convention des seeds.

- **Frontières terrestres** : celles de Natural Earth (domaine public), la référence géographique déjà implicite de la carte. Le Sahara occidental (EH) et le Soudan du Sud (SS) sont inclus, puisqu'ils figurent sur la carte du jeu.
- **Îles**, rattachements choisis : Cap-Vert ↔ Sénégal, Mauritanie · São Tomé-et-Principe ↔ Gabon, Guinée équatoriale · Madagascar ↔ Mozambique, Comores, Maurice, Seychelles · Comores ↔ Mozambique, Tanzanie · Maurice ↔ Madagascar · Seychelles ↔ Kenya, Madagascar.
- La migration se termine par une vérification bloquante : chacun des 55 codes de la carte a au moins un voisin, et le graphe est connexe (le parcours depuis un pays atteint les 55). Sinon, `RAISE EXCEPTION`.

**Alternatives considered** : les voisins calculés par géométrie, écartés parce qu'il n'y a pas de PostGIS et que les îles resteraient isolées. Un fichier JSON côté front, écarté parce que le serveur doit refuser une étape voilée.

## R7. Zones et indices de « Pose le pays »

- **Zones** : `afrique`, `nord`, `ouest`, `centre`, `est`, `australe`. La correspondance pays → région existe déjà en Rust (`models::fiche_pays::region_depuis_code`, 55 codes) : la liste des ISO2 de la zone est calculée en Rust puis passée à SQL (`LOWER(p.code_iso2) = ANY($n)`). Aucune nouvelle source de vérité.
- **Indices** : chacun correspond à une forme de dérivation.
  - `nom` → `carte_nom`, nouvelle forme : « Où se trouve le Burkina Faso ? »
  - `capitale` → `carte_capitale`, qui existe déjà
  - `drapeau` → `carte_drapeau`, nouvelle forme : média image = `fiche_pays.image_drapeau_url`, comme la forme `drapeau` à choix multiple
- **Taille** : `min(10, servables de la zone × indice)`. En dessous de 3, la combinaison est indisponible (409), et la page la grise.
- **Pas deux fois le même pays** : chaque forme `carte_*` a une source par fiche pays, et `serie_variee_sql` ne prend qu'une épreuve par source avant toute deuxième.

## R8. Record

**Decision** : `jeu.record_pose (utilisateur_id, zone, indice)` en clé primaire, avec `bonnes`, `total`, `temps_ms` et `atteint_at`. Il est mis à jour dans `terminer` pour une partie `pose` **terminée** (une partie close ne compte pas) si `(bonnes DESC, temps_ms ASC)` est meilleur. La réponse de fin indique `nouveau_record`.

## R9. Distinctions du Tour

**Decision** : la règle `jeu_tour_pays_reussi` (0 point, réputation 0) est attribuée après le COMMIT par `apres_fin_de_partie`, à la **première** réussite d'un pays (clé `tour:reussi:{uid}:{pays}`). Trois badges `actions_comptees` l'accompagnent : `jeu_tour_10` (« Voyageur », 10), `jeu_tour_27` (« Grand voyageur », 27) et `jeu_tour_complet` (« Griot du continent », 55). Le moteur de badges existant fait le reste.

## R10. Carte : étendre `CarteAfriqueValeurs` plutôt que la copier

**Decision** : on ajoute trois props facultatives, sans changer le comportement par défaut. C'est la règle que le composant énonce lui-même : il est « généralisé plutôt que recopié ».

- `cadrage?: string` : la viewBox d'une région (pour zoomer « Afrique de l'Ouest »). Les cadrages des 5 régions sont calculés une fois depuis les chemins et rangés dans `utils/carteAfrique.ts`.
- `estCliquable?: (iso) => boolean` : remplace le seuil « valeur > 0 » quand il est fourni (pays hors zone, pays voilés).
- `classePays?: (iso) => string` : classes d'état (`pays-juste`, `pays-faux`, `pays-ouvert`, `pays-voile`) qui portent les animations CSS.

Les étoiles et les cadenas du plateau sont une couche SVG superposée dans un composant `jeu/PlateauTour.vue`. Ils sont positionnés au centre de chaque pays, calculé par `getBBox()` au montage.

## R11. Habillage : sons, mouvement, mascotte

- **Sons** : 5 sons CC0 de Kenney (« Interface Sounds » ou « Digital Audio »), en `.mp3` mono de moins de 30 Ko, rangés dans `public/sons/jeu/` (`juste`, `faux`, `serie`, `etoile`, `fin`). Le composable `useSonsJeu` les charge **à la première interaction** (aucun octet avant que le joueur ait cliqué) et garde la préférence en `localStorage` (`jeu:son`). Ce n'est pas une donnée de compte, donc aucune route.
- **Mouvement** : toutes les animations passent par la variante Tailwind `motion-safe:`. Sous `prefers-reduced-motion`, elles n'existent pas et l'information reste portée par la couleur et le texte.
- **Mascotte** : le composant `jeu/Griot.vue` prend une prop `humeur` (`accueil`, `bravo`, `oups`, `serie` ou `fin`) et une phrase. Chaque humeur est **une image distincte** `public/images/jeu/griot/{humeur}.svg`, si bien que l'illustration définitive les remplacera fichier par fichier, sans toucher au code (décision du porteur). Premier jeu : un griot simple en formes plates, aux couleurs de la charte (chocolat, vert), dessiné en SVG dans le dépôt. Les éléments éventuellement repris de ressources CC0 sont listés.
- **Traçabilité des licences** (FR-020) : un fichier `public/images/jeu/LICENCES.md` et un fichier `public/sons/jeu/LICENCES.md` donnent, pour chaque fichier, sa source, son auteur et sa licence.
- **Phrase d'apprentissage** : c'est l'`explication` de l'épreuve, qui existe déjà. Le griot la dit à la correction, sans qu'aucun contenu nouveau soit à rédiger.

## R12. Visiteurs

**Decision** : comme pour toute partie aujourd'hui (`garde_joueur`), jouer demande un compte. Un visiteur voit les pages, la carte et un bouton « Se connecter pour jouer ». L'hypothèse de la spec (« essayer sans compte ») est retirée : elle demandait une partie anonyme, donc une horloge et une correction sans membre. C'est un second moteur pour un gain marginal (Principe V).
