# Tasks: Le jeu entre dans le fil d'actualité

**Input**: documents de `specs/016-jeu-dans-le-fil/` (plan, spec, research, data-model, contracts/api.md, quickstart)

**Tests** : aucun outillage automatisé dans le projet, et la spec n'en demande pas. Chaque phase se termine par sa recette manuelle tirée de `quickstart.md`.

**Chemins** : `B/` = `uafricas_backend/`, `F/` = `uafricas_frontend/app/`.

## Phase 1 : Setup

- [X] T001 Créer la migration `B/doc/bd/schemas/40_jeu_fil.sql`.
  - Contenu : les 4 tables `jeu.bataille`, `jeu.photo_bataille`, `jeu.manche_bataille`, `jeu.voix_bataille`, avec leurs CHECK, contraintes uniques (dont `(bataille_id, rang)` DEFERRABLE) et index (data-model §1 à §4) ; l'élargissement de `jeu.partie.ck_partie_cadre` à `'fil'` ; l'index `uq_reponse_fil` (§5).
  - Idempotente.
- [X] T002 Ajouter `\ir schemas/40_jeu_fil.sql` après 39 dans `B/doc/bd/schema.sql`. Appliquer la migration deux fois en local (idempotence).

## Phase 2 : Fondations (bloquantes)

- [X] T003 [P] Ajouter `photo_et_vignette(bytes) -> Result<(Vec<u8>, Vec<u8>), ErreurValidationPhoto>` dans `B/src/services/image_validation.rs`.
  - Décodage systématique, formats JPEG, PNG et WebP.
  - Grand format : 1 600 px de côté au plus, JPEG qualité 82.
  - Vignette : 480 px de large, JPEG qualité 72.
  - Aucun octet d'origine conservé (R8).
- [X] T004 [P] Créer `B/src/models/jeu_bataille.rs`.
  - Structs `FromRow` : `BatailleRow`, `PhotoBatailleRow`, `MancheRow`.
  - DTO : `CarteBataille`, `PhotoCarte`, `ResultatManche`, `BataillePublique`, `LigneClassement`, `LigneHistorique`, `BatailleAdmin`.
  - Requêtes : `VoterRequest`, `BatailleRequest`, `AjoutPhotoSourceRequest`, `OrdreRequest`.
  - Constantes `COLONNES_*`.
  - Déclarer le module dans `B/src/models/mod.rs`.
- [X] T005 Créer `B/src/services/jeu_bataille.rs` (dépend de T004), avec :
  - `PRESENTABLE_SQL` : jointure externe sur `jeu.v_source`, `retiree_at IS NULL` ;
  - `nouvelle_elo(ra, rb, gagne)` avec K = 24 ;
  - `resoudre_bataille(pool, bataille_id)` : lecture sans verrou, puis transaction `FOR UPDATE` seulement si une transition est due. Elle clôt la manche (issue `tenant`, `challenger`, `egalite`, `sans_voix` ou `annulee`), met à jour séries et compteurs, ouvre la manche suivante (challenger = plus petit rang présentable avec `a_concouru = FALSE`) ou termine la bataille avec `champion_id` (R3, R4) ;
  - `copier_photo_source(pool, upload_dir, type_source, source_id)`, qui lit l'image de la fiche et la passe par `photo_et_vignette` ;
  - `enregistrer_fichiers(upload_dir, grand, vignette) -> (image_url, vignette_url)` sous `uploads/jeu/batailles/`.
  - Déclarer le module dans `B/src/services/mod.rs`.

**Checkpoint** : `cargo build` passe ; tables présentes.

## Phase 3 : US3, l'administration crée et pilote les batailles (P1, prérequis de l'US1)

**Test indépendant** : quickstart §1.

- [X] T006 [US3] Créer `B/src/handlers/admin/jeu_bataille.rs` (permission `jeu.gerer`, audit), avec :
  - `lister`, `creer`, `obtenir`, `modifier`, `supprimer` (douce) ;
  - `publier` (409 sous 2 photos présentables), `suspendre`, `reprendre` ;
  - `ajouter_photo` : JSON depuis une source, ou multipart avec `fichier` et `libelle`. Ajout en fin de file ; une bataille terminée repasse publiée ;
  - `reordonner` : seules les photos qui n'ont pas concouru ;
  - `retirer_photo` : passe par `resoudre_bataille`, qui annule la manche concernée ;
  - `suivi` : voix comptées et écartées, classement, historique ;
  - `sources` : recettes, sites et personnalités visibles, avec image, filtrés par `q`, 30 au plus.
  - Déclarer le module dans `B/src/handlers/admin/mod.rs`.
- [X] T007 [US3] Déclarer les 13 routes d'administration dans `B/src/routes.rs` sous `/api/admin/jeu/batailles`, littéral `sources` AVANT `{id}`.
- [X] T008 [P] [US3] Créer `F/utils/projetsAfricans.ts` : constante des 10 projets d'Africans World (numéro et libellé court).
- [X] T009 [P] [US3] Créer `F/composables/useAdminBatailles.ts`, qui couvre les 13 routes avec `adminFetch`. Le dépôt multipart ne force pas le type JSON.
- [X] T010 [US3] Créer `F/pages/admin/activites/batailles/index.vue` (daisyUI) : liste, état, création d'un brouillon.
- [X] T011 [US3] Créer `F/pages/admin/activites/batailles/[id].vue` (daisyUI), avec :
  - les métadonnées ;
  - la file : vignettes, rang, `a_concouru`, présentable, boutons monter et descendre, retrait ;
  - le sélecteur de sources par type et recherche ;
  - le dépôt de photo ;
  - publier, suspendre et reprendre ;
  - le suivi : manche en cours, voix comptées et écartées, classement Elo, historique.
- [X] T012 [US3] Ajouter l'entrée « Batailles » dans la navigation d'administration des activités (là où se trouvent `/admin/activites/concours` et `revue`).

**Checkpoint** : une bataille de 4 photos se publie ; la manche n° 1 s'ouvre à la lecture.

## Phase 4 : US1, voter depuis le fil (P1), avec US6, intercalation (P1)

**Test indépendant** : quickstart §2.

- [X] T013 [US1] Dans `B/src/services/jeu_bataille.rs`, ajouter :
  - `voter(pool, uid, bataille_id, manche_id, photo_id)`, dans une transaction : résolution, puis `FOR UPDATE` de la manche, contrôle de l'échéance, `INSERT … ON CONFLICT (manche_id, utilisateur_id) DO NOTHING`, `comptee` (R6), pays figé (R7), mise à jour des voix et de l'Elo si comptée ;
  - `carte_bataille(pool, manche, lecteur)` : `mon_vote`, `resultat` avec pourcentages et pays majoritaire, seulement après vote.
- [X] T014 [US1] Créer `B/src/services/jeu_fil.rs` avec `cartes_bataille(pool, lecteur, limite = 3)`.
  - Batailles publiées résolues à la lecture.
  - Priorité aux manches où le lecteur n'a pas voté.
  - Déclarer le module.
- [X] T015 [US1] Créer `B/src/handlers/jeu_fil.rs` avec `fil` (`GET /api/jeu/fil`, `joueur_optionnel`) et `voter` (`garde_joueur` ; 409 renvoyant la carte de résultat si la manche est close). Déclarer le module dans `B/src/handlers/mod.rs` et les routes dans `B/src/routes.rs`.
- [X] T016 [P] [US1] Créer `F/composables/useJeuFil.ts` : `chargerCartes()`, `voter()`, `repondreVraiOuFake()`, `obtenirBataille()`, `listerBatailles()` et les types TS des cartes (contrats).
- [X] T017 [P] [US6] Créer `F/utils/intercalerCartesJeu.ts`, fonction pure (R2).
  - Première carte après la 2ᵉ publication, puis une toutes les 6.
  - Jamais deux cartes du même type à la suite.
  - Au plus 2 cartes en fin si le fil compte moins de 3 publications.
- [X] T018 [US1] Créer `F/components/jeu/fil/CarteBatailleFil.vue` (Tailwind pur, jetons `af-*`), avec :
  - les deux vignettes et « VS » ;
  - la question, le temps restant et le nombre de voix ;
  - après le vote : les pourcentages, la barre et le pays majoritaire ;
  - pour un visiteur : la redirection vers `/login?redirect=/#carte-jeu-<id>` ;
  - l'ancre `id="carte-jeu-<id>"` et le lien vers `/activites/batailles/[id]`.
- [X] T019 [US1][US6] Intégrer la source jeu dans `F/pages/index.vue`.
  - Appel `chargerCartes` dans le `allSettled`, en échec silencieux.
  - Filtre « Activités » ajouté à `FiltreValue`, `FILTRES` et `compteurs`.
  - Intercalation après tri et filtrage ; aucune carte sous un filtre thématique.
  - Rendu des cartes par type.
  - Défilement jusqu'à l'ancre au retour de connexion.

**Checkpoint (MVP)** : voter dans le fil fonctionne pour un membre et invite un visiteur à se connecter ; le vote répété n'enregistre qu'une voix.

## Phase 5 : US2, roi de la colline (P1)

**Test indépendant** : quickstart §3 à §5.

- [X] T020 [US2] Dans `B/src/services/jeu_bataille.rs`, ajouter `bataille_publique(pool, id, lecteur)` : manche en cours (grand format), classement par cote Elo, 50 dernières manches.
- [X] T021 [US2] Ajouter les handlers `lister_batailles` (`GET /api/jeu/batailles`) et `obtenir_bataille` (`GET /api/jeu/batailles/{id}`) dans `B/src/handlers/jeu_fil.rs`, puis les routes.
- [X] T022 [P] [US2] Créer `F/pages/activites/batailles/index.vue` (Tailwind pur, gabarit `africans`) : les batailles publiées et terminées.
- [X] T023 [US2] Créer `F/pages/activites/batailles/[id].vue`.
  - Manche en cours en grand format, avec le même vote que la carte.
  - Série du tenant.
  - Classement par cote Elo, historique des manches.
  - Projet servi affiché.

## Phase 6 : US4, Vrai ou fake ? (P2)

**Test indépendant** : quickstart §6.

- [X] T024 [US4] Dans `B/src/services/jeu_fil.rs`, ajouter :
  - `carte_vrai_ou_fake(pool, lecteur)` : tirage `SERVABLE_SQL`, `module_code = 'factcheck'`, `forme = 'vrai_ou_faux'`, jamais répondue par le lecteur, ordre stable par jour (R9). Aucune bonne réponse renvoyée.
  - `repondre_vrai_ou_fake(pool, uid, epreuve_id, proposition)` : partie à cadre `'fil'`, `evaluer`, `jeu.reponse`, `crediter` (`score_pour(difficulte)`, clé `reponse:{id}`) ; idempotent sur `uq_reponse_fil` ; renvoie la correction, l'explication, la part de la communauté et le lien vers la source.
- [X] T025 [US4] Ajouter le handler et la route `POST /api/jeu/fil/vrai-ou-fake/{epreuve_id}/repondre` (`garde_joueur`) ; intégrer la carte dans `fil`.
- [X] T026 [P] [US4] Créer `F/components/jeu/fil/CarteVraiOuFakeFil.vue` : énoncé, boutons « Vrai » et « Fake », correction, explication, part de la communauté, lien vers la vérification ; visiteur redirigé vers la connexion.
- [X] T027 [US4] Rendre la carte `vrai_ou_fake` dans `F/pages/index.vue`.

## Phase 7 : US5, les résultats arrivent dans le fil (P2)

**Test indépendant** : quickstart §7.

- [X] T028 [US5] Dans `B/src/services/jeu_fil.rs`, ajouter :
  - `cartes_resultats(pool, lecteur)` : manches closes depuis moins de 48 h (la plus récente par bataille, sauf issue `annulee`) et batailles terminées depuis moins de 7 jours, au plus 2 ;
  - un podium de concours (`etat = 'resultats'`, `resultats_at` de moins de 7 jours, rang ≤ 3), au plus 1 ;
  - des duels (`termine`, issue `victoire` ou `nul`, moins de 48 h, joueur ou ami du lecteur via `social.amitie`), au plus 2, seulement pour un lecteur connecté.
  - Les intégrer dans `fil`.
- [X] T029 [P] [US5] Créer `F/components/jeu/fil/CarteResultatJeuFil.vue` : variantes `resultat_manche`, `fin_bataille`, `podium_concours` et `duel`, chacune avec son lien.
- [X] T030 [US5] Rendre les cartes de résultat dans `F/pages/index.vue`.

## Phase 8 : Finitions

- [ ] T031 Dérouler `quickstart.md` en entier en local et corriger les écarts, dont la vérification EXIF et la mesure du poids du fil.
- [X] T032 [P] Ajouter une ligne « jeu dans le fil » dans les Recent Changes de `CLAUDE.md`, et `useJeuFil` et `useAdminBatailles` dans la liste des composables.
- [ ] T033 [P] Cocher les tâches faites dans ce fichier et rédiger `specs/016-jeu-dans-le-fil/pr-description.md`.

## Dépendances

- **Phases** : Setup (T001–T002) → Fondations (T003–T005) → US3 → US1 et US6 → US2 → US4 → US5 → Finitions.
- **US1 dépend de US3** (données). US2 prolonge US1 (la résolution est déjà posée en T005). US4 et US5 sont indépendantes des batailles et ne dépendent que de T019 (intégration au fil).
- **Fichiers partagés, à sérialiser** :
  - `B/src/routes.rs` : T007, T015, T021, T025 ;
  - `F/pages/index.vue` : T019, T027, T030 ;
  - `B/src/services/jeu_fil.rs` : T014, T024, T028.

## Parallélisme

- **Fondations** : T003 et T004 en parallèle, puis T005.
- **US3** : le front (T008, T009, puis T010 et T011) en parallèle du backend (T006, T007), le contrat étant figé dans `contracts/api.md`.
- **US1** : T016, T017 et T018 en parallèle de T013 à T015.
- **US4 et US5** : composants (T026, T029) en parallèle des services.

## Stratégie

- **MVP** : phases 1 à 4 (batailles créées par l'administration, votées dans le fil). C'est le geste que le porteur du projet a demandé.
- **Incréments** : US2 (page publique et classement), puis US4, puis US5. Chacun est livrable seul.
