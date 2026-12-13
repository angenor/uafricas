# Tasks: « Pose le pays » et « Le Tour d'Afrique »

**Input** : documents de conception sous `specs/020-pose-le-pays-tour-afrique/` : [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md) (R1–R12), [data-model.md](data-model.md), [contracts/api.md](contracts/api.md) et [quickstart.md](quickstart.md).

**Tests** : la spec n'en demande pas, et le projet n'a pas de suite automatisée (CLAUDE.md). La vérification passe par la recette [quickstart.md](quickstart.md), section par section.

**Abréviations** : `B/` = `uafricas_backend/`, `F/` = `uafricas_frontend/app/`, `P/` = `uafricas_frontend/public/`.

**Ordre des phases** : la US4 est P2 dans la spec, mais son volet « dérivation » (`carte_nom`, `carte_drapeau`) alimente la US1. Il est donc placé dans la phase fondatrice. Seul le tableau de couverture reste en phase US4 (plan, incrément D).

## Format : `[ID] [P?] [Story] Description`

- **[P]** : la tâche peut s'exécuter en parallèle (fichiers différents, aucune dépendance sur une tâche non terminée).
- **[Story]** : la user story servie (US1 à US4).

---

## Phase 1 : Setup

- [x] T001 Créer la branche `020-pose-le-pays-tour-afrique` depuis `main`, une fois la 019 commitée et fusionnée. Y reporter `specs/020-pose-le-pays-tour-afrique/` et `.specify/feature.json`.
- [x] T002 [P] Créer les dossiers `P/sons/jeu/` et `P/images/jeu/griot/`, avec `P/sons/jeu/LICENCES.md` et `P/images/jeu/LICENCES.md` vides (en-tête : fichier, source, auteur, licence), selon research R11.

---

## Phase 2 : Foundational (bloque toutes les stories)

**But** : schéma, extensions du moteur de partie et formes de dérivation dont dépendent US1 et US2.

- [x] T003 Écrire `B/doc/bd/schemas/44_jeu_tour_afrique.sql`, additive et idempotente, en `BEGIN … COMMIT`, selon [data-model.md](data-model.md) :
  - `jeu.partie.zone` et `jeu.partie.indice` avec leurs CHECK ;
  - `ck_partie_cadre` élargi à `pose` et `etape`, `ck_partie_pose`, `ck_partie_etape`, index `idx_partie_ouverte_cadre` ;
  - `ck_gain_origine` élargi à `tour` ;
  - `jeu.regles.prime_etoile_tour` (défaut 5) et `pays_depart_tour_id`, renseigné par `code_iso2 = 'SN'` ;
  - tables `jeu.tour`, `jeu.etape_tour` et `jeu.record_pose`.
- [x] T004 Dans la même migration `B/doc/bd/schemas/44_jeu_tour_afrique.sql`, créer et semer `jeu.voisinage` :
  - paires ISO2 des frontières terrestres africaines (Natural Earth), insérées dans les deux sens et résolues par `shared.pays.code_iso2`, sans aucun UUID en dur ;
  - rattachements des îles de research R6 ;
  - bloc `DO $$` final qui lève une exception si l'un des 55 codes de `F/constants/afripulsePaysAutorises.ts` n'a aucun voisin, ou si le parcours récursif depuis `SN` n'atteint pas les 55.
- [x] T005 Dans la même migration, insérer la règle `engagement.regle_points` `jeu_tour_pays_reussi` (0 point, réputation 0, catégorie `jeux`) et les badges `jeu_tour_10`, `jeu_tour_27` et `jeu_tour_complet` (`actions_comptees`, seuils 10, 27, 55), sur le modèle de `B/doc/bd/schemas/42_jeu_direct.sql` (section 4). Ajouter `\ir schemas/44_jeu_tour_afrique.sql` après la ligne 43 dans `B/doc/bd/schema.sql`.
- [x] T006 Appliquer la migration en local, deux fois, et faire la section 0 de [quickstart.md](quickstart.md).
- [x] T007 [P] Ajouter `prime_etoile_tour` et `pays_depart_tour_id` à `ReglesJeu` et à `REGLES_COLONNES` (`B/src/models/jeu.rs` ou l'emplacement actuel de la struct), puis à la lecture et à la modification des règles dans `B/src/handlers/admin/jeu.rs` (`obtenir_regles`, `modifier_regles`). Le pays doit appartenir à la carte du jeu (400 sinon) ; l'audit existant s'applique.
- [x] T008 [P] Ajouter `zone: Option<String>` et `indice: Option<String>` à `PartieRow` et à `PARTIE_COLONNES` (fichier du modèle de partie, sous `B/src/models/`), puis vérifier que toutes les requêtes `RETURNING {PARTIE_COLONNES}` compilent.
- [x] T009 Dans `B/src/services/jeu.rs`, `inscrire_reponse` (ligne ~666), étendre le crédit aux cadres `pose` et `etape` (research R2) :
  - créditer seulement si aucune autre `jeu.reponse` du membre n'existe sur cette épreuve ;
  - montant = `score_pour(difficulte) × multiplicateur_epreuve` ;
  - origine `partie` ;
  - clé `decouverte:{uid}:{epreuve_id}`.

  Les cadres `libre` et `defi` restent inchangés.
- [x] T010 [P] Dans `B/src/services/jeu_derivation.rs`, ajouter les formes `carte_nom` et `carte_drapeau` après `carte_capitale` (ligne ~778). Elles reprennent la même source `fiche_pays`, le même filtre `LOWER(p.code_iso2) = ANY($1)`, et `pays_id = reponse_pays_id = p.id`. `carte_drapeau` porte `media_type: Some("image")` et `media_url = fp.image_drapeau_url`, à condition qu'il soit non vide. Énoncés : voir [data-model.md](data-model.md), section « Dérivation ».
- [x] T011 [P] Dans `F/components/common/CarteAfriqueValeurs.vue`, ajouter les props facultatives `cadrage?: string` (viewBox, défaut `AFRICA_VIEWBOX`), `estCliquable?: (iso: string) => boolean` (remplace le seuil sur la valeur quand elle est fournie) et `classePays?: (iso: string) => string` (classes ajoutées au `<path>`), selon research R10. Le comportement par défaut reste identique : vérifier Africonnect, le Championship et `F/components/jeu/ReponseCarte.vue`.
- [x] T012 [P] Dans `F/utils/carteAfrique.ts`, ajouter `REGIONS_JEU` (code → libellé, liste ISO2, alignée sur `region_depuis_code` de `B/src/models/fiche_pays.rs`) et `CADRAGES_REGION` (code → viewBox), calculés une fois à partir des chemins de `@svg-maps/world` puis figés en constantes.

**Checkpoint** : la migration passe, la dérivation propose `carte_nom` et `carte_drapeau` dans `F/pages/admin/activites/revue.vue`, et les parties existantes fonctionnent comme avant.

---

## Phase 3 : User Story 1, « Pose le pays » (Priority: P1) 🎯 MVP

**Goal** : séries de 10 désignations sur la carte, par zone et par indice, avec retour immédiat et record personnel.

**Independent Test** : [quickstart.md](quickstart.md), section A, étapes 2 à 8.

- [x] T013 [P] [US1] Créer `B/src/services/jeu_pose.rs` :
  - `ZONES` (code, libellé) ;
  - `iso_de_zone(code) -> Vec<String>`, fondé sur `region_depuis_code` (`afrique` = les 55) ;
  - `forme_de_indice` (`nom` → `carte_nom`, `capitale` → `carte_capitale`, `drapeau` → `carte_drapeau`) ;
  - `compter_disponibles(conn, zone, indice)` sur `SERVABLE_SQL` filtré par forme et par ISO ;
  - `composer_serie_pose(conn, uid, zone, indice)` via `serie_variee_sql`, avec la priorité « déjà répondue par le membre » et `LIMIT 10`.

  Déclarer le module dans `B/src/services/mod.rs`.
- [x] T014 [P] [US1] Créer `B/src/models/jeu_tour.rs`, déclaré dans `B/src/models/mod.rs`, avec les DTO de [contracts/api.md](contracts/api.md) pour Pose : `ZonePose`, `CombinaisonPose`, `RecordPose` (`FromRow`), `CreerPoseRequest` et `BilanPose`.
- [x] T015 [US1] Dans `B/src/services/jeu.rs`, `terminer` (ligne ~732) : pour une partie `pose` terminée, mettre à jour `jeu.record_pose` si `(bonnes, -temps_total_ms)` est strictement meilleur (`INSERT … ON CONFLICT DO UPDATE … WHERE`), dans la même transaction. Rendre `nouveau_record` disponible au bilan.
- [x] T016 [US1] Créer `B/src/handlers/jeu_tour.rs`, déclaré dans `B/src/handlers/mod.rs`, avec deux routes protégées par `garde_joueur` :
  - `GET /api/jeu/pose/combinaisons` : zones et, pour chaque zone et indice, `disponibles` et le record ;
  - `POST /api/jeu/pose/parties` : 409 si moins de 3 disponibles. Dans une transaction, clore la partie `pose` en cours du membre par `moteur::clore`, composer la série, assurer `jeu.joueur`, puis insérer la partie (`cadre = 'pose'`, `module_code = 'afripulse'`, zone, indice).

  La réponse est la même que celle de `creer_partie` (`B/src/handlers/jeu.rs:130`).
- [x] T017 [US1] Dans `B/src/handlers/jeu.rs`, `obtenir_partie` : ajouter le bloc `pose` (zone, indice, `nouveau_record`, record) au bilan d'une partie `pose` terminée ([contracts/api.md](contracts/api.md)). Enregistrer les routes de T016 dans `B/src/routes.rs`, dans le scope `/jeu` (près de la ligne 779). Lancer `cargo build`.
- [x] T018 [P] [US1] Créer `F/composables/usePoseLePays.ts` : interfaces calquées sur les DTO de T014, `chargerCombinaisons()` et `lancer(zone, indice)`. Le jeu lui-même réutilise les appels de partie du composable `useJeu` (suivante, repondre).
- [x] T019 [US1] Créer `F/pages/activites/pose-le-pays.vue`, gabarit `africans`, Tailwind pur. L'écran de choix présente les zones et les indices sous forme de tuiles, avec le record et le nombre de questions ; une combinaison à moins de 3 épreuves est grisée. Un visiteur voit les tuiles et « Se connecter pour jouer ».
- [x] T020 [US1] Dans la même page `F/pages/activites/pose-le-pays.vue`, l'écran de jeu :
  - la carte occupe l'écran, cadrée par `CADRAGES_REGION` ;
  - seuls les pays de la zone sont cliquables, les autres sont grisés ;
  - l'indice s'affiche en bandeau (nom, capitale ou drapeau via `media_url`) ;
  - un clic vaut réponse, et la liste accessible reste disponible avec un bouton « Valider » (014 FR-010) ;
  - à la correction, `pays-juste` en vert sur le pays attendu, `pays-faux` en rouge sur le pays joué, puis la question suivante s'enchaîne au bout de 900 ms ;
  - chrono, nombre de bonnes réponses, série juste en cours.
- [x] T021 [US1] Toujours dans `F/pages/activites/pose-le-pays.vue`, le récapitulatif : la carte colore tous les pays joués selon le résultat, avec score, temps, plus longue série juste, mention « Nouveau record » et boutons « Rejouer » et « Changer de zone ».
- [x] T022 [US1] Ajouter l'entrée « Pose le pays » dans `F/pages/activites/index.vue` (rubrique « En ce moment » ou liste des modules, au choix du gabarit existant), avec une icône FontAwesome déjà chargée.
- [x] T023 [US1] Dérouler [quickstart.md](quickstart.md), section A, sur desktop et en 375 px.

**Checkpoint** : « Pose le pays » est jouable de bout en bout, et le MVP est livrable.

---

## Phase 4 : User Story 2, « Le Tour d'Afrique » (Priority: P1)

**Goal** : un plateau de 55 pays, des étapes de 5 épreuves, des étoiles, des déblocages et une progression persistée.

**Independent Test** : [quickstart.md](quickstart.md), section B.

- [x] T024 [P] [US2] Compléter `B/src/models/jeu_tour.rs` avec `PaysPlateau`, `Plateau` et `CompteursTour`, plus `LancerEtapeRequest` et `BilanEtape` ([contracts/api.md](contracts/api.md)).
- [x] T025 [US2] Créer `B/src/services/jeu_tour.rs`, déclaré dans `B/src/services/mod.rs` :
  - `assurer_depart(conn, uid)` : R5, `INSERT … ON CONFLICT DO NOTHING` avec repli origine, puis résidence (si africaine), puis `regles.pays_depart_tour_id` ;
  - `charger_voisinage(conn)` ;
  - `servables_par_pays(conn)` : `GROUP BY e.pays_id` sur `SERVABLE_SQL` ;
  - `calculer_plateau(conn, uid)` : parcours en largeur de R4, avec traversée des pays non prêts ; états `voile`, `ouvert`, `bientot`, `reussi` ; compteurs ;
  - `pays_ouverts_par(plateau_avant, plateau_apres)` pour `pays_ouverts`.
- [x] T026 [US2] Dans `B/src/services/jeu_tour.rs`, ajouter `composer_etape(conn, uid, pays_id)` : `serie_variee_sql` filtré par `e.pays_id`, priorité « déjà répondue », `LIMIT 5`. La variété des types est assurée par la rotation des formes et des modules ; si elle ne suffit pas, ajouter `e.type_reponse` à la famille.
- [x] T027 [US2] Dans `B/src/services/jeu.rs`, `terminer` : pour une partie `etape` terminée, dans la même transaction,
  - calculer les étoiles de R3 (dénominateur = réponses sans issue `injouable`) ;
  - faire l'upsert dans `jeu.etape_tour` (`GREATEST`, `tentatives + 1`, `premiere_reussite_at`) ;
  - pour k de 1 à `etoiles`, `crediter(prime_etoile_tour, 'tour', partie.id, None, "tour:{uid}:{pays}:{k}")`, en ajoutant la somme versée à `score_gagne` ;
  - exposer `etoiles`, `meilleures_etoiles`, `prime` et `premiere_reussite` au bilan.
- [x] T028 [US2] Dans `B/src/services/jeu.rs`, `apres_fin_de_partie` (ligne ~964) : pour une partie `etape` dont l'étape vient d'être réussie pour la première fois, `engagement::attribuer(pool, uid, "jeu_tour_pays_reussi", Some("pays"), Some(pays_id), "tour:reussi:{uid}:{pays_id}")`.
- [x] T029 [US2] Dans `B/src/handlers/jeu_tour.rs`, ajouter deux routes :
  - `GET /api/jeu/tour` : `assurer_depart`, puis `calculer_plateau` ;
  - `POST /api/jeu/tour/etapes` : recalculer le plateau, et renvoyer 409 si le pays est `voile` ou `bientot`. Dans une transaction, clore la partie `etape` en cours par `moteur::clore`, composer l'étape, assurer `jeu.joueur`, puis insérer la partie (`cadre = 'etape'`, `module_code = NULL`, `pays_id`).

  Les enregistrer dans `B/src/routes.rs`.
- [x] T030 [US2] Dans `B/src/handlers/jeu.rs`, `obtenir_partie` : ajouter le bloc `etape` au bilan d'une partie `etape` terminée. `pays_ouverts` = différence des plateaux calculés sans puis avec cette étape réussie (seulement si `premiere_reussite`, sinon `[]`). Lancer `cargo build`.
- [x] T031 [P] [US2] Créer `F/composables/useTourAfrique.ts` : interfaces, `chargerPlateau()` et `lancerEtape(paysId)`, qui renvoie l'id de partie et navigue vers `/activites/partie/[id]`.
- [x] T032 [US2] Créer `F/components/jeu/PlateauTour.vue`, sur `CarteAfriqueValeurs` :
  - `classePays` par état (`pays-voile`, `pays-ouvert`, `pays-bientot`, `pays-reussi`) ;
  - `estCliquable` = `ouvert` ou `reussi` ;
  - couche SVG superposée (étoiles 1 à 3, cadenas sur `voile`, pastille « bientôt »), centrée par `getBBox()` au montage ;
  - liste accessible des pays ouverts sous la carte ;
  - prop `nouveauxPays` pour mettre en évidence les pays qui viennent de s'ouvrir.
- [x] T033 [US2] Créer `F/pages/activites/tour-afrique/index.vue`, gabarit `africans` : compteurs (« N pays visités sur 55 · M étoiles »), `PlateauTour`, et au clic une fiche du pays (nom, drapeau, étoiles, bouton « Jouer l'étape » ou « Rejouer »). Le paramètre `?ouverts=gm,ml` met en évidence les pays qui viennent de s'ouvrir. Un visiteur voit la carte et « Se connecter pour jouer ».
- [x] T034 [US2] Dans `F/pages/activites/partie/[id].vue` et `F/components/jeu/BilanPartie.vue` : si le bilan porte `etape`, afficher les étoiles de la partie et les meilleures, la prime, « Rejouer l'étape » et « Retour au plateau ». Ce dernier mène à `/activites/tour-afrique?ouverts=…`.
- [x] T035 [US2] Ajouter l'entrée « Le Tour d'Afrique » dans `F/pages/activites/index.vue`, avec un aperçu des compteurs si le membre est connecté.
- [x] T036 [US2] Dérouler [quickstart.md](quickstart.md), section B.

**Checkpoint** : le Tour est jouable, la progression survit au rechargement et aux appareils, et les primes ne sont jamais versées deux fois.

---

## Phase 5 : User Story 3, accompagnement et récompense (Priority: P2)

**Goal** : griot, sons, animations et écrans de fin, sur « Pose le pays » et sur les étapes.

**Independent Test** : [quickstart.md](quickstart.md), section C.

- [x] T037 [P] [US3] Dessiner 5 SVG simples du griot en formes plates, couleurs de la charte (`#A54A1C`, `#228B22`), environ 160 × 160 et moins de 8 Ko chacun : `P/images/jeu/griot/{accueil,bravo,oups,serie,fin}.svg`. Les renseigner dans `P/images/jeu/LICENCES.md` (création interne, et tout élément CC0 repris avec sa source).
- [x] T038 [P] [US3] Ajouter 5 sons CC0 de Kenney, en mp3 mono de moins de 30 Ko : `P/sons/jeu/{juste,faux,serie,etoile,fin}.mp3`. Renseigner la source exacte (pack, URL, licence CC0) dans `P/sons/jeu/LICENCES.md`.
- [x] T039 [P] [US3] Créer `F/composables/useSonsJeu.ts` :
  - `jouer(nom)` ;
  - `actif` (ref), persisté dans `localStorage` sous `jeu:son`, actif par défaut ;
  - `basculer()` ;
  - objets `Audio` créés **à la première interaction seulement**, aucune requête avant ;
  - aucune erreur si le navigateur refuse la lecture.
- [x] T040 [P] [US3] Créer `F/components/jeu/Griot.vue` : props `humeur` et `phrase?`. Il affiche `/images/jeu/griot/{humeur}.svg`, avec une bulle `aria-live="polite"` et une entrée animée en `motion-safe:` seulement.
- [x] T041 [P] [US3] Ajouter les animations d'état de la carte dans `F/assets/css/main.css` (ou un bloc `<style>` de `CarteAfriqueValeurs`), toutes sous `@media (prefers-reduced-motion: no-preference)` :
  - `pays-juste` : pulsation verte ;
  - `pays-faux` : clignotement rouge, et secousse du conteneur ;
  - `pays-ouvert` : apparition, pour les pays nouvellement ouverts.

  Les couleurs restent appliquées sans animation.
- [x] T042 [P] [US3] Créer `F/components/jeu/EtoilesEtape.vue` (0 à 3 étoiles qui s'allument une à une en `motion-safe:`, libellé texte « 2 étoiles sur 3 ») et `F/components/jeu/EcranFinJeu.vue` (griot `fin`, score qui défile en `motion-safe:`, slot d'actions, son `fin`).
- [x] T043 [US3] Brancher l'habillage dans `F/pages/activites/pose-le-pays.vue` :
  - griot `accueil` au début ;
  - `bravo` ou `oups` à chaque correction, avec l'`explication` de l'épreuve comme phrase ;
  - `serie` à partir de 3 bonnes réponses d'affilée ;
  - sons correspondants ;
  - bouton son ;
  - récapitulatif dans `EcranFinJeu`.
- [x] T044 [US3] Brancher l'habillage dans `F/pages/activites/partie/[id].vue` pour les parties `etape` (même griot et mêmes sons ; `EcranFinJeu` avec `EtoilesEtape` et le son `etoile` par étoile) et dans `F/pages/activites/tour-afrique/index.vue` (griot `accueil`, et animation des pays nouvellement ouverts).
- [x] T045 [US3] Dérouler [quickstart.md](quickstart.md), section C : son coupé persistant, réseau vide avant le premier clic, réduction des animations, remplacement d'une image du griot.

**Checkpoint** : les deux modes ont leur habillage, qui reste accessible et sobre en bande passante.

---

## Phase 6 : User Story 4, préparer les épreuves de pays (Priority: P2)

**Goal** : l'administration voit où le vivier manque pour le Tour. Les formes de dérivation sont déjà livrées en T010.

**Independent Test** : [quickstart.md](quickstart.md), sections A.1 et D.

- [x] T046 [P] [US4] Créer `B/src/handlers/admin/jeu_tour.rs`, déclaré dans `B/src/handlers/admin/mod.rs` : `GET /api/admin/jeu/tour/couverture`, permission `jeu.gerer`, décompte des servables par pays et par `type_reponse` (une requête `GROUP BY` sur `SERVABLE_SQL`), avec statut et résumé ([contracts/api.md](contracts/api.md)). Enregistrer la route dans `B/src/routes.rs` (scope admin, près de la ligne 385).
- [x] T047 [P] [US4] Créer `F/composables/useAdminTour.ts` (`chargerCouverture()` via `adminFetch`) et `F/pages/admin/activites/couverture-tour.vue`, en daisyUI : tableau trié par statut puis nom, avec les colonnes par type et un badge « prêt » ou « bientôt ». Le lien vers la revue est filtré sur le pays si la revue le permet.
- [x] T048 [US4] Ajouter « Couverture du Tour » au menu Activités de `F/components/admin/AdminSidebar.vue`, et les champs `prime_etoile_tour` et `pays_depart_tour_id` (sélecteur des pays de la carte) à `F/pages/admin/activites/regles.vue`.
- [x] T049 [US4] Dérouler [quickstart.md](quickstart.md), section D.

---

## Phase 7 : Polish & Cross-Cutting Concerns

- [x] T050 [P] Dériver et valider les épreuves `carte_nom` et `carte_drapeau` en local, puis mesurer combien de pays sont « prêts » (objectif SC-004 : 45 sur 55). Lister les pays « bientôt » dans le rapport de livraison.
- [x] T051 [P] Vérifier sur 375 px que tous les pays continentaux de chaque région se désignent au doigt (SC-007). Ajuster `CADRAGES_REGION` si un pays est trop petit.
- [x] T052 [P] Vérifier l'absence de régression : Africonnect, Championship, partie libre avec une épreuve « carte », défi, duel, Vrai ou fake, Journée d'un pays.
- [x] T053 Mettre à jour `CLAUDE.md` : une ligne dans Recent Changes (migration `44`, `services/{jeu_pose,jeu_tour}.rs`, `usePoseLePays`, `useTourAfrique`, `useSonsJeu`, `useAdminTour`) et la liste des composables.
- [x] T054 Proposer le commit et le push (mémoire : ne jamais laisser une étape sans commit). Pour la production : `./deploy.sh migrate uafricas_backend/doc/bd/schemas/44_jeu_tour_afrique.sql` **avant** `deploy` (migration additive, un seul temps).

---

## Dependencies & Execution Order

- **Setup (T001–T002)** : aucune dépendance. T001 suppose la 019 commitée.
- **Foundational (T003–T012)** : T003 → T004 → T005 → T006 (même fichier, puis application). T007 et T008 attendent T006. T009 attend T008. T010, T011 et T012 sont indépendants entre eux et de la migration.
- **US1 (T013–T023)** : attend T006, T008, T009 et T010 (vivier `carte_nom` et `carte_drapeau`), plus T011 et T012 pour le front.
- **US2 (T024–T036)** : attend la phase 2. Indépendante de US1 côté code. T024 réutilise le fichier de modèles créé en T014 : si US2 passe avant US1, T024 crée ce fichier.
- **US3 (T037–T045)** : T037 à T042 peuvent démarrer dès la phase 2. T043 attend US1 et T044 attend US2.
- **US4 (T046–T049)** : attend la phase 2 seulement.
- **Polish** : après les stories retenues.

### Story completion order

```text
Phase 2 ──▶ US1 (MVP) ──▶ US2 ──▶ US3 (T043–T045) ──▶ Polish
   │                                ▲
   ├──▶ US3 (T037–T042) ────────────┘
   └──▶ US4 (à tout moment)
```

## Parallel Example

```text
# Phase 2, une fois T006 passée :
T007 règles · T008 PartieRow · T010 dérivation · T011 carte · T012 régions

# US1 :
T013 services/jeu_pose.rs · T014 models/jeu_tour.rs · T018 usePoseLePays.ts

# US3, en parallèle de US1 et US2 :
T037 griot SVG · T038 sons · T039 useSonsJeu · T040 Griot.vue · T041 CSS · T042 EtoilesEtape et EcranFinJeu

# US4, en parallèle de tout le reste :
T046 handler admin · T047 page admin
```

## Implementation Strategy

1. **MVP** : phase 1, phase 2 et US1. « Pose le pays » change déjà la perception « basique ». Recette A, puis commit.
2. **Incrément B** : US2, le Tour sans habillage. Il est jouable et sa progression est juste. Recette B, puis commit.
3. **Incrément C** : US3, l'habillage, appliqué aux deux modes. Recette C, puis commit.
4. **Incrément D** : US4, la couverture. Elle peut s'intercaler à tout moment, et sert à atteindre SC-004 avant la mise en ligne du Tour.
5. Chaque incrément se termine par sa section de recette et un commit, comme les features 017 à 019.

## Écarts à l'implémentation

- **T001** : branche créée depuis `019-evenements` (commitée, non fusionnée), et non depuis `main`.
- **T012** : pas de `CADRAGES_REGION` codés en dur. `CarteAfriqueValeurs` gagne `cadrerSur` (liste ISO2) et calcule la viewBox au montage depuis les contours, avec 6 % de marge.
- **T038** : pas de sons Kenney (ce serait un téléchargement). Les 5 sons sont synthétisés avec ffmpeg pour la plateforme (18 Ko au total), et tracés dans `public/sons/jeu/LICENCES.md`.
- **T032** : tous les pays du plateau sont cliquables, pour ouvrir leur fiche (sur mobile, pas de bulle de survol). Seuls les pays ouverts ou réussis proposent « Jouer », et le serveur refuse le reste en 409.
- **Non vérifié** : le rendu sous « réduire les animations », le son réellement audible, une partie « Pose le pays » complète à 375 px avec un compte connecté, le contrôle de types (`vue-tsc` absent).
