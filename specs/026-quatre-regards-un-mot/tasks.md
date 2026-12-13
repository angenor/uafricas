# Tasks: Quatre regards, un mot

**Input**: `specs/026-quatre-regards-un-mot/` (plan, research, data-model, contracts/api.md, quickstart)

Format : `- [ ] Tnnn [P] [USx] description — fichier`. `[P]` = parallélisable (fichiers distincts, sans dépendance).

## Phase 1 — Socle

- [x] T001 Migration additive : module `regards`, colonnes `mot`, `mot_langue`, `mot_traduction`, `photos_url/alt/credit/source`, `mot_absent_confirme`, CHECK élargis et nouveaux, table `jeu.indice_mot`, réglages `cout_indice_lettre_pct`/`cout_indice_intrus_pct` — `uafricas_backend/doc/bd/schemas/51_jeu_quatre_regards.sql` (+ `\ir` dans `schema.sql`)
- [x] T002 Dépendance directe `unicode-normalization` — `uafricas_backend/Cargo.toml`
- [x] T003 `EpreuveRow` + `EPREUVE_COLONNES` (nouvelles colonnes), `EpreuveServie` (`photos`, `nb_lettres`, `indices`), `ReponseJoueur.lettres`, `Solution` (`mot`, `mot_langue`, `mot_traduction`), `Correction.credits_photos`, `ReglesJeu` (coûts) — `uafricas_backend/src/models/jeu.rs`
- [x] T004 `normaliser_mot`, `construire_reserve` (graine optionnelle pour le seed/tests), tests unitaires (accents, espaces, tirets, doublons, bornes 3–12) — `uafricas_backend/src/services/jeu.rs`

## Phase 2 — US1 Jouer (P1, MVP)

- [x] T005 [US1] `servir`/`servir_stable` : pas de remélange pour `mot`, `photos`, `nb_lettres` ; `delai_ms` : marge média + majoration — `services/jeu.rs`
- [x] T006 [US1] `evaluer` : branche `mot` (clés connues, distinctes, longueur exacte → comparaison normalisée) ; `est_vide` et contrôle « une seule forme » incluent `lettres` ; tests — `services/jeu.rs`, `models/jeu.rs`
- [x] T007 [US1] `inscrire_reponse` : `reponse_detail` reçoit `lettres` ; `solution_de` (mot, langue, traduction) ; `jouee_depuis` (lettres) ; `Correction.credits_photos` ; même chose pour la correction des manches de duel direct — `services/jeu.rs`
- [x] T008 [P] [US1] Types `mot` (`EpreuveServieAPI.photos`, `nb_lettres`, `indices`, `ReponseJoueur.lettres`, correction) — `uafricas_frontend/app/composables/useJeu.ts`
- [x] T009 [US1] Composant de réponse : cases, réserve dans l'ordre servi, toucher/souris/clavier (lettres, Retour arrière, Entrée), `sans-bouton` + `defineExpose({ valider, pret })`, annonces accessibles — `uafricas_frontend/app/components/jeu/ReponseMot.vue`
- [x] T010 [US1] `CarteEpreuve` : branche `mot` (grille 2×2 de photos, case grisée si une image échoue) dans les deux modes — `components/jeu/CarteEpreuve.vue`
- [x] T011 [US1] Correction : mot, langue et traduction, 4 crédits avec liens — `components/jeu/BarreAction.vue`
- [x] T012 [P] [US1] Module `regards` : visuel, ton et texte de la page module — `pages/activites/[module].vue`

## Phase 3 — US4 Contenu de départ (P3, mais nécessaire à la recette)

- [x] T013 [US4] ~20 épreuves rédigées (mot, explication, langue/traduction, thème, pays, 4 fichiers de la médiathèque, textes alternatifs neutres) — `uafricas_backend/doc/bd/seeds/outils/quatre_regards.json`
- [x] T014 [US4] Générateur : vérifie fichiers et crédits dans `catalogue.json`, réserve déterministe, écrit le `.sh` (copie opaque sans métadonnées) et le `.sql` idempotent — `seeds/outils/generer_018_quatre_regards.py` → `seeds/018_jeu_quatre_regards.{sh,sql}`

## Phase 4 — US2 Indices (P2)

- [x] T015 [US2] Service : `etat_indices`, `acheter_indice` (verrou partie, rang affiché, temps, cadre ≠ duel, plafonds), `cout_indices_pct` ; coût appliqué aux deux crédits de `inscrire_reponse` ; tests du calcul — `services/jeu.rs`
- [x] T016 [US2] Route `POST /api/jeu/parties/{id}/indices` ; `indices` joint à l'épreuve présentée (partie, défi, étape) — `handlers/jeu.rs`, `routes.rs`
- [x] T017 [US2] Front : `acheterIndice` ; boutons avec coût, lettres révélées verrouillées, intrus retirés, rétabli au rechargement, absent en duel — `useJeu.ts`, `ReponseMot.vue`

## Phase 5 — US3 Back-office (P2)

- [x] T018 [US3] `EpreuveRequest` : champs `mot`, `mot_langue`, `mot_traduction`, `intrus`, `photos[4]` ; `nettoyer` calcule réserve et solution ; messages nommant le manque — `models/admin/jeu.rs`
- [x] T019 [US3] `creer_epreuve`/`modifier_epreuve` (colonnes mot ; remise `a_revoir` + case décochée si mot/photos changent) ; `publier_epreuve` exige `mot_absent_confirme` ; `obtenir_epreuve` renvoie les champs — `handlers/admin/jeu.rs`
- [x] T020 [US3] Formulaire : 4 emplacements (dépôt via `/medias`, crédit, source, texte alternatif), mot, langue, traduction, intrus, aperçu joueur, case de revue à la publication — `useAdminJeu.ts`, `pages/admin/activites/…`

## Phase 6 — Finitions

- [x] T021 Index des changements et seeds — `CLAUDE.md`
- [ ] T022 Recette `quickstart.md` (scénarios 1–9), captures 375 et 1 440 px, `cargo test`, `pnpm build`

## Dépendances

T001–T004 → T005–T007 → (T008–T012 ∥ T013–T014) → T015–T017 → T018–T020 → T021–T022.
MVP : Phases 1 à 3 (une partie `regards` jouable de bout en bout avec le contenu de départ).
