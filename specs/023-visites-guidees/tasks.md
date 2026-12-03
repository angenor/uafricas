# Tasks: Visites guidées de sites africains

**Input** : documents de conception sous `specs/023-visites-guidees/` : [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md) (R1–R10), [data-model.md](data-model.md), [contracts/api.md](contracts/api.md) et [quickstart.md](quickstart.md).

**Tests** : la spec n'en demande pas, et le projet n'a pas de suite automatisée (CLAUDE.md). La vérification passe par la recette [quickstart.md](quickstart.md) (scénarios 1 à 22), `cargo check` dans le conteneur `uafricas_rust`, et le navigateur intégré en local.

**Abréviations** : `B/` = `uafricas_backend/`, `F/` = `uafricas_frontend/app/`, `P/` = `uafricas_frontend/public/`.

**Règles transverses à toutes les tâches** :
- Français accentué partout (code, commentaires, UI, erreurs) ; noms de fichiers `[a-z0-9_-]`.
- Aucune position de point (`u`, `v`), aucun libellé ni explication de point non trouvé, aucune tolérance, aucun crédit d'arrêt non résolu ne part vers le membre (FR-007, research R7–R8).
- Tout gain passe par `services::jeu::crediter` avec une clé d'idempotence ; aucun point d'engagement (H2).
- Pages publiques et de jeu : Tailwind v4 pur ; back-office : daisyUI.
- Backend : relancer le binaire du conteneur après `cargo build` (le processus courant ne se recompile pas seul).

## Format : `[ID] [P?] [Story] Description`

- **[P]** : la tâche peut s'exécuter en parallèle (fichiers différents, aucune dépendance sur une tâche non terminée).
- **[Story]** : la user story servie (US1 à US4).

---

## Phase 1 : Setup

- [x] T001 Ajouter `@photo-sphere-viewer/core`, `@photo-sphere-viewer/markers-plugin`, `@photo-sphere-viewer/gyroscope-plugin` et `three` (versions publiées depuis plus de deux semaines, épinglées) dans `uafricas_frontend/package.json` via `corepack pnpm add`, et vérifier que `corepack pnpm build` passe sans les importer nulle part encore (research R1).
- [x] T002 [P] (Fait à l'écriture, convention du projet : `create_dir_all` dans le handler de téléversement, T033.) Créer le dossier `B/uploads/jeu/visites/` au démarrage s'il manque, à côté des autres dossiers d'upload du jeu (repérer où `uploads/jeu/images` est créé dans `B/src/main.rs` ou `B/src/config.rs` et suivre le même chemin).

---

## Phase 2 : Foundational (bloque toutes les stories)

**But** : schéma, élargissements du socle de jeu, réencodage des panoramas, modèles.

- [x] T003 Écrire `B/doc/bd/schemas/47_jeu_visites.sql`, additive et idempotente, en `BEGIN … COMMIT`, exactement selon [data-model.md](data-model.md) : tables `jeu.visite`, `jeu.arret_visite`, `jeu.point_interet`, `jeu.tentative_visite`, `jeu.arret_tentative`, `jeu.point_tentative` avec tous leurs CHECK et index partiels ; `ck_partie_cadre` élargi à `'visite'` (repartir de la liste de `45_jeu_mini_jeux.sql` : `'libre','entrainement','defi','duel','fil','pose','etape','mystere'`) ; `ck_gain_origine` élargi à `'visite'` (repartir de `…,'tour','puzzle'`) ; `jeu.regles.prime_visite` (défaut 50) et `prime_etoile_visite` (défaut 20) avec CHECK ≥ 0 ; règle d'engagement `jeu_visite_terminee` à 0 point et badges `visiteur_1`, `visiteur_10`, `visiteur_25` en recopiant la forme exacte du bloc `jeu_tour_pays_reussi` de `44_jeu_tour_afrique.sql`. En-tête : « Suppose 37, 38, 44, 46 ».
- [x] T004 Ajouter `\ir schemas/47_jeu_visites.sql` dans `B/doc/bd/schema.sql` à sa place numérique (entre 46 et 48, que l'autre session a ajouté), puis appliquer la migration en local : `docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 < …/47_jeu_visites.sql`, deux fois (idempotence).
- [x] T005 [P] Ajouter `pub fn panorama_et_vignette(bytes: &[u8]) -> Result<(Vec<u8>, Vec<u8>, u32, u32), ErreurValidationPhoto>` dans `B/src/services/image_validation.rs` sur le modèle de `photo_et_vignette` : signature JPEG/PNG/WebP, entrée ≤ 30 Mo, rapport largeur/hauteur = 2 à ±2 % (nouvelle variante d'erreur `ProportionsPanorama { largeur, hauteur }` avec message « un panorama doit être deux fois plus large que haut (reçu L × H) »), réduction à 4096 px de large, JPEG qualité 85 sans métadonnées, vignette 480 px ; renvoie aussi les dimensions servies. Faire renvoyer les dimensions par un petit utilitaire pour `photo_et_vignette` aussi (sans changer sa signature publique : nouvelle fonction `dimensions_jpeg`).
- [x] T006 [P] Créer `B/src/models/jeu_visite.rs` (et le déclarer dans `B/src/models/mod.rs`) : `VisiteRow`, `ArretRow`, `PointRow`, `TentativeRow` (FromRow, avec une `const …_COLONNES` par table, convention `EPREUVE_COLONNES`) ; DTO sérialisés du [contrat](contracts/api.md) : `VisiteListe`, `VisitePresentation`, `EtatTentative`, `ArretCourant`, `PointServi` (champs `libelle`, `explication`, `u`, `v` en `Option` + `skip_serializing_if`), `CreditArret`, `ResultatVisee`, `BilanVisite`, `Tampon`, et les DTO admin (`VisiteAdmin`, `ArretAdmin`, `PointAdmin`, corps de création/modification).
- [x] T007 Dans `B/src/services/jeu.rs`, ajouter `"visite"` au `matches!(partie.cadre.as_str(), "pose" | "etape" | "mystere")` qui réserve le gain à la découverte (vers la ligne 700), et une branche `"visite" => {}` (clôture neutre : ni étoiles ni prime) à côté de `"etape" => cloturer_etape(…)` (vers la ligne 830). Lire le `match` pour vérifier qu'aucune autre branche n'attend un cadre exhaustif.
- [ ] T008 (Reporté : `admin/jeu.rs` est en cours de modification par la feature 024 ; le service lit déjà `prime_visite` et `prime_etoile_visite` dans `jeu.regles`.) Dans `B/src/handlers/admin/jeu.rs` (lecture/écriture des règles) et le modèle des règles, exposer `prime_visite` et `prime_etoile_visite` (FR-015) ; dans `F/composables/useAdminJeu.ts` et l'écran des règles du jeu existant, ajouter les deux champs.
- [x] T009 `cargo check` dans le conteneur `uafricas_rust` : zéro erreur.

**Checkpoint** : schéma en place, socle élargi, rien de visible encore.

---

## Phase 3 : User Story 1 — Faire une visite guidée (P1) 🎯 MVP

**Goal** : un membre joue une visite de bout en bout : introduction, arrêts (photo puis panorama), points d'intérêt jugés par le serveur, quiz par le moteur existant, fin avec étoiles, primes idempotentes et tampon.

**Independent Test** : avec une visite semée à la main (T010) de 3 arrêts, 2 points, 1 quiz : quickstart scénarios 4 à 13.

### Backend

- [x] T010 [US1] Écrire un seed de développement jetable `B/doc/bd/seeds-locaux/93_seed_local_visite_essai.sql` (idempotent, sans UUID en dur) : une visite publiée « Île de Gorée — essai » sur le site Gorée existant, 3 arrêts photo pointant sur `/uploads/jeu/medias-libres/<uuid de sn-ile-de-goree>.jpg` (lire le nom opaque dans `B/doc/bd/seeds/014_jeu_medias_libres.tsv`), 2 points, 1 épreuve liée prise parmi celles du seed 014 ; crédits complets. Il sert à développer US1 avant le contenu définitif (T030).
- [x] T011 [US1] Créer `B/src/services/jeu_visite.rs` (déclaré dans `B/src/services/mod.rs`) avec la lecture d'état : `etat_tentative(conn, tentative_id, utilisateur_id) -> EtatTentative` qui calcule arrêt courant (premier non franchi), statut de chaque point (`a_trouver`/`trouve`/`passe`, positions et textes seulement si traité), `essais_manques`, `indice_renforce_dispo` (≥ 5 et texte présent), `passer_dispo` (≥ 10), état du quiz (présent/servi/répondu, lu dans `jeu.reponse` de la partie au rang de l'arrêt), `resolu`, et `credit` seulement si résolu (research R4, R7, R8). Une seule requête par niveau, pas de N+1.
- [x] T012 [US1] Dans `B/src/services/jeu_visite.rs`, `ouvrir_ou_reprendre(conn, visite_id, uid)` : visite publiée et non supprimée, sinon 404 ; reprend la tentative `en_cours` (index unique partiel) ou en crée une ; si la visite a des épreuves liées jouables, crée la partie `cadre = 'visite'` avec la série ordonnée des épreuves des arrêts (lire comment `services::jeu_tour` crée la partie d'une étape et faire pareil, `nombre_epreuves` = nombre de quiz) ; mémorise le rang de chaque arrêt dans la série (ordre des arrêts à quiz). Course à la création : `INSERT … ON CONFLICT DO NOTHING` puis relecture.
- [x] T013 [US1] Dans `B/src/services/jeu_visite.rs`, `viser(conn, tentative_id, arret_id, uid, u, v)` sous `SELECT … FOR UPDATE` de la ligne `arret_tentative` (créée au besoin) : vérifie propriétaire, tentative `en_cours`, arrêt courant, `u, v ∈ [0, 1]`, essais manqués < 10 (sinon 409) ; distance selon la nature (research R2 : grand cercle en degrés pour un panorama avec cap = (u − 0,5)·360, inclinaison = (0,5 − v)·180 ; euclidienne en % de largeur pour une photo avec v ramené par hauteur/largeur) ; retient le point non traité le plus proche dans sa tolérance ; écrit `point_tentative (trouve)` ou incrémente `essais_manques`. Fonction de distance isolée et commentée, avec ses cas limites (raccord ±180°, pôles).
- [x] T014 [US1] Dans `B/src/services/jeu_visite.rs`, `passer_point` (exige `essais_manques ≥ 10` sur l'arrêt, point non traité → `passe`), `servir_quiz` (arrêt courant, points obligatoires traités, sinon 409 ; si déjà servi, renvoie la même présentation ; sinon appelle `services::jeu::suivante` sur la partie de la tentative ; épreuve plus servable → la déclarer injouable par la fonction existante et marquer l'arrêt sans quiz pour cette tentative) et `franchir` (arrêt résolu sinon 409 ; écrit `franchi_at`).
- [x] T015 [US1] Dans `B/src/services/jeu_visite.rs`, `terminer(conn, tentative_id, uid) -> BilanVisite` sous `FOR UPDATE` de la tentative : si déjà `terminee`, relit le bilan sans rien créditer ; sinon exige tous les arrêts non supprimés franchis et la partie terminée (la clore si sa dernière réponse est donnée), calcule `bonnes`/`comptees` (points obligatoires non supprimés trouvés ; quiz justes ; injouables exclus ; passé = non trouvé ; rien de compté ⇒ 3 étoiles) puis `etoiles` par `crate::services::jeu_tour::etoiles` ; écrit la tentative ; crédite `visite:{uid}:{visite}` (`regles.prime_visite`) si première complétion et `visite:{uid}:{visite}:{k}` pour k ≤ étoiles (`regles.prime_etoile_visite`), `origine = 'visite'`, `reference_id = visite_id` ; renvoie crédits de tous les arrêts et lien du site. Après le COMMIT (dans le handler) : action d'engagement `jeu_visite_terminee` à 0 point et évaluation des badges, comme le fait le Tour pour `jeu_tour_pays_reussi`.
- [x] T016 [US1] Créer `B/src/handlers/jeu_visite.rs` (déclaré dans `B/src/handlers/mod.rs`) : `POST /api/jeu/visites/{id}/tentatives`, `POST /api/jeu/visites/tentatives/{tid}/arrets/{arret}/viser|quiz|franchir`, `POST …/points/{pid}/passer`, `POST /api/jeu/visites/tentatives/{tid}/terminer` ; compte requis (même extracteur que `handlers/jeu_tour.rs`), réponses `ApiResponse`, erreurs françaises ; transaction par requête.
- [x] T017 [US1] Déclarer ces routes dans `B/src/routes.rs` dans le scope `/jeu`, en plaçant les segments littéraux (`/visites/tentatives/…`) AVANT `/visites/{id}/…` (piège de capture déjà rencontré, CLAUDE.md feature 009). `cargo build`, relancer le backend, vérifier par `curl` qu'une visée renvoie bien `{ trouve: false }` sans position.

### Frontend

- [x] T018 [P] [US1] Créer `F/composables/useVisites.ts` : interfaces TS calquées sur les DTO de T006 et fonctions `commencer(visiteId)`, `viser(tid, arret, u, v)`, `passer(tid, arret, pid)`, `servirQuiz(tid, arret)`, `franchir(tid, arret)`, `terminer(tid)` (même client authentifié que `useJeu`, `messageErreurJeu` pour les erreurs).
- [x] T019 [P] [US1] Créer `F/components/jeu/visite/PhotoExplorable.vue` : `<img>` plein cadre, agrandissement (molette, pincement, boutons +/−), déplacement au doigt, réticule central déplaçable au clavier (flèches) et visée par Entrée ou clic ; émet `viser { u, v }` en coordonnées de l'image source (tenir compte du zoom, du décalage et de `object-contain`) ; affiche les repères des points trouvés (props `points` avec `u, v`) ; `alt` = texte de remplacement ; `prefers-reduced-motion` respecté.
- [x] T020 [P] [US1] Créer `F/components/jeu/visite/VisionneusePanorama.vue` sous `<ClientOnly>` : import dynamique de `@photo-sphere-viewer/core`, `markers-plugin`, `gyroscope-plugin` dans `onMounted`, `destroy()` au démontage ; vue de départ depuis `vue_u/vue_v` ; clic → `viser { u, v }` (convertir cap/inclinaison de l'évènement en u, v) ; marqueurs HTML (`aria-label`) pour les points trouvés ; bouton « Activer le mouvement » qui demande la permission (iOS) et n'active le gyroscope qu'après (FR-019) ; navigation clavier (flèches = orienter, Entrée = viser le centre) ; repli `PhotoExplorable` si WebGL indisponible ou si le chargement échoue.
- [x] T021 [US1] Créer `F/components/jeu/visite/VueArret.vue` (choisit `VisionneusePanorama` ou `PhotoExplorable` selon `nature`) et `F/components/jeu/visite/MissionsArret.vue` (liste des indices avec état, compteur d'essais, indice renforcé, bouton « Passer ce détail » quand disponible, explication révélée ; retour « Cherchez encore » sur une visée ratée ; annonces `aria-live`).
- [x] T022 [US1] Créer `F/components/jeu/visite/BilanVisite.vue` sur le modèle de `jeu/ludique/EcranFin` : étoiles, gain détaillé (complétion + étoiles), tampon du site, crédits de tous les arrêts (auteur · licence · lien), boutons « Préparer un vrai voyage » (fiche du site) et « Revoir en explorateur ».
- [x] T023 [US1] Créer `F/pages/activites/visites/[slug].vue` (`layout: false`, `NuxtLayout name="africans-jeu"`, middleware auth pour jouer) : écran de présentation (`GET /api/jeu/visites/{slug}`, introduction du griot, durée, arrêts, « Commencer » ou « Reprendre ») puis partie : `JeuHudPartie` réutilisé (une case par arrêt, `issues` dérivées des statuts), `VueArret` + `MissionsArret`, narration du griot, quiz par `JeuCarteEpreuve immersif` + `JeuBarreAction` avec la présentation renvoyée par `servirQuiz` et la réponse par la route existante `useJeu().repondre(partieId, rang, …)`, crédit de l'arrêt affiché quand `resolu`, `JeuBarreAction` en « Continuer » pour franchir, puis `terminer` et `BilanVisite`. Sons via `useSonsJeu` (trouvé = `juste`, raté = `faux`, fin = `fin`). Quitter avec confirmation (la tentative reste en cours).
- [x] T024 [US1] Vérifier en local avec la visite d'essai (T010) les scénarios 4 à 13 du [quickstart](quickstart.md), dont l'inspection réseau du scénario 5 (aucune position avant trouvaille) et la double requête du scénario 12 (`SELECT cle_idempotence, count(*) FROM jeu.gain WHERE origine = 'visite' GROUP BY 1`).

**Checkpoint** : US1 jouable de bout en bout sur une visite d'essai.

---

## Phase 4 : User Story 2 — Trouver une visite (P1), avec le contenu de départ

**Goal** : liste publique sur carte d'Afrique, filtres, bouton « Visiter » sur la fiche du site, et les 6 visites de départ (SC-008).

**Independent Test** : quickstart scénarios 1 à 3, puis les 6 visites jouables.

- [ ] T025 [US2] (Backend fait le 2026-12-03 : liste, présentation, `GET /api/jeu/sites/{site_id}/visite` ; reste la vérification des scénarios 1–3.) Dans `B/src/services/jeu_visite.rs` et `B/src/handlers/jeu_visite.rs` : `GET /api/jeu/visites` (filtres `pays`, `region`, `difficulte` ; `par_pays` ; `mes_etoiles` si connecté, extracteur facultatif comme `GET /api/jeu/fil`), `GET /api/jeu/visites/{slug}` (présentation SANS média d'arrêt, point ni crédit ; `ma_tentative`, `terminee`), `GET /api/opportunite-afrique/sites/{site_id}/visite` ; région par la même table pays → région que le catalogue de jeu (voir comment `jeu_tour`/`pose` résout les zones) ; routes déclarées dans `B/src/routes.rs` (lecture publique).
- [x] T026 [P] [US2] Ajouter `lister(filtres)`, `presentation(slug)` et `visiteDuSite(siteId)` dans `F/composables/useVisites.ts`.
- [ ] T027 [US2] Créer `F/pages/activites/visites/index.vue` (gabarit `africans`, SSR, Open Graph) : `CarteAfriqueValeurs` colorée par `par_pays` (clic = filtre pays), filtres région et difficulté, liste de cartes (vignette, titre, pays, durée, difficulté, étoiles du membre), état vide rédigé ; « Commencer » sans compte → `/login?redirect=…` (FR-016).
- [ ] T028 [US2] Ajouter le bouton « Visiter le site » dans `F/pages/opportunite-afrique/[id]/sites/[itemId].vue` quand `visiteDuSite` renvoie un slug (FR-023), et l'entrée « Visites guidées » sur `F/pages/activites/index.vue` (rangée « Jouer seul » et rail, dans le style existant de la page).
- [ ] T029 [US2] Collecter 2 photos supplémentaires par site photo (Lalibela, Grand Zimbabwe, Djenné, Tombouctou, île de Gorée : 10 au total) sur Wikimedia Commons, licence vérifiée fichier par fichier par l'API `imageinfo/extmetadata` (domaine public, CC0, CC BY, CC BY-SA seulement), 1 600 px de large, dans `P/medias-jeu/sites/` ; compléter `P/medias-jeu/catalogue.json` et `P/medias-jeu/LICENCES.md` (même format que le 2026-12-03). User-Agent générique, aucune donnée personnelle.
- [ ] T030 [US2] Écrire `B/doc/bd/seeds/015_jeu_visites_depart.tsv` (fichier source → nom opaque `uuid5`, espace de noms distinct de 014), `015_jeu_visites_depart.sh` (copie du modèle 014 : `docker cp`, ffmpeg sans métadonnées vers `uploads/jeu/visites/`, idempotent) et `015_jeu_visites_depart.sql` (idempotent, sans UUID en dur, `BEGIN … COMMIT`) : crée s'ils manquent les sites Lalibela, Grand Zimbabwe, Grande mosquée de Djenné, Tombouctou, Montagne de la Table (fiche pays résolue par `code_iso2`, coordonnées, description) ; 6 visites publiées (Gorée, Lalibela, Grand Zimbabwe, Djenné, Tombouctou, montagne de la Table et péninsule du Cap avec les 3 panoramas `za-*`) de 3 à 4 arrêts chacune, ≥ 2 points d'intérêt placés et vérifiés à l'œil (u, v, tolérance), 1 à 2 épreuves `saisie` propres au site (`etat = 'jouable'`, explication) liées aux arrêts ; crédits complets tirés du catalogue ; garde `DO $$` qui échoue si une visite publiée a un arrêt sans crédit. En-tête au format du seed 014.
- [ ] T031 [US2] Appliquer 015 en local (`.sh` puis `.sql`, deux fois pour l'idempotence), supprimer la visite d'essai de T010 et son fichier `93_seed_local_visite_essai.sql`, puis jouer les scénarios 1 à 3 et parcourir les 6 visites (SC-008).

**Checkpoint** : MVP présentable (US1 + US2, 6 visites).

---

## Phase 5 : User Story 3 — Créer une visite (P2)

**Goal** : back-office complet : visites, arrêts, téléversement, placement des points, publication gardée, audit.

**Independent Test** : quickstart scénarios 18 à 21.

- [ ] T032 [US3] Créer `B/src/handlers/admin/jeu_visite.rs` (déclaré dans `B/src/handlers/admin/mod.rs`) avec `AdminUtilisateur` + permission `jeu` (comme `handlers/admin/jeu_tour.rs`) : CRUD visite, CRUD arrêt, ordre des arrêts, CRUD point, `publier` (gardes du [data-model](data-model.md) : ≥ 1 arrêt, ≤ 12 arrêts, ≤ 5 points par arrêt, crédit complet, site existant ; 400 listant les arrêts fautifs), `retirer`, suppression douce (brouillon seulement) ; `slug` dérivé du titre s'il est absent (repérer l'utilitaire de slug existant) ; `audit::log_action` sur chaque mutation avec les codes du [contrat](contracts/api.md).
- [ ] T033 [US3] Dans le même handler, `POST /api/admin/jeu/visites/medias` : multipart `fichier` + `nature` → `panorama_et_vignette` ou `photo_et_vignette`, écrit `uploads/jeu/visites/<uuid>.jpg` + vignette, renvoie `{ media_url, vignette_url, largeur, hauteur }` ; variante JSON `depuis_fiche` qui relit une image de `/uploads/` de la fiche (refuser toute URL externe), la réencode et la copie ; audit `MEDIA_VISITE_TELEVERSE`. Envoi de fichier sans en-tête JSON forcé (`adminFetch`, correctif 014).
- [ ] T034 [US3] Déclarer les routes admin dans `B/src/routes.rs` (scope admin du jeu, `…/visites/medias` et `…/arrets/ordre` AVANT les segments `{id}`/`{arret}`) ; `cargo build`, relancer, vérifier un refus 3000 × 2000 par `curl`.
- [ ] T035 [P] [US3] Créer `F/composables/useAdminVisites.ts` (base `useAdmin`/`adminFetch`), toutes les routes admin du [contrat](contracts/api.md).
- [ ] T036 [P] [US3] Créer `F/components/admin/visites/PlacementPoints.vue` (daisyUI) : réutilise `VueArret` en mode édition ; un clic pose un point (u, v), formulaire libellé / indice / indice renforcé / explication / obligatoire, curseur de tolérance qui dessine la zone couverte (cercle sur une photo ; cercle approché en degrés sur le panorama via un marqueur polygonal) ; déplacement d'un point existant.
- [ ] T037 [US3] Créer `F/components/admin/visites/EditeurArret.vue` (daisyUI) : nature, téléversement ou choix parmi les photos de la fiche, titre, narration, texte de remplacement, crédit (auteur, licence en liste fermée, libellé, source), vue de départ, épreuve liée (recherche parmi les épreuves jouables, en priorité celles dont `type_source = 'site_touristique'` et `source_id` = le site) ; `PlacementPoints` intégré.
- [ ] T038 [US3] Créer `F/pages/admin/activites/visites/index.vue` (liste, états, alertes de publication, création à partir d'une fiche de site) et `F/pages/admin/activites/visites/[id].vue` (champs de la visite, arrêts réordonnables par glisser ou flèches, `EditeurArret`, prévisualisation qui ouvre la page membre, publier/retirer avec confirmation et message d'erreur listant les arrêts fautifs) ; entrée dans la navigation admin des activités.
- [ ] T039 [US3] Jouer les scénarios 18 à 21 du [quickstart](quickstart.md), dont la vérification du fichier servi (nom opaque, ≤ 4096 px, `strings`/`ffprobe` sans EXIF ni GPS) et les lignes d'audit.

**Checkpoint** : un administrateur crée et publie une visite sans développeur (SC-006).

---

## Phase 6 : User Story 4 — Explorer librement et tenir son carnet (P3)

**Goal** : mode explorateur après complétion, carnet de tampons, badges « Visiteur ».

**Independent Test** : quickstart scénarios 14, 15 et 22.

- [ ] T040 [US4] Dans `B/src/services/jeu_visite.rs` et `B/src/handlers/jeu_visite.rs` : `GET /api/jeu/visites/{id}/explorer` (403 sans tentative terminée ; tous les arrêts, médias, crédits, points avec positions ; aucune écriture) et `GET /api/jeu/carnet` (par visite : `MAX(etoiles)`, `MIN(terminee_at)`, site, pays), routes dans `B/src/routes.rs`.
- [ ] T041 [P] [US4] Créer `F/pages/activites/visites/[slug]/explorer.vue` (gabarit `africans-jeu`) : liste des arrêts en vignettes, navigation libre, `VueArret` avec tous les repères et explications, crédits permanents, aucun minuteur.
- [ ] T042 [P] [US4] Créer `F/components/jeu/visite/CarnetTampons.vue` (tampons SVG dessinés dans le style du griot, site, pays, date, étoiles ; état vide rédigé) et l'intégrer dans `F/pages/mon-compte/activites.vue`.
- [ ] T043 [US4] Vérifier les scénarios 14, 15 et 22 (badge « Visiteur » attribué, aucun point d'engagement gagné).

---

## Phase 7 : Polish & cross-cutting

- [ ] T044 [P] Accessibilité : parcourir une visite au clavier seul (SC-007) et avec VoiceOver sur au moins un arrêt photo et un arrêt panorama ; corriger focus, `aria-live` et libellés.
- [ ] T045 [P] Performance 3G (SC-002) : mesurer en local avec la limitation « Slow 3G » le premier arrêt de Lalibela (photo) et du Cap (panorama) ; vérifier que la visionneuse n'est jamais chargée sur la liste ni sur un arrêt photo (onglet réseau) ; ajuster qualité JPEG ou préchargement de l'arrêt suivant seulement après résolution.
- [ ] T046 [P] Mettre à jour `CLAUDE.md` : une ligne d'index « Recent Changes » (migration 47, `services/jeu_visite.rs`, `handlers/{jeu_visite,admin/jeu_visite}.rs`, `useVisites`, `useAdminVisites`, `components/jeu/visite/*`, pages) ; composables `useVisites`/`useAdminVisites` dans la liste des composables ; seed 015 dans « Seeds » avec son ordre d'application.
- [ ] T047 Jouer le [quickstart](quickstart.md) complet (22 scénarios) et consigner les résultats et ce qui n'a pas pu être vérifié dans `specs/023-visites-guidees/recette.md`.

---

## Dependencies & Execution Order

- **Setup (T001–T002)** → **Foundational (T003–T009)** → toutes les stories.
- **US1 (T010–T024)** : dépend de la phase 2 seulement. MVP.
- **US2 (T025–T031)** : T025–T028 dépendent de la phase 2 (indépendants d'US1 côté backend) ; T030–T031 dépendent d'US1 terminée (les visites semées doivent être jouables) et de T029.
- **US3 (T032–T039)** : dépend de la phase 2 ; T036–T037 réutilisent `VueArret` (T021).
- **US4 (T040–T043)** : dépend d'US1 (tentatives terminées).
- **Polish (T044–T047)** : après les stories livrées.

```text
T001,T002 ─► T003 ─► T004 ─► T007,T008 ─► T009
             T005 ─┘  T006 ─┘
T009 ─► US1 (T010…T024) ─► T030,T031 ─► US4 (T040…T043) ─► Polish
T009 ─► US2 lecture (T025…T028) ─┘
T009 ─► US3 (T032…T039)   [T036,T037 après T021]
T029 (collecte photos) en parallèle de tout, avant T030
```

## Parallel Example

```text
# Phase 2, une fois T003 écrit :
T005 panorama_et_vignette (image_validation.rs)  ∥  T006 models/jeu_visite.rs
# US1, une fois T017 fait :
T018 useVisites.ts  ∥  T019 PhotoExplorable.vue  ∥  T020 VisionneusePanorama.vue
# En parallèle de US1 :
T029 collecte des 10 photos Commons
# US3 front :
T035 useAdminVisites.ts  ∥  T036 PlacementPoints.vue
# US4 :
T041 explorer.vue  ∥  T042 CarnetTampons.vue
```

## Implementation Strategy

1. **MVP = phases 1 à 3** : une visite d'essai jouable de bout en bout, garde-fous anti-triche et crédits idempotents vérifiés.
2. **Incrément présentable = phase 4** : liste publique, bouton sur la fiche, 6 visites réelles — c'est ce qui se montre au client.
3. **Autonomie éditoriale = phase 5** : plus besoin d'un seed pour ajouter une visite.
4. **Rétention = phase 6**, puis finitions (phase 7).
5. Après chaque phase : `cargo check`, recette ciblée, commit (sans ligne de co-auteur), proposition de pousser.

## Couverture des exigences

| Exigences | Tâches |
|---|---|
| FR-001, FR-002 | T003, T032 |
| FR-003, FR-004 | T003 (CHECK licence), T032 (garde de publication), T030 (garde du seed) |
| FR-005 | T011 (crédit à la résolution), T022, T023, T041 |
| FR-006, FR-007, FR-008 | T003, T011, T013, T014, T021, T024 |
| FR-009, FR-010 | T007, T012, T014, T023 |
| FR-011 | T011, T012 |
| FR-012, FR-013 | T015, T024 |
| FR-014 | T003, T015, T043 |
| FR-015 | T003, T008 |
| FR-016 | T025, T027 |
| FR-017 | T023 |
| FR-018 | T020, T023, T045 |
| FR-019 | T020 |
| FR-020 | T019, T020, T021, T044 |
| FR-021 | T040, T041 |
| FR-022 | T040, T042 |
| FR-023 | T025, T028 |
| FR-024, FR-027 | T032, T036, T037, T038 |
| FR-025, FR-026 | T005, T033 |
| FR-028 | T032, T033, T039 |
| FR-029 | T029, T030, T031 |
| SC-001 … SC-008 | T024, T031, T039, T043, T044, T045, T047 |
