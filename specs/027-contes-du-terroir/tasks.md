# Tasks: Contes du terroir — la veillée du griot

**Input** : documents de conception sous `specs/027-contes-du-terroir/` : [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md) (R1–R12), [data-model.md](data-model.md), [contracts/api.md](contracts/api.md) et [quickstart.md](quickstart.md).

**Tests** : la spec n'en demande pas, et le projet n'a pas de suite automatisée (CLAUDE.md). La vérification passe par :
- la recette [quickstart.md](quickstart.md) (scénarios 1 à 36) ;
- `cargo build` dans un conteneur Rust ;
- des appels `curl` ;
- le navigateur intégré en local.

**Abréviations** : `B/` = `uafricas_backend/`, `F/` = `uafricas_frontend/app/`, `P/` = `uafricas_frontend/public/`.

**Où travailler** : le worktree `.claude/worktrees/027-contes-du-terroir` (branche `027-contes-du-terroir`). Il a un conteneur Rust dédié, sur le modèle de `uafricas_rust_022` : volume `target` propre, port 8090, `CARGO_BUILD_JOBS=2`. Voir la mémoire « Environnement local ». Ne jamais changer de branche dans le dossier principal.

**Règles transverses à toutes les tâches** :
- **Langue et noms** : français accentué partout (code, commentaires, UI, erreurs). Noms de fichiers en `[a-z0-9_-]`.
- **Secrets** : rien de ce qui part vers un membre en lecture ne porte la vraie suite d'un pari (`bonne_suite`, fragments `apres_pari`) avant son choix, ni la position, le libellé, l'explication ou la tolérance d'un détail avant sa trouvaille (FR-012, FR-014, research R4).
- **Gains** : tout gain passe par `services::jeu::crediter` avec une clé d'idempotence. Aucun point d'engagement (H2). Aucune tâche de fond.
- **Interface** : avant tout travail sur une page ou un composant public, invoquer la skill `africans-interface`, appliquer `DESIGN.md` (« Carnet de route », `af-carnet`, `af-carnet-texte`), puis lancer `bash .claude/skills/africans-interface/audit-cliches.sh` avant de conclure. Pages publiques et de jeu en Tailwind v4 pur ; back-office en daisyUI.
- **Audit** : toute mutation admin est journalisée par `audit::log_action`, avec les codes du [data-model](data-model.md).
- **Backend** : relancer le binaire du conteneur après `cargo build`. Déclarer les routes à segment littéral AVANT les routes à `{id}` du même scope.

## Format : `[ID] [P?] [Story] Description`

- **[P]** : la tâche peut s'exécuter en parallèle (fichiers différents, aucune dépendance sur une tâche non terminée).
- **[Story]** : la user story servie (US1 à US4).

---

## Phase 1 : Setup

- [X] T001 (Fait sur le port **8091** : 8090 est pris par `uafricas_rust_022`. Compiler avec `CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0`, sinon la VM Docker tue rustc faute de mémoire.) Créer le conteneur Rust dédié au worktree : nom `uafricas_rust_027`, volume `uafricas_target_027`, port 8090, réseau `uafricas_default`, `DATABASE_URL` vers `postgres:5432`, `CARGO_BUILD_JOBS=2`, monté sur `.claude/worktrees/027-contes-du-terroir/uafricas_backend`. Recopier la commande de `uafricas_rust_022` (`docker inspect uafricas_rust_022`). Vérifier que `cargo build` passe sur la branche telle quelle.
- [X] T002 [P] Créer `P/medias-contes/` avec `catalogue.json` (tableau vide, même forme que `P/medias-jeu/catalogue.json`) et `LICENCES.md`. L'en-tête de ce dernier dit que chaque couche, silhouette et voix y est créditée, et que les décors marqués « provisoire » sont des dessins UAfricas en CC BY-SA à remplacer (research R12).
- [X] T003 (Fait : lu par `jeu_conte_relecture::auto_relecture_permise()` plutôt que dans `AppConfig`, seul l'US3 s'en sert.) [P] Dans `B/src/config.rs`, lire `CONTE_AUTO_RELECTURE` (booléen, défaut `false`), exposé dans la config de l'application. Le documenter dans la section « Backend Env Vars » de `CLAUDE.md` (research R8).

---

## Phase 2 : Foundational (bloque toutes les stories)

**But** : schéma, socle du jeu élargi, médias, modèles, servabilité.

- [X] T004 Écrire `B/doc/bd/schemas/52_jeu_contes.sql`, additive et idempotente, en `BEGIN … COMMIT`. En-tête : « Suppose 37, 38, 44, 46, 47 ; le numéro 51 est réservé à la feature 026 ».
  - **Tables**, avec tous leurs CHECK, index uniques et partiels, exactement selon les sections 1 à 11, 13 et 14 du [data-model](data-model.md) : `jeu.conte`, `conte_pays`, `personnage_conte`, `scene_conte`, `fragment_conte`, `scene_personnage`, `pari_conte`, `detail_conte`, `variante_conte`, `variante_pays`, `conte_epreuve`, `relecture_conte`, `lecture_conte`, `scene_lecture`, `detail_lecture`, `pari_lecture`, `signalement_conte`.
  - **Licences** : reprendre la liste fermée de `47_jeu_visites.sql`.
  - **Mise à jour automatique** : triggers `updated_at` comme les autres tables éditoriales du schéma `jeu`.
- [X] T005 Dans la même migration, section 15 du [data-model](data-model.md), le socle du jeu :
  - **Module** : ligne `jeu.module` `contes` (libellé « Contes du terroir », route `/activites/contes`, icône `book-open`, ordre après les visites) en `ON CONFLICT DO NOTHING`.
  - **Contraintes élargies** à `'conte'` : `ck_partie_cadre` (repartir de la liste de `47_jeu_visites.sql` : `'libre','entrainement','defi','duel','fil','pose','etape','mystere','visite'`) et `ck_gain_origine` (repartir de `…,'puzzle','visite'`). Vérifier d'abord dans `48`–`50` qu'aucune migration plus récente ne les a déjà élargies ; si c'est le cas, repartir de la dernière liste.
  - **Primes** : `jeu.regles.prime_conte` (30) et `prime_etoile_conte` (15), CHECK `BETWEEN 0 AND 1000`.
  - **Permission** `conte.relire`, rattachée au seul rôle `super_admin`, sur le modèle du bloc 14.5 de `37_jeu.sql`.
  - **Engagement** : règle `jeu_conte_termine` à 0 point et badges `jeu_conte_1` « Auditeur de la veillée », `jeu_conte_5` « Gardien des contes », `jeu_conte_15` « Maître de la parole ». Recopier la forme exacte du bloc 7 de `47_jeu_visites.sql`, ordres 38–40, icônes `book-open`, `feather`, `microphone`.
- [X] T006 Dans la même migration, les fonctions SQL `STABLE` `jeu.empreinte_conte(uuid) RETURNS varchar(32)` et `jeu.conte_servable(uuid) RETURNS boolean`, exactement selon les sections 12 du [data-model](data-model.md) et R8. Concaténation ordonnée par `ordre`, valeurs nulles remplacées par `''`, séparateur `'|'`. Pays triés par id. Ni médias ni fiches du répertoire.
- [X] T007 Dans la même migration, la branche `conte` de `jeu.v_source` :
  - `visible` = `etat IN ('approuve','publie') AND deleted_at IS NULL` ;
  - empreinte de dérivation selon R3 : titres de scènes, noms et traits des personnages placés, morale, leurres, pays principal ;
  - `pays_id` = pays principal.
  Recopier la vue ENTIÈRE depuis sa dernière définition (repérer la migration la plus récente qui fait `CREATE OR REPLACE VIEW jeu.v_source`). Encadrer le remplacement par le relevé et le réalignement des empreintes de `37_jeu.sql` (table temporaire `_empreinte_avant`).
- [X] T008 Ajouter `\ir schemas/52_jeu_contes.sql` dans `B/doc/bd/schema.sql` à sa place numérique. Appliquer la migration deux fois en local (`docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 < …`) : aucune erreur, aucun doublon (quickstart 1). Vérifier `SELECT count(*) FROM jeu.v_source` avant et après : inchangé hors contes.
- [X] T009 [P] Dans `B/src/services/jeu.rs` (vers la ligne 706), ajouter `"conte"` au `matches!(partie.cadre.as_str(), "pose" | "etape" | "mystere" | "visite")` qui réserve le gain d'une épreuve à sa découverte. Aucune branche de clôture n'est à ajouter : le `match` de la ligne 835 a un `_ => {}`.
- [X] T010 (Fait avec l'US3.) [P] Dans `B/src/services/image_validation.rs`, ajouter trois fonctions publiques sur le modèle de `reencoder_media_visite` : décodage puis réencodage systématique, donc aucune métadonnée. Chacune renvoie octets, largeur, hauteur et poids. Erreurs explicites « image trop large / format non reconnu ». Les fonctions :
  - `fond_conte(bytes)` : JPEG q80, 2 400 px de large au plus ;
  - `couche_conte(bytes)` : WebP **sans perte** avec transparence, 2 400 px de large au plus ;
  - `silhouette_conte(bytes)` : WebP sans perte avec transparence, 600 px de haut au plus.
  Entrée : JPEG, PNG ou WebP, 15 Mo au plus. Un SVG est refusé (research R6).
- [X] T011 (Fait avec l'US3 ; non vérifié en local : ffmpeg est absent du conteneur Rust de développement, il l'est dans l'image de production.) [P] Créer `B/src/services/audio.rs`, déclaré dans `B/src/services/mod.rs`, avec `pub fn nettoyer_mp3(source: &Path, cible: &Path) -> Result<(), ApiErreur>`. Il appelle `ffmpeg -i source -map_metadata -1 -c:a copy -f mp3 cible`, comme `services/video.rs` le fait pour la vidéo, et refuse une entrée de plus de 1,5 Mo. La signature est vérifiée avant par `handlers::admin::jeu::format_audio`, et seul `mp3` est accepté (research R5).
- [X] T012 Créer `B/src/models/jeu_conte.rs`, déclaré dans `B/src/models/mod.rs`. Il contient :
  - les lignes `FromRow`, chacune avec sa `const …_COLONNES` : `ConteRow`, `SceneRow`, `FragmentRow`, `PersonnageRow`, `PlacementRow`, `PariRow`, `DetailRow`, `VarianteRow`, `LectureRow` ;
  - les DTO sérialisés des sections « Public » et « Membre » du [contrat](contracts/api.md) : `ConteListe`, `ContePresentation`, `Provenance`, `RelecturePublique`, `EtatLecture`, `SceneServie`, `PariServi`, `DetailServi`, `RevelationPari`, `ResultatVisee`, `BilanConte`, `EntreeCarnet`, `SceneVeillee`.
  Dans `PariServi`, `vraie` est une `Option`. Dans `DetailServi`, `position`, `libelle`, `explication` et `indice_renforce` sont des `Option`. Toutes ces `Option` portent `#[serde(skip_serializing_if = "Option::is_none")]`.
- [X] T013 (Fait avec l'US3.) [P] Créer `B/src/models/admin/jeu_conte.rs`, déclaré dans `B/src/models/admin/mod.rs`. Il contient les DTO de la section « Administration » du [contrat](contracts/api.md) :
  - corps de création et modification du conte, des pays, des scènes, des fragments, des placements, du pari (`question`, `suites`, `vraie`), des détails, des variantes, des épreuves liées ;
  - `ConteAdmin` complet, avec `relectures` ;
  - `ConteAdminListe`, avec `servable`, `a_relire`, `epreuves_servables`, `signalements_ouverts` ;
  - `ManqueSoumission { objet, champ }` ;
  - `DecisionRelecture { qualite, motif?, atteste_non_sacre? }` ;
  - `PersonnageAdmin`.
- [X] T014 Créer `B/src/services/jeu_conte_relecture.rs`, déclaré dans `services/mod.rs`, avec pour l'instant les seules fonctions de lecture dont les stories ont besoin :
  - `conte_servable(conn, id) -> bool`, qui appelle la fonction SQL ;
  - `exiger_servable(conn, id) -> Result<ConteRow, ApiErreur>` (404 sinon) ;
  - `derniere_approbation(conn, id) -> Option<(relecteur, qualite, date)>`, qui nourrit `RelecturePublique`.
  Les transitions arrivent en US3.

**Checkpoint** : migration appliquée deux fois, `cargo build` sans avertissement nouveau.

---

## Phase 3 : User Story 1 — Vivre un conte à la veillée (P1) 🎯 MVP

**Goal** : un membre suit un conte de bout en bout : scènes, personnages, paris, détails, quiz final. Il reçoit étoiles, gain et entrée de carnet.

**Independent Test** : avec le conte d'essai semé (T015), quickstart 5 à 20.

- [X] T015 [US1] Écrire `B/doc/bd/seeds-locaux/90_conte_essai.sql`, idempotent, sans UUID en dur (clés naturelles : slug du conte, `slug` des personnages, code ISO du pays). Il contient :
  - un conte d'essai (`slug = 'conte-essai-anansi'`), clairement marqué « essai » dans son titre : 6 scènes, 3 personnages du répertoire, 2 paris (fragments des deux moments), 2 détails, Ghana pays principal, provenance de type `reecriture` complète, `morales_leurres` ;
  - 3 épreuves **saisies**, `etat = 'jouable'`, module `contes`, liées par `jeu.conte_epreuve` ;
  - une relecture `approuve` portant `jeu.empreinte_conte(id)`, puis `etat = 'publie'`, `publie_at = NOW()` ;
  - des décors provisoires : réutiliser 3 images déjà présentes sous `uploads/jeu/` en local, ou des aplats générés.
  Ajouter une ligne au tableau « Seeds locaux » de `CLAUDE.md`.
- [X] T016 [US1] Créer `B/src/services/jeu_conte.rs`, déclaré dans `services/mod.rs`, avec en en-tête de module les règles du fichier : secrets de pari et de détail, rien de déduit stocké, quiz = partie ordinaire, gains par `crediter`. Écrire `ouvrir_ou_reprendre(conn, conte_id, uid)` en suivant `services/jeu_visite.rs::ouvrir_ou_reprendre` :
  - `exiger_servable` ;
  - `jeu.joueur` créé s'il manque ;
  - insertion `ON CONFLICT DO NOTHING` sur l'index partiel « en cours », relecture de la lecture gagnante ;
  - série du quiz : jusqu'à 5 épreuves servables (`SERVABLE_SQL`), d'abord les dérivées (`type_source = 'conte' AND source_id = $1`, ordre par forme `conte_ordre_scenes`, `conte_paires_personnages`, `conte_morale`, `conte_peuple_carte`), puis les liées de `conte_epreuve` par `ordre`, sans doublon ;
  - partie `cadre = 'conte'`, `module_code = 'contes'`, `epreuve_ids` = la série ;
  - `partie_id` écrit sur la lecture.
  Moins de 3 servables : 409 « Ce conte n'a pas encore son quiz ».
- [X] T017 [US1] Dans `B/src/services/jeu_conte.rs`, écrire `etat_lecture(conn, lecture)` → `EtatLecture` :
  - scène courante = première non franchie, par `ordre`, scènes supprimées exclues ;
  - `quiz.termine` lu dans `jeu.partie.etat`.
  Écrire aussi `scene_membre(conn, lecture_id, rang, uid)` → `SceneServie` :
  - 403 sur la lecture d'un autre membre, 409 au-delà de la scène courante ;
  - fragments `apres_pari` omis tant qu'aucune ligne `pari_lecture` n'existe pour le pari de la scène ;
  - `pari` sans `vraie`, avec `mon_choix` ;
  - détails servis selon `detail_lecture` (position, libellé et explication seulement si trouvé ou passé) ;
  - `indice_renforce` à partir de `jeu_visite::SEUIL_INDICE_RENFORCE` essais, `peut_passer` à partir de `SEUIL_PASSER` ;
  - personnages avec leur fiche du répertoire ;
  - crédits de la scène ;
  - `scene_lecture` créée à la première lecture de la scène.
- [X] T018 [US1] Dans `B/src/services/jeu_conte.rs`, écrire `parier(conn, lecture_id, scene_id, choix, uid)` → `RevelationPari` :
  - verrou de la lecture (`FOR UPDATE`) ; scène courante exigée ; `choix` entre 1 et `cardinality(suites)` sinon 400 ;
  - `INSERT … ON CONFLICT DO NOTHING RETURNING` dans `pari_lecture`, avec `juste = (choix = bonne_suite)` ;
  - si la ligne existait déjà, `ApiErreur::Conflit` **avec** la révélation en données. Adapter `ApiErreur` si elle ne porte pas de données, sinon renvoyer 200 et `deja_fait: true`. Noter le choix fait dans le code ;
  - révélation = `{ juste, vraie, suite, fragments_apres }`.
- [X] T019 [US1] Dans `B/src/services/jeu_conte.rs`, écrire `viser(conn, lecture_id, scene_id, u, v, uid)` et `passer_detail(conn, lecture_id, detail_id, uid)`, calqués sur `jeu_visite::viser` et `passer_point` :
  - jugement par `jeu_visite::distance("photo", largeur, hauteur, …)`, dans le repère du plan médian (research R6) ;
  - un essai manqué incrémente `scene_lecture.essais_manques` ;
  - « passer » exige `SEUIL_PASSER`, sinon 409 ;
  - u et v hors de [0, 1] : 400.
- [X] T020 [US1] Dans `B/src/services/jeu_conte.rs`, écrire `franchir(conn, lecture_id, scene_id, uid)` : scène courante, pari fait s'il existe, tous les détails trouvés ou passés, sinon 409 « Terminez d'abord cette scène ». Écrire aussi `terminer(conn, lecture_id, uid) -> (BilanConte, bool)`, en suivant `jeu_visite::terminer` :
  - toutes les scènes franchies, partie close (`jeu.partie.etat <> 'en_cours'`), sinon 409 ;
  - `bonnes`/`comptees` : réponses du quiz (`jeu.reponse` de la partie, `injouable` exclu) plus les détails (trouvé = bonne, passé = manqué) ;
  - `etoiles = jeu_tour::etoiles(bonnes, comptees)` ;
  - `paris_justes`/`paris_faits` lus dans `pari_lecture` ;
  - `premiere` = aucune lecture terminée avant celle-ci ;
  - primes `prime_conte` (clé `conte:{uid}:{conte}`) et `prime_etoile_conte` (clé `conte:{uid}:{conte}:{k}`), origine `conte` ;
  - bilan avec morale, proverbe (`culture.codimoi` de type proverbe, `groupe_ethnique` comme peuple), formule de clôture, variantes et crédits ;
  - rejouable sans créditer.
- [X] T021 [US1] Dans `B/src/services/jeu_conte.rs`, écrire `presentation(conn, slug, uid?)` → `ContePresentation`. Elle porte provenance, pays, relecture (`derniere_approbation`), `nombre_scenes`, `nombre_quiz` (servables de la série) et `ma_lecture`. Elle ne porte **ni scène ni crédit de décor**.
- [X] T022 [US1] Créer `B/src/handlers/jeu_conte.rs`, déclaré dans `B/src/handlers/mod.rs`. Il contient les routes membre du [contrat](contracts/api.md) : `commencer`, `scene`, `parier`, `viser`, `passer`, `franchir`, `terminer`, ainsi que `presentation` (publique, identité facultative : repérer l'extracteur facultatif utilisé par `handlers/jeu_visite.rs::presentation`). Chaque mutation tourne dans une transaction.

  Après le COMMIT de `terminer`, si `premiere` est vrai, noter l'action `jeu_conte_termine` et évaluer les badges, **exactement** comme `handlers/jeu_visite.rs` le fait pour `jeu_visite_terminee`. Puis appeler `jeu.noter_activite` comme les visites.
- [X] T023 [US1] Déclarer les routes dans `B/src/routes.rs`, dans le scope du jeu, à côté des visites (vers la ligne 808), littéraux d'abord :
  - `/contes/lectures/{lid}/scenes/{rang}` en GET ;
  - `/contes/lectures/{lid}/scenes/{scene}/{pari|viser|franchir}` en POST ;
  - `/contes/lectures/{lid}/details/{did}/passer` ;
  - `/contes/lectures/{lid}/terminer` ;
  - `/contes/{id}/lectures` en POST ;
  - `/contes/{slug}` en GET.
  `cargo build`, relancer, puis jouer le conte d'essai par `curl` jusqu'à `terminer` (vérifier deux `terminer` parallèles : une seule prime, quickstart 18).
- [X] T024 [P] [US1] Créer `F/composables/useContes.ts`. Types alignés sur le [contrat](contracts/api.md), fonctions `presentation`, `commencer`, `scene`, `parier`, `viser`, `passer`, `franchir`, `terminer`. Même base d'appel authentifié que `F/composables/useVisites.ts` (jeton en mémoire du store, jamais `localStorage`).
- [X] T025 [P] [US1] Créer `F/components/jeu/conte/SceneConte.vue`. Il reçoit la scène servie et émet `viser(u, v)` et `ouvrirPersonnage(id)`.
  - **Défilement** : conteneur à défilement horizontal natif ; les trois couches sont des `<img>` empilées ; `transform: translateX` du fond à `0.5 × scrollLeft` et de l'avant-plan à `1.3 ×`, recalculé dans `requestAnimationFrame` au défilement ; défilement aux flèches gauche et droite quand le conteneur a le focus.
  - **Personnages** : des boutons positionnés en `u, v` du plan médian, `echelle` et `miroir` appliqués, nom accessible.
  - **Visée** : un clic hors personnage est ramené au repère du plan médian, puis émis.
  - **Rendu** : repères des détails trouvés affichés ; `texte_alternatif` en `aria-label` de la scène ; sous `prefers-reduced-motion`, les couches défilent ensemble (FR-029).
  - **Médias** : `loading="eager"` pour la scène courante seulement.
- [X] T026 [P] [US1] Créer `F/components/jeu/conte/NarrationConte.vue`. Il affiche les fragments un à un : bouton « Suite », espace ou Entrée.
  - **Voix** : quand un fragment a `audio_url`, il est lu (élément `<audio>` unique, préférence son de `useSonsJeu` respectée) et le texte s'affiche en sous-titre.
  - **Langue d'origine** : bascule « Écouter en langue d'origine » quand `audio_langue_url` existe ; `texte_langue` s'affiche au-dessus du français.
  - **Échec** : un échec de chargement audio laisse le texte et la progression intacts.
  - **Accessibilité** : `aria-live="polite"` sur le texte courant.
  - **Événement** : il émet `fin-avant-pari` puis `fin` (research R4, R5).
- [X] T027 [P] [US1] Créer `F/components/jeu/conte/FichePersonnage.vue` (nom, nom en langue, trait, symbolique, silhouette, tradition ; fermeture par Échap, focus rendu au personnage) et `F/components/jeu/conte/SavezVous.vue` (texte, mot en langue et traduction, encart à la manière du griot).
- [X] T028 [P] [US1] Créer `F/components/jeu/conte/PariSuite.vue`. Il affiche la question du griot et 2 à 4 suites, au clavier 1 à 4 ou A à D, comme `CarteEpreuve` en mode immersif. Au choix, il appelle `parier` et affiche « Vous l'aviez deviné » ou « Le conte en a décidé autrement », puis la vraie suite. Il émet `revele(fragments_apres)`. Le ton ne pénalise jamais.
- [X] T029 [P] [US1] Créer `F/components/jeu/conte/ProvenanceConte.vue` : peuple, langue, pays, type de source et références, conteur, collecteur, date, licence du texte, contexte du récit, formules (avec leur version en langue), relecteur, qualité et date. Il sert sur la présentation et en panneau pendant la lecture (FR-006).
- [X] T030 [P] [US1] Créer `F/components/jeu/conte/BilanConte.vue`, sur le modèle de `F/components/jeu/visite/BilanVisite.vue` : étoiles, gain détaillé, « N suites devinées sur M », morale, proverbe, formule de clôture, liste des variantes (simple, la carte vient en US4), crédits, boutons « Revenir aux contes » et « Relire en veillée ».
- [X] T031 [US1] Créer `F/pages/activites/contes/[slug].vue`, en suivant `F/pages/activites/visites/[slug].vue` pour l'enchaînement et le jeu du quiz par les routes de partie.
  - **Présentation** (gabarit `africans`, en-tête SSR et Open Graph) : `ProvenanceConte`, « Commencer » (connexion demandée sinon), « Reprendre ».
  - **Lecture** (gabarit `africans-jeu`, `HudPartie` avec progression par scène) : formule d'ouverture dite par le griot → pour chaque scène, `SceneConte`, `NarrationConte`, `PariSuite` à la fin des fragments `avant_pari`, puis les fragments révélés, puis les détails (missions comme `MissionsArret`), puis `SavezVous`, puis « Scène suivante » (`franchir` et chargement de la seule scène suivante) → quiz (`CarteEpreuve` et `BarreAction` par la partie) → `terminer` → `BilanConte`.
  - **Quitter** : confirmation à la sortie ; à la reprise, la lecture continue à la scène courante.
- [X] T032 [US1] Jouer les scénarios 5 à 20 du [quickstart](quickstart.md) sur le conte d'essai, dont la lecture des échanges réseau (aucun secret, scénario 9) et la comparaison entre deux comptes (scénario 11). Corriger.

**Checkpoint** : US1 démontrable seule avec le conte d'essai.

---

## Phase 4 : User Story 2 — Écouter sans compte et trouver un conte (P1)

**Goal** : liste sur la carte, filtres, mode veillée ouvert à tous.

**Independent Test** : quickstart 3 et 4.

- [X] T033 [US2] Dans `B/src/services/jeu_conte.rs`, écrire `lister(conn, filtres, uid?)` → `{ par_pays, langues, contes }`. Il ne prend que les contes servables (`jeu.conte_servable`). Filtres facultatifs `region`, `pays` (ISO2, un conte multipays compte dans chacun de ses pays), `langue`. `mes_etoiles` = meilleure note du membre. Aucune requête par conte : agrégats en une requête, comme `jeu_visite::lister`.
- [X] T034 [US2] Dans `B/src/services/jeu_conte.rs`, écrire `veillee(conn, slug, rang, uid?)` → `SceneVeillee` (contrat). Il sert la scène entière : tous les fragments, `pari.vraie`, fiches, voix, crédits. Il ne sert **aucun détail**. Avec `rang = n + 1`, il sert la morale, le proverbe, la formule de clôture, les variantes et les crédits. Il est accessible si le conte est servable, sinon 404 (l'ouverture au membre qui a terminé vient en US4, T060).
- [X] T035 [US2] Dans `B/src/handlers/jeu_conte.rs`, ajouter les routes publiques `lister` et `veillee` (identité facultative). Les déclarer dans `B/src/routes.rs` : `/contes` en GET, `/contes/{slug}/veillee` en GET, **avant** `/contes/{slug}`. Vérifier par `curl` sans jeton qu'aucune ligne n'est écrite (quickstart 4).
- [X] T036 [P] [US2] Dans `F/composables/useContes.ts`, ajouter `lister(filtres)` et `veillee(slug, rang)`.
- [X] T037 [US2] Créer `F/pages/activites/contes/index.vue` (gabarit `africans`, `af-carnet`, SSR et Open Graph).
  - **Carte** : `CarteAfriqueValeurs` colorée par `par_pays` ; un clic sur un pays applique le filtre.
  - **Filtres** : région, pays et langue en paramètres de requête ; état vide rédigé (`EtatVide`).
  - **Liste** : cartes de conte (vignette, titre, peuple, pays, durée, étoiles du membre).
  - **Introduction** : une ligne sur la veillée, dans la voix du griot.
- [X] T038 [US2] Dans `F/pages/activites/contes/[slug].vue`, ajouter le **mode veillée**. C'est le bouton « Écouter la veillée » de la présentation, ouvert sans compte. Le défilement des scènes se fait par `veillee(slug, k)`, chargées une à une, avec `SceneConte` (sans visée ni détail), `NarrationConte` et `SavezVous`. Les paris ne sont pas posés : la suite est simplement racontée. La fin montre la morale, le proverbe, la formule de clôture et les variantes, puis l'invitation « Se connecter pour jouer » pour un visiteur.
- [X] T039 [US2] Dans `F/pages/activites/index.vue`, ajouter l'aperçu « Contes du terroir » (trois premiers contes et nombre total) sur le modèle exact du bloc « Visites guidées » (lignes 51 et suivantes), et l'entrée dans la navigation des activités là où « Visites guidées » apparaît (repérer par `grep -rn "visites" F/components/jeu F/components/layout`). Ajouter `/activites/contes` à `uafricas_frontend/server/routes/sitemap.xml.ts`.
- [X] T040 [US2] Jouer les scénarios 3 et 4 du [quickstart](quickstart.md).

**Checkpoint** : US1 et US2 constituent le MVP présentable.

---

## Phase 5 : User Story 3 — Publier un conte avec sa source et sa relecture (P2)

**Goal** : éditeur, médias, répertoire, dérivation du quiz, soumission, relecture, publication, retrait, signalements.

**Independent Test** : quickstart 24 à 36.

### Dérivation du quiz (R3)

- [X] T041 (Fait. La forme `conte_morale` exige 3 fausses morales : `tirer_distracteurs` en demande 3 ; avec 2, la forme ne produit rien.) [US3] Dans `B/src/services/jeu_derivation.rs`, ajouter 4 entrées à `FORMES`, module `contes`, `type_source` `conte`. Chaque requête ne lit que les contes `approuve` ou `publie`, non supprimés.
  - `conte_ordre_scenes` (ordre) : sources = contes d'au moins 4 scènes ; `elements` = 4 titres tirés en gardant leur ordre relatif (prendre les scènes 1, ⌈n/3⌉, ⌈2n/3⌉, n) ; énoncé « Remettez les scènes de « {titre} » dans l'ordre ».
  - `conte_paires_personnages` (paires) : personnages placés distincts du conte, 3 à 5, gauche = nom, droite = trait ; écarter un conte dont deux personnages ont le même trait.
  - `conte_morale` (choix) : bonne = `morale`, distracteurs = `morales_leurres`.
  - `conte_peuple_carte` (carte) : réponse = pays principal ; énoncé « D'où vient ce conte {peuple} ? » ; écarté sans pays principal.
  Explication = un extrait du contexte du récit ou de la morale. Ajouter la branche `contes` partout où les modules sont énumérés pour la revue (repérer par `grep -n '"codimoi"' B/src/services/jeu_derivation.rs B/src/handlers/admin/jeu.rs`). Vérifier sur `/admin/activites/revue` que la source « Contes » apparaît et que la dérivation crée les épreuves du conte d'essai.

### Transitions et gardes

- [X] T042 [US3] Dans `B/src/services/jeu_conte_relecture.rs`, écrire `manques_soumission(conn, id) -> Vec<ManqueSoumission>`, gardes du tableau « Transitions » du [data-model](data-model.md) :
  - 5 à 8 scènes ;
  - chaque scène a un fond, un crédit, un texte de remplacement et au moins un fragment ;
  - une scène à pari a des fragments des deux moments ; une scène sans pari n'a pas de fragment `apres_pari` ;
  - au plus 3 détails par scène ;
  - au moins un personnage placé dans le conte ;
  - provenance complète selon le type de source ;
  - pays ou région ;
  - au moins 2 leurres ;
  - un `proverbe_id` donné pointe sur un `culture.codimoi` de type proverbe.
  Écrire `soumettre`, qui renvoie 400 avec `{ manques }` ou passe le conte en `en_relecture`.
- [X] T043 [US3] Dans le même service, écrire `approuver(conn, id, relecteur, qualite, atteste)` et `renvoyer(conn, id, relecteur, qualite, motif)` :
  - permission `conte.relire` vérifiée par le handler ;
  - conte `en_relecture` exigé, sinon 409 ;
  - `atteste_non_sacre` vrai exigé pour approuver ;
  - relecteur ≠ `cree_par` sauf si `CONTE_AUTO_RELECTURE` (403) ;
  - ligne `relecture_conte` avec `jeu.empreinte_conte(id)` ;
  - transition `approuve` ou `brouillon`.
- [X] T044 [US3] Dans le même service, écrire :
  - `publier` : `approuve` exigé, dernière approbation = empreinte courante, sinon 409 « La relecture ne porte plus sur ce texte » ; au moins 3 servables par la même requête de série que T016, sinon 409 « Il faut au moins 3 questions jouables » ;
  - `retirer(id, motif, texte)` : depuis `approuve` ou `publie`. Avec `source`, supprimer du disque chaque `audio_url` et `audio_langue_url` du conte (chemins sous `uploads/jeu/contes/` seulement), puis vider ces colonnes et `credit_voix` ;
  - `remettre_en_relecture_si_publie(conn, id)` : appelée par toute écriture de contenu ; `publie` ou `approuve` → `en_relecture` (FR-038, R8).

### Back-office (API)

- [X] T045 (Fait. Pendant la relecture, le contenu est en lecture seule (409) : le relecteur approuve ce qu'il a lu.) [US3] Créer `B/src/handlers/admin/jeu_conte.rs`, déclaré dans `B/src/handlers/admin/mod.rs`, avec `AdminUtilisateur` et `verifier_permission!(admin, "jeu", "gerer")` sur chaque route (comme `handlers/admin/jeu.rs`). Routes de la section « Administration » du [contrat](contracts/api.md) :
  - liste, création (slug dérivé du titre par `handlers::media_emission::slug_unique` ou un utilitaire équivalent du jeu), lecture complète, modification, pays ;
  - scènes, ordre, fragments, placements, pari (le serveur **mélange** les suites avec `models::admin::jeu::melanger` et stocke `bonne_suite`), détails, variantes, épreuves liées ;
  - `soumettre`, `publier`, `retirer`, suppression (brouillon seulement).
  Toute écriture de contenu appelle `remettre_en_relecture_si_publie` dans la même transaction. Audit avec les codes du [data-model](data-model.md).
- [X] T046 [US3] Dans le même handler, `POST /api/admin/jeu/contes/medias`, en multipart `fichier` + `nature` :
  - `fond` → `fond_conte` ; `couche` → `couche_conte` ; `silhouette` → `silhouette_conte` ; `couverture` → `photo_et_vignette` ;
  - `audio` → `format_audio` = mp3, puis `audio::nettoyer_mp3` ;
  - écriture sous `uploads/jeu/contes/<uuid>.<ext>` (`create_dir_all`) ;
  - réponse `{ url, vignette_url?, largeur?, hauteur?, octets }`.
  Ajouter aussi `PUT` sur la scène, qui recalcule `poids_octets` depuis les tailles des fichiers des couches et renvoie `alerte_poids: true` au-delà de 450 Ko. Audit `MEDIA_CONTE_TELEVERSE`.
- [X] T047 [US3] Dans le même handler :
  - répertoire `GET/POST /personnages` et `PUT /personnages/{pid}`, avec slug unique et crédit exigé si silhouette (audit `PERSONNAGE_CONTE_MODIFIE`) ;
  - relecture `GET /relecture`, `POST /{id}/approuver`, `POST /{id}/renvoyer` avec `verifier_permission!(admin, "conte", "relire")` **à la place** de `jeu.gerer` ;
  - signalements `GET /signalements` et `POST /signalements/{id}/traiter`.
- [X] T048 [US3] Déclarer les routes admin dans `B/src/routes.rs`, dans le scope admin du jeu : `contes/medias`, `contes/personnages…`, `contes/relecture`, `contes/signalements…` et `contes/scenes/ordre` **avant** `contes/{id}…`. `cargo build`, relancer, vérifier par `curl` :
  - 403 sans `conte.relire` sur `/relecture` ;
  - 400 qui nomme les manques sur un brouillon vide ;
  - refus d'un PNG renommé en `.mp3`.
- [X] T049 [US3] Membre : dans `B/src/services/jeu_conte.rs` et `B/src/handlers/jeu_conte.rs`, ajouter `POST /api/jeu/contes/{id}/signaler` : motif dans la liste fermée, texte de 500 caractères au plus, 409 sur doublon, conte non retiré. Prévenir l'administration comme le fait le signalement d'épreuve (repérer la notification émise par `jeu.signalement_epreuve` dans `B/src/handlers/jeu.rs`). Déclarer la route.
- [x] T050 (Fait le 2026-12-03 après la fusion de la branche 024 dans la 027.) [US3] Règles du jeu : dans `B/src/handlers/admin/jeu.rs` et le modèle des règles, exposer `prime_conte` et `prime_etoile_conte`. Dans `F/composables/useAdminJeu.ts` et `F/pages/admin/activites/regles.vue`, ajouter les deux champs. **À faire seulement après la fusion de la 024** (même raison que la tâche T008 reportée de la 023) ; en attendant, le service lit déjà `jeu.regles`.

### Back-office (interface, daisyUI)

- [X] T051 [P] [US3] Créer `F/composables/useAdminContes.ts` (base `useAdmin` et `adminFetch`, envoi de fichier sans en-tête JSON forcé) : toutes les routes admin et de relecture du [contrat](contracts/api.md).
- [X] T052 [P] [US3] Créer `F/components/admin/contes/FormulaireProvenance.vue`. Champs de la provenance, avec affichage conditionnel par type de source : collecte orale → conteur, collecteur, date, case « consentement recueilli par écrit » ; réécriture → auteur et références ; archive → références. Licence en liste fermée. Formules et leur version en langue. Pays avec un principal, région de repli. Morale, leurres, choix d'un proverbe Codimoi par recherche.
- [X] T053 [P] [US3] Créer `F/components/admin/contes/PlacementScene.vue`. Il affiche les trois couches à l'échelle. Un clic pose le personnage sélectionné, ou un détail en mode « détail ». Les éléments posés se déplacent par glisser. L'échelle et le miroir se règlent par personnage. Pour un détail, un curseur de tolérance dessine la zone couverte, avec libellé, indice, indice renforcé et explication.
- [X] T054 [US3] Créer `F/components/admin/contes/EditeurScene.vue`. Il permet :
  - le téléversement des trois couches et l'alerte de poids ;
  - le titre, le texte de remplacement et le crédit du décor ;
  - les fragments ordonnés (texte, moment, transcription, voix française et en langue avec crédit et licence) ;
  - le pari (question, suites, vraie ; affiché dans l'ordre saisi, le serveur mélange) ;
  - le « Le saviez-vous ? » ;
  - `PlacementScene` intégré.
- [X] T055 [P] [US3] Créer `F/components/admin/contes/RepertoirePersonnages.vue` : liste, création et modification, silhouette, crédit. Un avertissement indique que modifier le nom ou le trait renvoie en revue les épreuves « paires » qui les portent.
- [X] T056 [US3] Créer les pages admin :
  - `F/pages/admin/activites/contes/index.vue` : liste avec état, badges « à relire », « servable », nombre d'épreuves servables, signalements ouverts ; création ;
  - `F/pages/admin/activites/contes/[id].vue` : onglets Provenance, Scènes (réordonnables), Variantes, Quiz (épreuves dérivées avec lien vers la revue, épreuves liées), Relectures (journal) ; actions Prévisualiser (veillée), Soumettre (affiche la liste des manques), Publier, Retirer (motif, avertissement sur la suppression des voix pour « source ») ;
  - `F/pages/admin/activites/contes/relecture.vue` : file des contes en relecture, lecture complète en veillée, formulaire de décision (qualité, attestation, motif).
  Ajouter les entrées dans la navigation admin des activités. La page de relecture n'est visible qu'avec `conte.relire`.
- [X] T057 [US3] Dans `F/pages/admin/activites/signalements.vue`, ajouter la section « Contes » (motif, texte, membre, date, « traité », lien vers le conte). Dans `F/pages/activites/contes/[slug].vue`, ajouter le bouton « Signaler » (modale sur le modèle de `F/components/jeu/SignalerEpreuve.vue`, motifs du contrat).
- [X] T058 (Fait par `recette_admin_contes.py` : 39 vérifications sur 39, plus l'éditeur, la relecture et les signalements au navigateur. Non vérifié : le téléversement d'une vraie voix MP3, faute de ffmpeg dans le conteneur local.) [US3] Jouer les scénarios 24 à 36 du [quickstart](quickstart.md), dont la vérification des fichiers servis (`exiftool` sans sortie, WebP avec transparence) et les lignes d'audit.

---

## Phase 6 : User Story 4 — Carnet de contes et variantes (P3)

**Goal** : carnet dans « Mes activités », variantes sur la carte, veillée d'un conte terminé.

**Independent Test** : quickstart 21.

- [X] T059 [US4] Dans `B/src/services/jeu_conte.rs` et `B/src/handlers/jeu_conte.rs`, ajouter `GET /api/jeu/contes/carnet` : par conte terminé, `MAX(etoiles)`, `MIN(terminee_at)`, morale, peuple, vignette, `retire` et `retire_source` (`motif_retrait = 'source'`). Il inclut les contes retirés depuis (FR-040). Déclarer `/contes/carnet` **avant** `/contes/{slug}`.
- [X] T060 (Fait en avance dans `veillee` : la requête ouvre aussi le conte au membre qui l'a terminé.) [US4] Dans `veillee` (T034), ouvrir aussi le conte au membre connecté qui l'a terminé, même modifié depuis et donc non servable, tant qu'il n'est pas retiré.
- [X] T061 (Fait en avance : `VariantesConte` est déjà monté dans le bilan et la fin de veillée.) [P] [US4] Créer `F/components/jeu/conte/VariantesConte.vue` : liste des variantes (peuple, ce qui change, source) et `CarteAfriqueValeurs` qui met en évidence les pays du conte et de ses variantes, avec une légende. L'utiliser dans `BilanConte` et à la fin de la veillée, à la place de la liste simple.
- [X] T062 (Fait. Le carnet est monté dans `mon-compte/activites.vue` ; les arrondis `rounded-[10px]` de la page, relevés par l'audit, ramenés à `rounded-lg`. L'étoile vide `farStar` ajoutée au plugin FontAwesome.) [P] [US4] Créer `F/components/jeu/conte/CarnetContes.vue` : entrées dessinées dans le style « Carnet de route », mention « retiré à la demande de la source », lien vers la veillée, état vide rédigé. L'intégrer dans `F/pages/mon-compte/activites.vue` à côté du carnet des visites s'il existe.
- [X] T063 (Fait : carnet par l'API, avec une lecture temporaire sur un conte retiré « source » pour la mention, puis supprimée ; carnet et carte des variantes vus au navigateur.) [US4] Jouer le scénario 21 du [quickstart](quickstart.md).

---

## Phase 7 : Contenu de départ (R12)

- [x] T064 Écrire `B/doc/bd/seeds/outils/contes_contenu.json`. Il contient les 3 contes (Anansi et la boîte aux histoires, Akan ; un conte d'Abunuwasi, Swahili ; un conte de Kalulu, Chewa et Bemba), **réécrits pour UAfricas**, avec :
  - la provenance complète ;
  - les sources de la trame, citées une par une : archives du domaine public ou sources libres, avec URL ; aucune version protégée recopiée ;
  - 6 scènes chacun (fragments, paris, détails, « Le saviez-vous ? ») ;
  - les personnages du répertoire (dont Leuk et Bouki pour la variante wolof) ;
  - les variantes, la morale, les leurres et le proverbe Codimoi correspondant s'il existe dans le seed 017.
  Le nom et la qualité du relecteur sont laissés en valeurs à remplir, et le générateur refuse de produire le SQL tant qu'ils sont vides. **Les textes sont à valider par le client avant l'étape T067.**
- [x] T065 [P] Créer les décors et silhouettes provisoires sous `P/medias-contes/` : SVG dessinés pour UAfricas dans le style théâtre d'ombres (aplats, motifs textiles), rastérisés en PNG par un script `B/doc/bd/seeds/outils/rasteriser_contes.py` (cairosvg ou Chrome sans interface, déjà utilisé localement). Les inscrire dans `catalogue.json` et `LICENCES.md` comme « provisoire, UAfricas, CC BY-SA ».
- [x] T066 Écrire `B/doc/bd/seeds/outils/generer_020_contes.py`, sur le modèle de `generer_017_codimoi.py`, qui produit `B/doc/bd/seeds/020_jeu_contes.sql`. Le SQL est idempotent, sans UUID en dur : les pays sont résolus par code ISO, les personnages et contes par slug, le proverbe par son contenu. Les suites des paris sont **mélangées** à la génération. Les contes sont posés `approuve`, avec une relecture qui porte `jeu.empreinte_conte(id)` calculée **dans** le SQL après insertion. Écrire aussi `B/doc/bd/seeds/020_jeu_contes.sh <conteneur>`, qui copie et réencode les médias vers `uploads/jeu/contes/` sous des noms opaques, comme `016_afripulse_contenu.sh`.
- [x] T067 Appliquer le seed 020 deux fois en local (quickstart 2), dériver et revoir les épreuves Contes sur `/admin/activites/revue`, puis publier les 3 contes depuis le back-office. Retirer le conte d'essai (T015) de la base locale. Ajouter le seed 020 à la section « Seeds » de `CLAUDE.md`, avec son ordre d'application.
  > **Écarts (2026-12-03)** :
  > - Contes retenus : Anansi (Rattray 1930, conte 17, vérifié sur archive.org), « Le singe et le requin » (Steere 1870, vérifié sur Wikisource) à la place d'Abunuwasi, et Unanana (Callaway 1868 via Werner 1933) à la place de Kalulu, faute de source libre vérifiable pour ces deux-là. La source primaire d'Unanana reste **à confirmer** (marquée dans `references_sources`). Pas de proverbe Codimoi pour Anansi.
  > - Décors et silhouettes : SVG provisoires servis tels quels depuis `public/medias-contes/`, sans rastérisation PNG ni script `020_jeu_contes.sh` (rien à réencoder ; un vrai décor passera par l'éditeur et ses réencodages).
  > - Seed généré avec un relecteur local de remplacement : **à régénérer avec le nom et la qualité du référent culturel avant la production**. Les textes restent à valider par le client.

---

## Phase 8 : Polish & transverse

- [X] T068 (Fait au clavier : focus sur le titre à chaque scène, flèches gérées par la scène, Échap consommé par `AfricansModale`. VoiceOver non testé, voir `recette.md`.) [P] Accessibilité (SC-007) : parcourir un conte entier au clavier seul, puis avec VoiceOver (défilement, fiche, pari, visée, scène suivante, quiz). Corriger le focus, `aria-live` et les libellés.
- [X] T069 (Fait par mesure du poids et calcul : le navigateur intégré ne bride pas le réseau. Budget abaissé de 450 à 200 Ko par scène.) [P] Performance 3G (SC-002) : mesurer en « Slow 3G » la scène 1 et une scène suivante d'un conte de départ. Vérifier que la scène suivante n'est pas téléchargée avant le franchissement et que la liste ne charge aucune couche. Ajuster la qualité JPEG ou le préchargement.
- [X] T070 [P] Lancer `bash .claude/skills/africans-interface/audit-cliches.sh` sur `F/components/jeu/conte/` et `F/pages/activites/contes/`, et corriger ce qu'il relève.
- [X] T071 [P] Mettre à jour `CLAUDE.md` :
  - une ligne d'index « Recent Changes » : migration 52, `services/{jeu_conte,jeu_conte_relecture,audio}.rs`, `handlers/{jeu_conte,admin/jeu_conte}.rs`, `useContes`, `useAdminContes`, `components/jeu/conte/*`, pages ;
  - `useContes` et `useAdminContes` dans la liste des composables ;
  - « Aucune dépendance nouvelle » dans « Active Technologies ».
- [X] T072 (Fait : `recette.md`.) Jouer le [quickstart](quickstart.md) complet (36 scénarios) et consigner les résultats, ainsi que ce qui n'a pas pu être vérifié, dans `specs/027-contes-du-terroir/recette.md`.

---

## Dependencies & Execution Order

- **Setup (T001–T003)** : immédiat.
- **Foundational (T004–T014)** : bloque toutes les stories. T004 → T005 → T006 → T007 → T008 se suivent (même fichier, puis application). T009, T010, T011 et T013 sont parallèles entre eux. T012 précède T014.
- **US1 (T015–T032)** : après la Phase 2. T016 → T017 → T018 → T019 → T020 → T021 (même fichier). T022 → T023. T024 à T030 sont parallèles entre eux et avec le backend, une fois le contrat figé. T031 attend T024 à T030 et T023.
- **US2 (T033–T040)** : après la Phase 2 ; elle partage `jeu_conte.rs` avec US1, donc elle se fait après T021 pour éviter les conflits. T038 étend la page de T031.
- **US3 (T041–T058)** : après la Phase 2. Elle ne dépend pas d'US1 côté backend, mais T044 réutilise la requête de série de T016. T050 attendait la fusion de la 024 (faite).
- **US4 (T059–T063)** : après US1 (lectures terminées) et T034.
- **Contenu (T064–T067)** : T064 et T065 dès le départ, en parallèle (pas de code). T066 attend T004 à T008. T067 attend US3 (dérivation, publication).
- **Polish (T068–T072)** : en dernier.

### Parallèle, par story

- **US1** : T024, T025, T026, T027, T028, T029 et T030 en même temps (un fichier chacun), pendant que T016 à T023 avancent côté backend.
- **US3** : T051, T052, T053 et T055 en même temps ; T041 (dérivation) en parallèle des transitions T042 à T044.
- **US4** : T061 et T062 en même temps.
- **Contenu** : T064 (rédaction) et T065 (dessins) peuvent commencer dès maintenant, en dehors du code.

## Implementation Strategy

1. **MVP = Phases 1, 2, 3 et 4** (US1 et US2). Avec le conte d'essai, un membre vit une veillée complète et un visiteur l'écoute sans compte. C'est démontrable au client avant tout back-office.
2. **Ensuite US3**, pour que l'équipe éditoriale et les relecteurs produisent les contes sans développeur.
3. **US4 et contenu de départ** pour le lancement public. **Le lancement en production attend deux décisions du client** : les relecteurs désignés, et la validation des 3 textes.
4. Commiter à chaque phase sur `027-contes-du-terroir`, dans le worktree, et ne jamais changer de branche dans le dossier principal.
