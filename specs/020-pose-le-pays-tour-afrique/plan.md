# Implementation Plan: « Pose le pays » et « Le Tour d'Afrique »

**Branch**: `020-pose-le-pays-tour-afrique` | **Date**: 2026-12-03 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `specs/020-pose-le-pays-tour-afrique/spec.md`

## Summary

Deux modes de jeu bâtis **sur la partie existante** : deux cadres nouveaux, `pose` et `etape`, empruntent la même horloge serveur, la même correction, le même crédit et le même multiplicateur de journée ([research R1](research.md)). Le type de réponse « carte » de la 014 est réutilisé tel quel. Deux formes de dérivation s'ajoutent (`carte_nom`, `carte_drapeau`), une table de voisinage est semée, et le plateau du Tour se **calcule à la lecture** à partir du départ et des étapes réussies (R4). Il n'y a ni tâche de fond ni nouvelle dépendance.

Une seule migration, `44_jeu_tour_afrique.sql`, additive. Quatre incréments, dans l'ordre des priorités de la spec :

| Incrément | User story | Livre |
|---|---|---|
| **A** | US4 (socle) + US1 | Formes `carte_nom` et `carte_drapeau`, cadre `pose`, records, page « Pose le pays » |
| **B** | US2 | Voisinage, cadre `etape`, étoiles, primes, plateau, distinctions |
| **C** | US3 | Griot, sons, animations, écrans de fin, appliqués à A et B |
| **D** | US4 (fin) | Tableau de couverture au back-office |

A passe avant B parce que les épreuves `carte_nom` et `carte_drapeau` donnent à chaque pays deux épreuves de plus, et donc au Tour son vivier (SC-004).

## Technical Context

**Language/Version** : Rust Edition 2024 · TypeScript 5, Nuxt 4 (Vue 3 SSR)

**Primary Dependencies** : aucune nouvelle crate ni paquet. Sons et visuels sont des fichiers statiques sous `public/`.

**Storage** : PostgreSQL 16, schéma `jeu`.
- Tables nouvelles : `voisinage`, `tour`, `etape_tour`, `record_pose`.
- Colonnes nouvelles : `partie.zone`, `partie.indice`, `regles.prime_etoile_tour`, `regles.pays_depart_tour_id`.
- Contraintes élargies : `ck_partie_cadre` (`pose`, `etape`), `ck_gain_origine` (`tour`).

**Testing** : recette scriptée ([quickstart.md](quickstart.md)). Pas de suite automatisée dans le projet (CLAUDE.md).

**Target Platform** : navigateurs récents, téléphone compris (SC-007), bande passante faible : sons chargés à la première interaction, moins de 150 Ko au total.

**Project Type** : application web, monorepo backend Actix + frontend Nuxt.

**Performance Goals** : retour visuel sur une réponse en moins de 0,5 s (SC-001). Le vert et le rouge s'affichent dès la correction, qui est une requête existante. Le plateau tient en deux requêtes (étapes du membre, décompte des servables par pays) et un parcours de 55 nœuds en mémoire.

**Constraints** : la bonne réponse ne part jamais avant la réponse ; aucun point d'engagement (H2) ; aucune tâche de fond ; accessibilité clavier et lecteur d'écran de la carte (014 FR-010) ; `prefers-reduced-motion` respecté.

**Scale/Scope** : 55 pays, 6 zones × 3 indices, environ 4 pages front, environ 8 routes membre et 1 route admin.

## Constitution Check

| Principe | Vérification | Statut |
|---|---|---|
| I. Français d'abord | Code, UI, routes et messages en français ; fichiers sans accents (`pose-le-pays.vue`, `tour-afrique/`) | ✅ |
| II. Monorepo cohérent | Backend et frontend dans les dossiers existants, aucun service ajouté | ✅ |
| III. SQL source de vérité | Migration d'abord ; les structs `FromRow` et interfaces TS reflètent `44_jeu_tour_afrique.sql` | ✅ |
| IV. Sécurité par défaut | Toutes les routes passent par `garde_joueur` ; le serveur refuse une étape voilée ; correction côté serveur seulement ; idempotence des gains par clé | ✅ |
| V. Simplicité (YAGNI) | Partie réutilisée, plateau calculé et non stocké, aucune partie anonyme (R12), carte étendue et non copiée (R10) | ✅ |
| VI. Tailwind v4 / daisyUI admin | Pages Activités en Tailwind pur (`af-*`) ; tableau de couverture admin en daisyUI | ✅ |
| VII. Audit & traçabilité | Les mutations membres (réponses, étapes) sont tracées par le journal des gains, comme toutes les parties ; la seule mutation admin nouvelle (`pays_depart_tour_id` via les règles) passe par la route de règles déjà auditée | ✅ |

Aucune violation : la section « Complexity Tracking » est sans objet.

**Réévaluation après conception** : inchangée. Le modèle de données n'ajoute que des tables de référence ou de progression, sans duplication de règle. Le multiplicateur de journée, le crédit et l'évaluation gardent chacun une définition unique.

## Décisions de conception

Détail et alternatives : [research.md](research.md). En bref :

- **R1** Pose et étape sont des parties (`cadre`). Chacune clôt seulement une partie ouverte de son propre cadre.
- **R2** Une épreuve ne rapporte du score qu'une seule fois par membre (clé `decouverte:{uid}:{epreuve}`). Le tirage met les épreuves neuves en tête, et rejouer reste permis.
- **R3** Étoiles par proportion (100 %, 80 %, 60 %), injouables exclues. Elles sont calculées dans `terminer`, la meilleure note est gardée, et la prime est versée par étoile avec la clé `tour:{uid}:{pays}:{k}`.
- **R4** Plateau = parcours en largeur depuis le départ et les pays réussis, en traversant les pays non prêts. L'état prêt correspond à au moins 5 servables.
- **R5** Départ = pays d'origine, sinon résidence, sinon `regles.pays_depart_tour_id` (Sénégal à la migration), figé à la première lecture.
- **R6** `jeu.voisinage` est semé par codes ISO2 (Natural Earth + rattachements des îles). La migration vérifie que chaque pays a un voisin et que le graphe est connexe.
- **R7** Zones calculées par `region_depuis_code`. Indice = forme de dérivation. Série de `min(10, servables)`, avec un minimum de 3.
- **R8** `record_pose`, meilleur `(bonnes, -temps)`, parties terminées seulement.
- **R9** La règle `jeu_tour_pays_reussi` à 0 point porte trois badges (10, 27, 55).
- **R10** `CarteAfriqueValeurs` gagne `cadrage`, `estCliquable` et `classePays`.
- **R11** `useSonsJeu` (chargement à la première interaction, préférence locale), `motion-safe:` partout, `Griot.vue` avec une image par humeur, fichiers `LICENCES.md`.
- **R12** Jouer demande un compte, comme toutes les parties.

## Project Structure

### Documentation (this feature)

```text
specs/020-pose-le-pays-tour-afrique/
├── spec.md
├── plan.md              # ce fichier
├── research.md          # R1–R12
├── data-model.md
├── quickstart.md
├── contracts/api.md
└── checklists/requirements.md
```

### Source Code (repository root)

```text
uafricas_backend/
├── doc/bd/schemas/44_jeu_tour_afrique.sql        # + \ir dans schema.sql
└── src/
    ├── services/jeu.rs                            # cadres pose/etape : crédit « découverte », étoiles et record dans terminer
    ├── services/jeu_derivation.rs                 # formes carte_nom, carte_drapeau
    ├── services/jeu_tour.rs                       # départ, plateau (BFS), lancement d'étape, primes
    ├── services/jeu_pose.rs                       # zones → ISO2, composition de série, record
    ├── models/jeu_tour.rs                         # DTO plateau, étape, record, couverture
    ├── handlers/jeu_tour.rs                       # routes membre /api/jeu/pose/*, /api/jeu/tour/*
    ├── handlers/admin/jeu_tour.rs                 # GET /api/admin/jeu/tour/couverture
    └── routes.rs
uafricas_frontend/
├── public/sons/jeu/{juste,faux,serie,etoile,fin}.mp3 + LICENCES.md
├── public/images/jeu/griot/{accueil,bravo,oups,serie,fin}.svg + ../LICENCES.md
└── app/
    ├── composables/{usePoseLePays,useTourAfrique,useSonsJeu,useAdminTour}.ts
    ├── utils/carteAfrique.ts                      # + CADRAGES_REGION
    ├── components/common/CarteAfriqueValeurs.vue  # + cadrage, estCliquable, classePays
    ├── components/jeu/{Griot,PlateauTour,EcranFinJeu,EtoilesEtape}.vue
    ├── pages/activites/pose-le-pays.vue
    ├── pages/activites/tour-afrique/index.vue     # plateau
    ├── pages/activites/partie/[id].vue            # + bilan d'étape (étoiles, étape suivante)
    ├── pages/activites/index.vue                  # deux entrées « Pose le pays » et « Le Tour d'Afrique »
    └── pages/admin/activites/couverture-tour.vue
```

**Structure Decision** : monorepo existant, un fichier par domaine, sur le modèle des features 017 à 019. L'étape du Tour se joue dans la page de partie existante, qui gagne le bilan d'étape. « Pose le pays » a sa propre page, parce que la carte y est l'écran entier et qu'un clic vaut réponse (sans bouton « Valider »).

## Complexity Tracking

Sans objet : aucune violation de la constitution.
