# Tasks: Le Tour d'Afrique en voyage

**Input** : documents de conception sous `specs/025-tour-afrique-voyage/` : [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md) (R1–R11), [data-model.md](data-model.md), [contracts/api.md](contracts/api.md) et [quickstart.md](quickstart.md).

**Tests** : la spec n'en demande pas et le projet n'a pas de suite automatisée (CLAUDE.md). Seules les fonctions pures reçoivent un test unitaire Rust (souvenirs gagnés, habitant d'un rang, pion), comme `jeu_tour::etoiles`. La vérification passe par la recette [quickstart.md](quickstart.md) (scénarios 1 à 7), `cargo build -j 2` dans le conteneur `uafricas_rust` et le navigateur intégré.

**Abréviations** : `B/` = `uafricas_backend/`, `F/` = `uafricas_frontend/app/`, `P/` = `uafricas_frontend/public/`.

**Règles transverses à toutes les tâches** :
- Français accentué partout (code, commentaires, UI, erreurs) ; noms de fichiers `[a-z0-9_-]`.
- **Règles de jeu intactes** : aucune modification du score, des étoiles, des primes ni de l'ouverture des pays (FR-001, SC-003) ; aucun point d'engagement (FR-002).
- **Anti-fuite (R1)** : ni souvenir ni langue du salut avant le bilan de fin d'étape ; photo floutée pendant les rencontres ; épreuves du site photographié écartées du tirage.
- Chaque média affiché porte son crédit (SC-005).
- Pages de jeu : Tailwind v4 pur, gabarit `africans-jeu` ; back-office : daisyUI.
- Backend : relancer le binaire du conteneur après `cargo build -j 2`.

## Format : `[ID] [P?] [Story] Description`

- **[P]** : la tâche peut s'exécuter en parallèle (fichiers différents, aucune dépendance sur une tâche non terminée).
- **[Story]** : la user story servie (US1 à US5).

---

## Phase 1 : Setup

- [x] T001 (Convention du projet, comme `uploads/jeu/visites` : le dossier sera créé par `create_dir_all` dans le handler de téléversement, T025.) Créer le dossier `B/uploads/jeu/decors/` à l'écriture (`create_dir_all` dans le handler de téléversement, comme `uploads/jeu/visites`) et vérifier qu'il est servi par actix-files sous `/uploads/jeu/decors/`.
- [x] T002 [P] Synthétiser `P/sons/jeu/trajet.mp3` avec ffmpeg (bruit de route court, ~2 s, mono 48 kb/s, fondu de sortie) et l'ajouter à `P/sons/jeu/LICENCES.md` (propriété de la plateforme, research R7).

---

## Phase 2 : Foundational (bloque toutes les stories)

- [x] T003 Écrire `B/doc/bd/schemas/50_jeu_tour_decors.sql` selon le [data-model](data-model.md) : `jeu.habitant` (index unique partiel « au plus un générique »), `jeu.decor_pays` (index unique partiel par pays actif, CHECK `ck_decor_photo_credit`, `ck_decor_son_credit`, `ck_decor_salut`, `ck_decor_publie`, CHECK d'état), `jeu.decor_habitant`, `jeu.decor_souvenir` (CHECK de rang, unicité (`decor_id`, `rang`)) ; migration additive et rejouable (`IF NOT EXISTS`) ; ajouter son `\ir` dans `B/doc/bd/schema.sql` ; l'appliquer en local deux fois.
- [x] T004 (Fait pour le membre : lignes, arrivée, carnet. Les DTO admin viendront avec T024.) Créer `B/src/models/jeu_tour_decor.rs` (déclaré dans `B/src/models/mod.rs`) : structs `FromRow` des quatre tables, DTO publics `DecorArriveeDto` (sans souvenirs ni langue), `CarnetDto` (passeport + sac), `SouvenirDto`, `HabitantDto`, et DTO admin `DecorAdminDto`, `EtatDecorDto` — champs alignés sur le [contrat](contracts/api.md).
- [x] T005 Créer `B/src/services/jeu_tour_decor.rs` (déclaré dans `B/src/services/mod.rs`) : `decor_publie(conn, pays_id)` (décor `publie` non supprimé ou `None`), `arrivee(conn, pays)` qui applique les replis du [data-model](data-model.md) (drapeau, « Bienvenue ! », habitant générique pour les rangs vides, `souvenirs_a_gagner`), `souvenirs_gagnes(rangs, avant, apres)` et `habitant_du_rang(r)` en fonctions pures avec tests unitaires (`((r − 1) mod 3) + 1` ; rangs `> avant` et `≤ apres`).
- [x] T006 Dans `B/src/services/jeu_tour.rs`, `composer_etape` : écarter les épreuves `type_source = 'site_touristique' AND source_id = <site du décor publié du pays>` (condition ajoutée au filtre passé à `serie_variee_sql`, sans autre changement du tirage ; research R1, FR-013b). Vérifier par une requête qu'une étape d'un pays sans décor tire toujours 5 épreuves.

- [x] T006b Écarter des étapes (et des parties à pays imposé : Journée d'un pays) les épreuves dont la bonne réponse est le pays lui-même — `reponse_pays_id = pays_id` ou proposition juste égale au nom du pays — par `jeu_tour::SANS_REPONSE_PAYS_SQL`, appliqué au tirage (`composer_etape`, `moteur::composer_serie`) ET aux comptes (`pays_de_la_carte`, `compter_servables`, `jeu_journee::modules_jouables`) ; les 55 pays restent prêts (≥ 5 épreuves). Défaut hérité de la feature 020, révélé par la recette de US2.

**Checkpoint** : migration appliquée, `cargo build -j 2` passe, le Tour existant fonctionne à l'identique.

---

## Phase 3 : User Story 1 — Voyager sur la carte (P1) 🎯 MVP

**Goal** : la page du Tour devient une carte plein écran où l'on déplace son pion de pays en pays.

**Independent Test** : quickstart, scénario 1.

### Backend

- [x] T007 [US1] Dans `B/src/services/jeu_tour.rs`, enrichir `Plateau` et `PaysPlateau` : `pion` (iso du pays réussi au plus grand `etape_tour.updated_at`, sinon le départ ; fonction pure testée sur un jeu de lignes), `tampon_at` (`premiere_reussite_at` si `etoiles ≥ 1`), `a_decor` (décor publié) ; lecture en une requête supplémentaire au plus, sans toucher au calcul des états (research R3).

### Frontend

- [x] T008 [P] [US1] Dans `F/composables/useTourAfrique.ts`, étendre les types du plateau (`pion`, `tampon_at`, `a_decor`) et ajouter `decor(iso)` et `carnet()` (routes du [contrat](contracts/api.md)).
- [x] T009 [P] [US1] Créer `F/components/jeu/voyage/TamponPays.vue` : tampon circulaire en pointillés (nom du pays, date courte, étoiles), légère rotation, variantes « petit » (carte) et « grand » (bilan, passeport) ; alternative texte « Tamponné le … ».
- [x] T010 [US1] Créer `F/components/jeu/voyage/CarteVoyage.vue` : réutilise `CommonCarteAfriqueValeurs` (classes par état : réussi, ouvert mis en valeur et pulsant, bientôt, voilé non cliquable), pion SVG du griot posé au centre du pays (`getBBox` des tracés), trajet en courbe quadratique pointillée animée sur 2 s avec le pion qui la suit (`getPointAtLength`, `requestAnimationFrame`), son `trajet.mp3` via `useSonsJeu`, trajet supprimé sous `prefers-reduced-motion` ; émet `arrive(iso)` à la fin du trajet (research R4).
- [x] T011 [US1] Réécrire `F/pages/activites/tour-afrique/index.vue` sur le gabarit `africans-jeu` : barre du haut (quitter vers `/activites`, passeport « N / 55 », étoiles, son), `CarteVoyage` en plein écran, bouton « Liste des pays » qui ouvre la liste alternative (fiche de pays actuelle, clavier, FR-009), sac en bas (bouton, panneau en US3) ; lit `?arrivee=<iso>` pour poser le pion au retour d'une étape ; visiteur : carte visible, connexion demandée avant la première étape ; pays « bientôt » : bulle du griot, pas de trajet.

**Checkpoint** : on voyage sur la carte ; toucher un pays ouvert lance encore l'étape comme aujourd'hui (l'arrivée arrive en US2).

---

## Phase 4 : User Story 2 — Arriver et faire des rencontres (P1)

**Goal** : arrivée en grand, épreuves posées par les habitants, souvenirs emballés, tampon en fin d'étape.

**Independent Test** : quickstart, scénarios 2 et 3.

### Backend

- [x] T012 [US2] Dans `B/src/handlers/jeu_tour.rs`, `GET /api/jeu/tour/decors/{iso}` (visiteur accepté, 404 hors carte) qui sert `jeu_tour_decor::arrivee` : **aucun** souvenir ni langue dans la réponse ; route dans `B/src/routes.rs` avant tout segment `{…}` concurrent.
- [x] T013 [US2] Dans `bilan_etape` (`B/src/handlers/jeu_tour.rs`), ajouter `tampon_at`, `premier_tampon` (la partie a fait passer l'étape de 0 à ≥ 1 étoile), `souvenirs_gagnes` (rangs `> meilleures étoiles avant` et `≤ meilleures étoiles après`, du décor publié) et `salut_langue` ; seulement sur une partie terminée ou close (FR-013, FR-013b).

### Frontend

- [x] T014 [P] [US2] Dessiner les habitants dans `P/images/jeu/habitants/` : 8 SVG dans le style du griot (`P/images/jeu/griot/`) — marchande, pêcheur, musicien, tisserande, cultivateur, conteuse, étudiant, aînée — plus `generique.svg` ; sans texte ni script ; `P/images/jeu/habitants/LICENCES.md` (propriété de la plateforme, research R5).
- [x] T015 [P] [US2] Créer `F/components/jeu/voyage/ArriveeVoyage.vue` : drapeau affiché d'emblée puis photo en plein écran dès qu'elle est chargée (FR-028), crédit, nom du pays, salut et traduction, trois habitants en médaillons, paquets « à gagner », ambiance lancée seulement après un geste et si le son est actif, bouton « Partir à la rencontre » qui appelle le lancement d'étape existant puis ouvre la partie.
- [x] T016 [P] [US2] Créer `F/components/jeu/voyage/RencontreHabillage.vue` : fond = photo du pays floutée et assombrie (ou drapeau), habitant du rang de l'épreuve (1, 2, 3, 1, 2) avec son nom, énoncé dans sa bulle ; slot pour la `CarteEpreuve` immersive ; à une bonne réponse, animation d'un paquet emballé sans contenu ; aucune ambiance (research R10).
- [x] T017 [US2] Dans `F/pages/activites/partie/[id].vue` : quand `partie.cadre === 'etape'`, charger `decor(partie.pays_etape.iso)` et envelopper la `CarteEpreuve` dans `RencontreHabillage` (énoncé porté par la bulle, pas en double) ; adapter `F/components/jeu/CarteEpreuve.vue` si besoin par une prop qui masque son propre énoncé.
- [x] T018 [US2] Écran de fin d'une étape dans `F/pages/activites/partie/[id].vue` : `TamponPays` « grand » avec la date si `tampon_at`, étoiles, prime, souvenirs déballés un par un (nom, image, crédit), « Vous parliez le bambara » quand `salut_langue`, pays nouvellement ouverts, bouton « Retour à la carte » vers `/activites/tour-afrique?arrivee=<iso>` ; sans étoile : griot encourageant et « Réessayer ».
- [x] T019 [US2] Brancher l'arrivée dans `F/pages/activites/tour-afrique/index.vue` : à l'événement `arrive(iso)` de `CarteVoyage`, afficher `ArriveeVoyage` ; « Partir à la rencontre » lance l'étape ; retour arrière ramène à la carte.

**Checkpoint** : un voyage complet carte → arrivée → 5 rencontres → tampon → carte fonctionne pour un pays sans décor (replis) et avec un décor saisi à la main en base.

---

## Phase 5 : User Story 3 — Passeport et sac (P2)

**Goal** : retrouver ses tampons et ses souvenirs.

**Independent Test** : quickstart, scénario 4.

- [ ] T020 [US3] Dans `B/src/services/jeu_tour_decor.rs` et `B/src/handlers/jeu_tour.rs`, `GET /api/jeu/tour/carnet` (401 sans session) : passeport depuis `jeu.etape_tour` (`etoiles ≥ 1`, trié par `premiere_reussite_at`), sac = souvenirs publiés de rang ≤ `etoiles` + `a_gagner` ; route dans `B/src/routes.rs` (avant `decors/{iso}` si même préfixe).
- [ ] T021 [P] [US3] Créer `F/components/jeu/voyage/PasseportVoyage.vue` : pages de passeport (grille de `TamponPays`), pays non tamponnés en emplacements vides, compteur N / 55.
- [ ] T022 [P] [US3] Créer `F/components/jeu/voyage/SacVoyage.vue` : souvenirs par pays (image, nom, crédit au survol ou au toucher), paquets fermés pour les rangs à gagner, état vide avec le griot.
- [ ] T023 [US3] Ouvrir passeport et sac depuis la barre du haut et le bas de `F/pages/activites/tour-afrique/index.vue` (panneaux plein écran sur téléphone, latéraux sur grand écran, fermeture au clavier par Échap).

---

## Phase 6 : User Story 4 — Composer le décor au back-office (P2)

**Goal** : un administrateur compose, prévisualise, publie et dépublie le décor de chaque pays.

**Independent Test** : quickstart, scénario 5.

- [ ] T024 [US4] Créer `B/src/handlers/admin/jeu_tour_decor.rs` (déclaré dans `B/src/handlers/admin/mod.rs`, `AdminUtilisateur` + permission `jeu` comme `admin/jeu_tour.rs`) : `GET /tour/decors` (55 pays, état `absent`/`partiel`/`complet` et `brouillon`/`publie`, manques), `GET`/`PUT`/`DELETE /tour/decors/{pays_id}`, `POST …/publier` (400 listant les crédits manquants), `POST …/depublier` ; validations du [contrat](contracts/api.md) (chemins de médias autorisés, `https://`, longueurs, rangs uniques ≤ 3) ; `audit::log_action` sur chaque mutation (`decor_tour_*`).
- [ ] T025 [US4] Dans le même handler, `POST /tour/decors/{pays_id}/photo` (multipart) : réencodage JPEG ≤ 1600 px sans métadonnées via `services/image_validation.rs` (fonction voisine de `photo_visite_et_vignette`), écriture `uploads/jeu/decors/<uuid>.jpg`, audit `decor_tour_photo` ; envoi sans en-tête JSON forcé (`adminFetch`).
- [ ] T026 [US4] Habitants admin : `GET`/`POST`/`PUT`/`DELETE /habitants` (image PNG/JPEG/WebP réencodée, jamais de SVG téléversé ; 409 pour le générique ou un habitant d'un décor publié) ; audit `habitant_*` ; routes de T024–T026 dans `B/src/routes.rs`.
- [ ] T027 [P] [US4] Créer `F/composables/useAdminTourDecors.ts` (base `useAdmin`/`adminFetch`), toutes les routes admin du contrat.
- [ ] T028 [US4] Créer `F/pages/admin/activites/decors-tour/index.vue` (daisyUI) : tableau des 55 pays, état, manques, filtres « à faire / brouillon / publié », lien d'édition ; entrée dans la navigation admin des activités.
- [ ] T029 [US4] Créer `F/pages/admin/activites/decors-tour/[paysId].vue` (daisyUI) : photo (téléversement ou choix dans les médias libres de `P/medias-jeu/catalogue.json` avec crédit prérempli), site touristique rattaché (liste des sites du pays), son (sons libres hors `langue-*`), salut / traduction / langue, 3 habitants par rang, jusqu'à 3 souvenirs ordonnés (choix parmi les médias libres), aperçu de l'arrivée (`ArriveeVoyage` en mode aperçu), enregistrer, publier, dépublier, supprimer avec confirmation.

---

## Phase 7 : User Story 5 — Un premier voyage déjà habité (P3)

**Goal** : 19 pays décorés à la livraison, le reste en repli.

**Independent Test** : quickstart, scénario 6.

- [ ] T030 [P] [US5] Trouver sur Wikimedia Commons une photo libre (CC0, CC BY, CC BY-SA ou domaine public) pour la Gambie, la Guinée, la Guinée-Bissau, le Liberia et la Sierra Leone ; la réduire à 1600 px, retirer les métadonnées, l'ajouter à `P/medias-jeu/sites/` avec son entrée dans `P/medias-jeu/catalogue.json` et `P/medias-jeu/LICENCES.md` (User-Agent générique, research R6).
- [ ] T031 [P] [US5] Compléter les souvenirs : pour chacun des 19 pays, 1 à 3 objets (plat, instrument, tissu, objet) parmi `P/medias-jeu/culture` ou nouveaux médias libres ajoutés et crédités de la même façon (research R9) ; viser 3 par pays.
- [ ] T032 [US5] Écrire `B/doc/bd/seeds/outils/tour_decors.json` (19 pays : photo, site rattaché le cas échéant, son, salut, traduction, langue et sa source, 3 habitants, souvenirs) et `B/doc/bd/seeds/outils/generer_017_tour_decors.py` qui produit `B/doc/bd/seeds/017_jeu_tour_decors.sql` (idempotent, aucun UUID en dur : pays par `code_iso2`, habitants par nom de fichier, sites par nom + pays) et `017_jeu_tour_decors.sh` (copie des photos nouvelles si nécessaire) ; décors en `publie`.
- [ ] T033 [US5] Appliquer le seed deux fois en local (aucun doublon), compter 19 décors publiés complets, vérifier qu'aucun son de décor n'est un fichier `langue-*` et qu'aucun salut ne reprend un énoncé d'épreuve existant (requête sur `jeu.epreuve.enonce`).
- [ ] T034 [US5] Faire relire les 19 saluts par des locuteurs ou contre des sources citées dans `tour_decors.json` ; noter ceux qui restent à confirmer dans `research.md` (R8) avant tout déploiement.

---

## Phase 8 : Polish & transverse

- [ ] T035 [P] Accessibilité : parcours complet au clavier (carte, liste, arrivée, rencontres, passeport, sac), alternatives texte de toutes les images, focus visible, annonces `aria-live` du trajet et du tampon ; `prefers-reduced-motion` coupe trajet, pulsation et déballage animé.
- [ ] T036 [P] Mobile 3G : la carte s'affiche avant toute photo, préchargement de la photo du pays visé pendant le trajet seulement, aucun son avant le premier geste ; vérifier à 375 px qu'aucun écran ne déborde.
- [ ] T037 Mettre à jour `CLAUDE.md` : ligne « Recent Changes » (migration 50, `services/jeu_tour_decor.rs`, `components/jeu/voyage/*`, seed 017), section Seeds (seed 017 et son script), composable `useAdminTourDecors`.
- [ ] T038 Jouer la recette complète [quickstart.md](quickstart.md) (scénarios 1 à 7) en local, dont la comparaison score/étoiles/primes avant-après (SC-003) et l'inspection réseau de l'anti-fuite (SC-004).

---

## Dépendances et ordre

- **Phase 1 → Phase 2** : T003 (migration) avant T004–T006.
- **US1 (Phase 3)** dépend de la Phase 2 ; c'est le MVP livrable seul : la carte du voyage avec les étapes actuelles.
- **US2 (Phase 4)** dépend de US1 (T010, T011) pour l'arrivée, et de T005 pour le décor.
- **US3 (Phase 5)** dépend de la Phase 2 et de T009 (`TamponPays`) ; indépendante de US2 côté backend.
- **US4 (Phase 6)** dépend de la Phase 2 ; T029 réutilise `ArriveeVoyage` (T015) pour l'aperçu.
- **US5 (Phase 7)** dépend de la Phase 2 (tables) et de T014 (habitants) ; peut avancer en parallèle de US2–US4 pour la recherche de médias (T030, T031).
- **Polish (Phase 8)** en dernier.

```text
Setup ─▶ Fondations ─▶ US1 (MVP) ─▶ US2 ─┐
                   ├─▶ US3 ─────────────┤
                   ├─▶ US4 ─────────────┼─▶ Polish
                   └─▶ US5 (médias dès maintenant, seed après T014) ─┘
```

## Parallélisme

- Phase 1 : T002 en parallèle de T001.
- US1 : T008 et T009 en parallèle, puis T010 → T011.
- US2 : T014, T015, T016 en parallèle (fichiers distincts) après T012 ; puis T017 → T018 → T019.
- US3 : T021 et T022 en parallèle après T020.
- US4 : T027 en parallèle des handlers T024–T026.
- US5 : T030 et T031 (recherche de médias) en parallèle de tout le reste.

## Stratégie

1. **MVP** : Phases 1–3 (US1) — le joueur voyage déjà sur une carte plein écran, sans décor.
2. **Immersion** : Phase 4 (US2) avec replis — chaque pays a son arrivée et ses rencontres, même sans contenu.
3. **Collection** : Phase 5 (US3).
4. **Outillage et contenu** : Phases 6 et 7 (US4, US5), dont la relecture des saluts (T034) avant production.
5. **Finitions** : Phase 8.
