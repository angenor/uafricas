# Research — Visites guidées (023)

Décisions techniques prises pour le plan. La note amont `specs/recherche-visites-guidees.md` reste la référence sur les sources de contenu et les licences ; ce document tranche ce qu'elle laissait ouvert.

## R1 — Visionneuse : Photo Sphere Viewer v5 pour les panoramas, image native pour les photos

- **Decision** : panoramas affichés par **Photo Sphere Viewer v5** (`@photo-sphere-viewer/core` + `markers-plugin` + `gyroscope-plugin`, licence MIT), chargé par **import dynamique** dans un composant sous `<ClientOnly>`. Les arrêts **photo** (5 visites sur 6 au départ) n'utilisent PAS la visionneuse : une `<img>` agrandissable (zoom CSS, déplacement au doigt et au clavier) suffit.
- **Rationale** : le poids de three.js (≈ 150 kB gzip) n'est payé que sur un arrêt panorama, jamais sur la liste ni sur un arrêt photo (SC-002 en 3G). PSV expose la conversion clic → (cap, inclinaison), les marqueurs HTML annotables (`aria-label`) et le gyroscope avec demande de permission iOS, sans code maison. Pannellum, testé dans la maquette, signale le mobile comme « non officiellement supporté ».
- **Alternatives** : Pannellum (21 kB, plan B si le budget poids est dépassé : la frontière est un seul composant) ; Marzipano (peu actif) ; A-Frame (trop lourd, pas de SSR) ; iframe Street View (aucune correction serveur possible).
- **Dépendances nouvelles** : `@photo-sphere-viewer/core`, `@photo-sphere-viewer/markers-plugin`, `@photo-sphere-viewer/gyroscope-plugin`, `three` (dépendance de PSV). Aucune côté backend.

## R2 — Une seule représentation de la position : coordonnées normalisées dans l'image

- **Decision** : toute position (point d'intérêt, visée du joueur) est un couple **(u, v) ∈ [0, 1]²** dans l'image source. Pour un panorama équirectangulaire, cap = (u − 0,5) × 360° et inclinaison = (0,5 − v) × 180°. Le serveur juge :
  - **panorama** : distance angulaire (grand cercle) entre visée et point ≤ `tolerance` **en degrés** (1 à 45, défaut 8) ;
  - **photo** : distance euclidienne en coordonnées normalisées (v ramené à l'échelle de u par le rapport hauteur/largeur) ≤ `tolerance` **en pour cent de la largeur** (1 à 45, défaut 6).
- **Rationale** : un seul format de stockage, de contrat et de placement en back-office ; les deux médias se jugent chacun dans leur géométrie. La distance angulaire évite le piège du raccord à ±180°.
- **Alternatives** : (cap, inclinaison) pour tout (absurde pour une photo) ; deux paires de colonnes (double vérité).

## R3 — Les quiz d'arrêt passent par UNE partie de cadre `visite`

- **Decision** : chaque tentative de visite qui a au moins un quiz ouvre **une** partie `cadre = 'visite'` dont la série est la liste ordonnée des épreuves liées aux arrêts. L'épreuve d'un arrêt n'est délivrée (et son horloge ne démarre) que par `POST …/arrets/{arret}/quiz`, qui vérifie que l'arrêt est l'arrêt courant et que ses points obligatoires sont résolus, puis appelle `services::jeu::suivante`. La réponse passe par la route de réponse **existante** des parties ; aucune correction nouvelle.
- **Gains d'épreuve** : comme `pose`, `etape` et `mystere`, le cadre `visite` se rejoue, donc une épreuve ne rapporte qu'à sa **découverte** (`decouverte:{uid}:{epreuve}`) — ajout de `'visite'` au `matches!` de `services/jeu.rs` qui porte cette règle.
- **Clôture** : la partie `visite` n'écrit ni étoiles ni prime (sa clôture est neutre) ; tout se joue à `terminer` la visite (R5).
- **Épreuve injouable** (retirée, plus servable, média illisible) : la délivrance la déclare `injouable` par la route existante ; elle sort du calcul des étoiles (FR-010).
- **Alternatives** : une partie par arrêt (N parties à nettoyer, pas d'avantage) ; un moteur de quiz propre aux visites (interdit par FR-009).

## R4 — Tentative et progression : l'état vit dans la tentative, le carnet se déduit

- **Decision** : tables `tentative_visite` (une par essai, au plus une `en_cours` par membre et visite — index unique partiel), `arret_tentative` (franchi, essais manqués) et `point_tentative` (trouvé ou passé). Les étoiles et la date de complétion sont écrites sur la tentative à sa clôture. **Le tampon et le carnet se lisent** : meilleure tentative terminée par visite (`MAX(etoiles)`, `MIN(terminee_at)`). Aucune table « tampon ».
- **Reprise** (US1-6) : rouvrir une visite reprend la tentative `en_cours` à son premier arrêt non franchi.
- **Visite modifiée en cours** : un point supprimé (soft delete) sort des comptes ; ce qui a été trouvé reste acquis.
- **Alternatives** : progression unique par membre et visite (empêche de refaire pour mieux faire sans effacer l'historique).

## R5 — Fin de visite, étoiles et crédits

- **Étoiles** : `jeu_tour::etoiles(bonnes, comptees)` (fonction **réutilisée**, pas recopiée) avec `bonnes` = points obligatoires trouvés + quiz justes, `comptees` = points obligatoires (non supprimés) + quiz non injouables. Un point **passé** compte comme non trouvé. Une visite sans élément compté donne 3 étoiles à la complétion.
- **Crédits** (tous par `crediter`, `origine = 'visite'`, `reference_id = visite_id`) :
  - `visite:{uid}:{visite}` — `regles.prime_visite` (défaut 50) à la **première** complétion ;
  - `visite:{uid}:{visite}:{k}` pour k ∈ 1..=étoiles — `regles.prime_etoile_visite` (défaut 20) : faire mieux paie la différence, jamais deux fois (FR-013, SC-005).
- **Concurrence** : `terminer` verrouille la ligne de la tentative (`FOR UPDATE`) ; une seconde requête trouve la tentative `terminee` et renvoie le même bilan sans recréditer. Les clés d'idempotence sont la ceinture.
- **Engagement** (FR-014) : règle `jeu_visite_terminee` à **0 point** et badges « Visiteur » 1 / 10 / 25, sur le modèle exact de `jeu_tour_pays_reussi` (migration 44), appelés après le COMMIT.

## R6 — Téléversement : `image_validation::panorama_et_vignette`

- **Decision** : nouvelle fonction à côté de `photo_et_vignette` : vérification du format par signature (JPEG, PNG, WebP), entrée ≤ 30 Mo, **rapport largeur/hauteur 2 à ±2 %** pour un panorama, réduction à **4096 px** de large, réencodage JPEG qualité 85 (aucune métadonnée, aucune coordonnée GPS ne survit), vignette 480 px. Les photos d'arrêt passent par `photo_et_vignette` (1 600 px) existante. Stockage `uploads/jeu/visites/<uuid>.jpg`, nom opaque.
- **Photos de fiche** (FR-026) : un arrêt photo peut **référencer** une des images de la fiche (`site_touristique.images`) ; elle est **recopiée et réencodée** sous `uploads/jeu/visites/` à l'enregistrement, pour que le nom servi reste opaque et que la suppression d'une photo de fiche ne casse pas la visite.
- **Nginx** : la limite globale de 50 Mo couvre 30 Mo ; aucune règle à ajouter.

## R7 — Crédits et licences

- **Decision** : `arret_visite.licence` ∈ (`domaine_public`, `cc0`, `cc_by`, `cc_by_sa`, `cession`) par CHECK — NC et ND sont **inexprimables** (FR-004) ; `licence_libelle` libre pour la version (« CC BY-SA 4.0 ») ; `credit_auteur` et `credit_source_url` obligatoires pour publier (sauf `cession`, où la source peut être vide).
- **Affichage** (FR-005) : le crédit d'un arrêt est affiché **dès que l'arrêt est résolu** (points traités, quiz répondu) puis sur l'écran de fin, qui récapitule tous les crédits, et en mode explorateur en permanence. Le montrer à l'entrée de l'arrêt risquerait de donner la réponse (nom de fichier Commons, pseudonyme d'auteur) — même règle que le Lot 2. Le lien source est toujours cliquable une fois affiché.

## R8 — Anti-triche des points d'intérêt

- La lecture d'un arrêt en cours renvoie, pour chaque point : `id`, `indice`, `obligatoire`, état (`a_trouver` / `trouve` / `passe`) et, **seulement** s'il est trouvé ou passé : `libelle`, `explication`, `u`, `v`.
- `viser` compte les essais manqués de l'arrêt. À 5 manqués : l'indice renforcé (`indice_renforce`, facultatif) est servi. À 10 : chaque point non trouvé devient **passable** ; au-delà, les visées sont refusées (409) jusqu'à ce que le membre passe ou trouve.
- La tolérance d'un point n'est jamais servie au membre.

## R9 — Contenu de départ

- **Sites** : seule l'île de Gorée existe comme fiche de site en local ; les fiches pays d'ET, ZW, ML, SN et ZA existent. Le seed crée, s'ils manquent, les sites Lalibela, Grand Zimbabwe, Grande mosquée de Djenné, Tombouctou et Montagne de la Table (résolution par fiche pays + nom, idempotent).
- **Médias** : 1 photo par site est déjà dans `public/medias-jeu/sites/`. Il en faut **2 de plus par site photo** (10 photos Commons), à collecter avec la même vérification de licence que le 2026-12-03, et 3 panoramas de la péninsule du Cap déjà collectés (`za-montagne-de-la-table`, `za-cape-point-phare`, `za-manchots-simons-town`). La visite du Cap porte donc sur « la montagne de la Table et la péninsule du Cap ».
- **Quiz** : les épreuves du seed 014 sur ces photos demandent le pays — trivial dans une visite dont le pays est annoncé. Le seed crée 1 à 2 épreuves **saisies** propres à chaque site (`etat = 'jouable'`, explication obligatoire).
- **Forme** : `seeds/015_jeu_visites_depart.sh` (copie + réencodage par ffmpeg, comme 014) et `seeds/015_jeu_visites_depart.sql` (idempotent, sans UUID en dur), applicables en production.

## R10 — Gabarit et écrans

- La partie de visite utilise le gabarit **`africans-jeu`** (Lot 1). La barre du haut reprend `JeuHudPartie` (une case par arrêt) ; le quiz reprend `JeuCarteEpreuve immersif` et `JeuBarreAction`. Nouveaux composants seulement pour ce qui n'existe pas : vue d'arrêt (panorama ou photo), mission, carnet.
- Liste des visites : `CarteAfriqueValeurs` existant, colorié par nombre de visites par pays.
