# Recherche — Visites guidées de sites touristiques africains dans « Activités »

> Note de recherche (2026-12-03), préalable à une spec. **Proposition seulement** : aucune migration n'est créée, aucun fichier du dépôt n'est modifié hormis celui-ci.

## 1. Synthèse (10 lignes)

1. Une **visite guidée** = une suite d'**arrêts** (panoramas 360° ou photos) sur un site déjà présent dans `country_profile.site_touristique`, chaque arrêt pouvant porter une **épreuve** `jeu.epreuve` existante et des **points d'intérêt** à trouver dans l'image.
2. Viewer recommandé : **Photo Sphere Viewer v5** (MIT, plugins officiels *markers*, *virtual-tour*, *gyroscope*, *gallery*, *compass*), monté en composant `<ClientOnly>` ; plan B ultra-léger : **Pannellum** (MIT, 21 kB gzip).
3. Contenu utilisable en production sans négociation : **Wikimedia Commons** (licences libres, attribution), **Mapillary** (CC BY-SA 4.0), **nos propres prises de vue** et les **photos de fiche déjà hébergées sous `/uploads/`**.
4. Zamani (« All Rights Reserved ») et CyArk (CC BY-NC 4.0) : **lien sortant ou partenariat écrit** ; Google Street View : iframe Maps Embed possible (clé requise, gratuite) mais **hors de notre contrôle** (pas de points d'intérêt, pas de correction serveur).
5. Données : une requête **Wikidata SPARQL** testée renvoie **161 biens UNESCO** dans **48 pays** africains (159 avec coordonnées, 152 avec image Commons, 129 avec description FR) — de quoi pré-remplir/compléter les sites.
6. Le socle de jeu couvre déjà presque tout : horloge serveur, `evaluer` unique, `crediter` idempotent, cadres de partie, étoiles du Tour, Griot SVG + sons, `CarteAfriqueValeurs`.
7. Nouveau cadre de partie proposé : `'visite'` (pendant de `'etape'`), clé de crédit `visite:{uid}:{visite}` à la **première complétion** seulement, découverte d'épreuve inchangée.
8. Mécaniques : chasse aux points d'intérêt, quiz par arrêt, narration du Griot, carnet de voyage à tampons, mode explorateur libre, « où suis-je ? » à la GeoGuessr.
9. Risques principaux : poids des panoramas sur mobile africain (3G), droits d'image, gyroscope iOS (permission explicite).
10. Plan : **Démo** (1 visite codée en dur, 3 arrêts Commons) → **MVP** (tables, back-office, 5 visites) → **Complet** (Tour d'Afrique relié, carnet, multirésolution, contributions).

---

## 2. Comparatif des viewers 360°

| Critère | **Photo Sphere Viewer v5** | **Pannellum** | **Marzipano** | **A-Frame** |
|---|---|---|---|---|
| Licence | MIT (doc CC BY 3.0) | MIT | Apache-2.0 (dépôt `google/marzipano`, « not an official Google product ») | MIT |
| Poids | moyen : dépend de **three.js** (≈ 150–200 kB gzip avec three, estimation) | **21 kB gzip** (fichier unique, sans dépendance) | ≈ 55 kB gzip | lourd (three.js + moteur ECS, ≈ 300 kB+ gzip, estimation) |
| Visite multi-scènes | plugin `@photo-sphere-viewer/virtual-tour-plugin` : `nodes` + `links`, mode **client** (tout fourni) ou **serveur** (`getNode(id)` à la demande) | `scenes` + `firstScene` en JSON | oui (outil *Marzipano Tool* qui exporte une app) | à coder soi-même |
| Hotspots / points d'intérêt | plugin *markers* : texte, image, vidéo, polygones, événements de clic | hotspots `info`/`scene`/`custom` (+ `hotSpotDebug`) | hotspots HTML | entités 3D, à coder |
| Mobile / gyroscope | plugin *gyroscope*, tactile natif | `orientationOnByDefault` ; le README précise « mobile non officiellement supporté » | « tous navigateurs de bureau et mobiles » | WebXR natif (casques VR) |
| Multirésolution (tuiles) | adaptateurs *equirectangular-tiles* / *cubemap-tiles* | script `generate.py` (nona + Pillow) | cube tuilé (son point fort) | non |
| Intégration Vue/Nuxt | ESM + types TS, instanciation dans `onMounted`, `destroy()` au démontage, `<ClientOnly>` | script global ou iframe ; pas de types | script global | Web Components (pas de SSR) |
| Accessibilité | navigation clavier, boutons de barre ; markers en HTML donc annotables (`aria-label`) | clavier basique | à faire | faible hors VR |
| Maintenance | active (v5 courante, v3/v4 archivées) | maintenance lente | peu d'activité visible | active |

**Recommandation : Photo Sphere Viewer v5**, en import dynamique (`await import(...)`) dans un composant `jeu/visite/VisionneusePanorama.vue` sous `<ClientOnly>` — le poids de three.js n'est payé que sur la page de visite. Les plugins couvrent la mécanique sans code maison : *virtual-tour* en mode **serveur** (chaque arrêt chargé par `getNode`, ce qui permet au serveur de ne livrer la position des points d'intérêt qu'au moment voulu), *markers* pour les points à trouver, *gyroscope* sur mobile, *gallery* pour le mode explorateur. **Plan B** si le budget poids est critique : Pannellum (21 kB), hotspots suffisants pour la démo. Marzipano et A-Frame écartés (pas d'activité / trop lourd, pas de SSR).

> Sources : https://github.com/mpetroff/pannellum · https://pannellum.org/documentation/overview/ · https://photo-sphere-viewer.js.org/ · https://photo-sphere-viewer.js.org/plugins/virtual-tour.html · https://www.marzipano.net/

---

## 3. Sources de contenu

| Source | Ce qu'on y trouve | Licence / conditions | Verdict |
|---|---|---|---|
| **Prises de vue propres** (téléphone 360°, partenaires locaux, offices du tourisme) | panoramas sur mesure des sites de la plateforme | cession de droits écrite (modèle de la décharge Vidafrica `27c`) | **Production** — la voie durable |
| **Photos de fiche déjà hébergées** (`site_touristique.images`, 5 photos, `/uploads/`) | arrêts « photo » (non 360°) | déjà sous notre contrôle | **Production** (arrêts simples, démo immédiate) |
| **Wikimedia Commons** (catégorie « 360° panoramas », ≈ 1,6 M fichiers, sous-catégories par pays) | panoramas équirectangulaires, photos des sites UNESCO | uniquement licences libres (CC BY, CC BY-SA, CC0, domaine public), **attribution obligatoire par fichier** | **Production**, avec copie locale + crédit affiché (auteur, licence, lien) — https://commons.wikimedia.org/wiki/Category:360%C2%B0_panoramas |
| **Mapillary** | imagerie de rue, parfois 360°, villes africaines | **CC BY-SA 4.0** (depuis 2014), commercial autorisé avec attribution « Photos from Mapillary, CC BY-SA, by @auteur » et partage à l'identique ; obtention des originaux via API à vérifier | **Production** avec attribution — https://help.mapillary.com/hc/en-us/articles/115001770409 · https://blog.mapillary.com/update/2014/04/29/mapillary-drops-nc.html |
| **Sketchfab** (modèles 3D, dont le compte `zamaniproject`) | modèles 3D (ex. Palace Museum, Stone Town) | licence **par modèle** (CC BY / CC0 / CC BY-NC / standard) ; la licence standard interdit l'usage du fichier comme actif autonome ; l'iframe d'intégration dépend du réglage de l'auteur | **Iframe seulement**, modèle par modèle, si « embed » activé et licence non NC — https://sketchfab.com/licenses · https://sketchfab.com/zamaniproject/models |
| **Zamani Project** (UCT) | relevés 3D, panoramas et *panorama tours* : Lalibela, Gondar/Fasil Ghebbi, Kilwa, Meroe… | site : « © 2022 Zamani Project – All Rights Reserved », aucune licence de réutilisation publiée | **Lien sortant** ; **partenariat** à solliciter (info@zamani-project.org) — piste la plus prestigieuse — https://www.zamaniproject.org/ |
| **CyArk / Open Heritage 3D** | relevés 3D, médias dérivés | Data Use Policy : **CC BY-NC 4.0** ; Open Heritage 3D : licence variable par jeu, « la plupart non commerciaux » ; Tapestry interdit l'intégration dans des apps/visites commerciales | **Lien sortant** (ou accord écrit si la plateforme est jugée non commerciale — à faire valider) — https://www.cyark.org/data-use-policy · https://openheritage3d.org/faq · https://tapestry.cyark.org/contentUseEmbed |
| **Google Street View** (Maps Embed API, mode `streetview`) | panoramas existants de nombreuses villes | **clé API requise**, usage Embed « sans frais, illimité » ; paramètres `location`/`pano`, `heading`, `pitch`, `fov` ; conditions de service Google à relire (non vérifiées ici : page inaccessible) | **Iframe seulement** — aucun point d'intérêt, aucune copie, pas de correction serveur. Utile en « regard libre » d'un arrêt — https://developers.google.com/maps/documentation/embed/embedding-map |
| **Google Arts & Culture** | visites et récits (dont Open Heritage avec CyArk) | aucune API publique ; contenus des institutions partenaires | **Lien sortant uniquement** |
| **Wikidata** | coordonnées, image Commons, description, identifiant UNESCO | **CC0** | **Production** (données) |

**Interdit** : télécharger et réhéberger des panoramas Zamani, CyArk, Google ou des modèles Sketchfab sous licence standard ou NC ; extraire des images d'une iframe Street View.

---

## 4. Données : Wikidata SPARQL (testée)

Testée le 2026-12-03 sur `https://query.wikidata.org/sparql?format=json` avec un User-Agent générique. **Résultat : 161 biens, 48 pays ; 159 avec coordonnées, 152 avec image Commons, 129 avec description FR, 155 avec libellé FR.** Contient bien Lalibela, Grand Zimbabwe, Djenné, Tombouctou, Kilwa Kisiwani.

```sparql
# Sites du patrimoine mondial de l'UNESCO en Afrique (biens inscrits, hors composantes « 1602-004 »)
SELECT ?site (SAMPLE(?nom) AS ?nomFr) (SAMPLE(?idUnesco) AS ?id_unesco)
       (GROUP_CONCAT(DISTINCT ?iso2; separator=",") AS ?pays_iso2)
       (SAMPLE(?coord) AS ?coordonnees) (SAMPLE(?image) AS ?image_commons)
       (SAMPLE(?desc) AS ?description_fr)
WHERE {
  { SELECT DISTINCT ?pays ?iso2 WHERE {
      ?pays wdt:P30 wd:Q15 ; wdt:P297 ?iso2 ; wdt:P31 wd:Q6256 . } }
  ?site wdt:P1435 wd:Q9259 ;          # désignation : site du patrimoine mondial
        wdt:P757 ?idUnesco ;
        wdt:P17 ?pays .
  FILTER(!CONTAINS(?idUnesco, "-"))
  OPTIONAL { ?site wdt:P625 ?coord . }
  OPTIONAL { ?site wdt:P18 ?image . }
  OPTIONAL { ?site rdfs:label ?nom . FILTER(LANG(?nom) = "fr") }
  OPTIONAL { ?site schema:description ?desc . FILTER(LANG(?desc) = "fr") }
}
GROUP BY ?site
ORDER BY ?pays_iso2
```

Remarques : une première version sans sous-requête sur les pays et avec `schema:description` non agrégé a **expiré** (« upstream request timeout ») — garder la sous-requête. Sans le filtre `P1435`/`-`, on obtient 351 entités (composantes de biens en série). Les biens transfrontaliers ressortent avec plusieurs ISO2 (`"CI,GN"`). L'image P18 est une URL `Special:FilePath` : récupérer la **licence et l'auteur du fichier** via l'API Commons (`prop=imageinfo&iiprop=extmetadata`) avant toute copie. Usage proposé : seed **local** idempotent (résolution par `shared.pays.code_iso2`, jamais d'UUID en dur), ou outil admin « compléter depuis Wikidata » — l'identifiant `Q…` stocké permet la mise à jour.

---

## 5. Réutilisation de l'existant (lu dans le code)

- `country_profile.site_touristique` (`11_country_profile.sql`) : `nom`, `description`, `image_url`, `latitude/longitude`, `fiche_pays_id` ; `11d` ajoute `sous_type`, `verifie`, `images TEXT[]`, `avis_site` ; `11f` ajoute `site_web_url`. Page publique : `/opportunite-afrique/[id]/sites/[siteId]`.
- Les sites **alimentent déjà le jeu** : `type_source = 'site_touristique'` dans `jeu.v_source` (`37_jeu.sql`) et trois formes de dérivation dans `services/jeu_derivation.rs` ; `40_jeu_fil.sql` les admet comme source de photo. Une visite peut donc lier des épreuves **déjà dérivées** de son site.
- `jeu.epreuve` : `type_reponse IN ('choix','carte','ordre','paires')` (`38`), média photo/son, `etat` de revue, `SERVABLE_SQL` pour tout tirage.
- `jeu.partie.cadre` : `ck_partie_cadre` élargi à `'pose'`, `'etape'` (`44`) — on y ajouterait `'visite'`, la partie d'un arrêt étant une partie ordinaire à horloge serveur, corrigée par `evaluer`.
- `services/jeu.rs::crediter(conn, uid, montant, origine, reference_id, module_code, cle_idempotence)` : `ck_gain_origine` élargi à `'tour'` (`44`) → ajouter `'visite'`.
- `services/jeu_tour.rs` : `etoiles(bonnes, comptees)` (100/80/60 %), `TAILLE_ETAPE`, plateau **calculé à la lecture** — même principe pour la progression d'une visite (aucun état dérivé stocké).
- Front : Griot SVG (`public/images/jeu/griot/{accueil,bravo,fin,oups,serie}.svg`), sons `public/sons/jeu/`, `useSonsJeu`, `CarteAfriqueValeurs` (pour la carte des visites), `jeu/ludique/EcranFin`, `BilanPartie`.

---

## 6. Modèle de données proposé (NE PAS CRÉER — proposition)

Style : schéma `jeu`, UUID v4, `snake_case` français, `TIMESTAMPTZ`, CHECK plutôt qu'enum (convention du schéma `jeu`), soft delete sur le contenu éditorial, migration additive (`45_jeu_visites.sql`, supposant 37, 38 et 44).

```sql
-- ── 1. Visite : un parcours éditorialisé sur un site ─────────────────────────
CREATE TABLE IF NOT EXISTS jeu.visite (
    id                   UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    site_touristique_id  UUID         NOT NULL REFERENCES country_profile.site_touristique(id) ON DELETE RESTRICT,
    slug                 VARCHAR(160) NOT NULL,
    titre                VARCHAR(200) NOT NULL,
    accroche             TEXT,
    narration_intro      TEXT,                     -- texte du Griot à l'entrée
    audio_intro_url      VARCHAR(500),
    vignette_url         VARCHAR(500),
    difficulte           SMALLINT     NOT NULL DEFAULT 1,
    duree_estimee_min    SMALLINT,
    prime_completion     INT          NOT NULL DEFAULT 0,  -- score de jeu, jamais de points d'engagement
    wikidata_id          VARCHAR(20),               -- Q… pour resynchroniser
    etat                 VARCHAR(12)  NOT NULL DEFAULT 'brouillon',
    cree_par             UUID         REFERENCES iam.utilisateur(id) ON DELETE SET NULL,
    publie_at            TIMESTAMPTZ,
    created_at           TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at           TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    deleted_at           TIMESTAMPTZ,
    CONSTRAINT ck_visite_etat       CHECK (etat IN ('brouillon', 'publiee', 'retiree')),
    CONSTRAINT ck_visite_difficulte CHECK (difficulte BETWEEN 1 AND 3),
    CONSTRAINT ck_visite_prime      CHECK (prime_completion >= 0),
    CONSTRAINT ck_visite_publie     CHECK (etat <> 'publiee' OR publie_at IS NOT NULL)
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_visite_slug ON jeu.visite (slug) WHERE deleted_at IS NULL;

-- ── 2. Arrêt : une scène (panorama 360° ou photo) dans l'ordre du parcours ───
CREATE TABLE IF NOT EXISTS jeu.arret_visite (
    id                UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    visite_id         UUID         NOT NULL REFERENCES jeu.visite(id) ON DELETE CASCADE,
    ordre             SMALLINT     NOT NULL,
    titre             VARCHAR(200) NOT NULL,
    narration         TEXT,                        -- bulle du Griot
    audio_url         VARCHAR(500),                -- narration enregistrée (optionnelle)
    media_type        VARCHAR(12)  NOT NULL,
    media_url         VARCHAR(500) NOT NULL,       -- /uploads/jeu/visites/… ou URL d'iframe
    vignette_url      VARCHAR(500),
    cap_initial       REAL,                        -- yaw/pitch d'arrivée (degrés)
    inclinaison_initiale REAL,
    latitude          DECIMAL(10,7),
    longitude         DECIMAL(10,7),
    -- Traçabilité des droits : jamais d'arrêt publié sans crédit.
    credit_auteur     VARCHAR(250) NOT NULL,
    credit_licence    VARCHAR(40)  NOT NULL,       -- 'CC-BY-SA-4.0', 'CC0', 'cession', …
    credit_source_url VARCHAR(500),
    epreuve_id        UUID         REFERENCES jeu.epreuve(id) ON DELETE SET NULL, -- quiz de l'arrêt (optionnel)
    created_at        TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    updated_at        TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    deleted_at        TIMESTAMPTZ,
    CONSTRAINT ck_arret_media CHECK (media_type IN ('panorama', 'photo', 'iframe_sv')),
    CONSTRAINT ck_arret_ordre CHECK (ordre >= 1)
);
CREATE UNIQUE INDEX IF NOT EXISTS uq_arret_ordre ON jeu.arret_visite (visite_id, ordre) WHERE deleted_at IS NULL;

-- ── 3. Point d'intérêt : à trouver dans la scène ─────────────────────────────
-- La position n'est JAMAIS servie avant que le joueur ne l'ait trouvée
-- (même règle que « la bonne réponse ne part jamais avant la réponse ») :
-- le client envoie (cap, inclinaison) cliqués, le serveur tranche par tolérance.
CREATE TABLE IF NOT EXISTS jeu.point_interet (
    id              UUID         PRIMARY KEY DEFAULT uuid_generate_v4(),
    arret_id        UUID         NOT NULL REFERENCES jeu.arret_visite(id) ON DELETE CASCADE,
    libelle         VARCHAR(160) NOT NULL,
    indice          TEXT,                         -- « Cherchez la croix taillée dans la roche »
    explication     TEXT,                         -- révélée une fois trouvé
    cap             REAL         NOT NULL,        -- yaw, degrés [-180, 180]
    inclinaison     REAL         NOT NULL,        -- pitch, degrés [-90, 90]
    tolerance_deg   REAL         NOT NULL DEFAULT 8,
    obligatoire     BOOLEAN      NOT NULL DEFAULT TRUE,
    ordre           SMALLINT     NOT NULL DEFAULT 1,
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    deleted_at      TIMESTAMPTZ,
    CONSTRAINT ck_poi_cap         CHECK (cap BETWEEN -180 AND 180),
    CONSTRAINT ck_poi_inclinaison CHECK (inclinaison BETWEEN -90 AND 90),
    CONSTRAINT ck_poi_tolerance   CHECK (tolerance_deg BETWEEN 1 AND 45)
);

-- ── 4. Progression : l'unique source, états DÉRIVÉS à la lecture ────────────
CREATE TABLE IF NOT EXISTS jeu.progression_visite (
    utilisateur_id     UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    visite_id          UUID         NOT NULL REFERENCES jeu.visite(id) ON DELETE CASCADE,
    etoiles            SMALLINT     NOT NULL DEFAULT 0,
    commencee_at       TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    terminee_at        TIMESTAMPTZ,                -- première complétion, jamais réécrite
    updated_at         TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (utilisateur_id, visite_id),
    CONSTRAINT ck_progression_etoiles CHECK (etoiles BETWEEN 0 AND 3)
);

CREATE TABLE IF NOT EXISTS jeu.arret_franchi (
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    arret_id        UUID         NOT NULL REFERENCES jeu.arret_visite(id) ON DELETE CASCADE,
    partie_id       UUID         REFERENCES jeu.partie(id) ON DELETE SET NULL, -- quiz de l'arrêt
    franchi_at      TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (utilisateur_id, arret_id)
);

CREATE TABLE IF NOT EXISTS jeu.point_trouve (
    utilisateur_id  UUID         NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    point_id        UUID         NOT NULL REFERENCES jeu.point_interet(id) ON DELETE CASCADE,
    trouve_at       TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    PRIMARY KEY (utilisateur_id, point_id)
);

-- ── 5. Branchements au socle ─────────────────────────────────────────────────
ALTER TABLE jeu.partie DROP CONSTRAINT IF EXISTS ck_partie_cadre;
ALTER TABLE jeu.partie ADD CONSTRAINT ck_partie_cadre
    CHECK (cadre IN ('libre', 'entrainement', 'defi', 'duel', 'fil', 'pose', 'etape', 'visite'));
ALTER TABLE jeu.gain DROP CONSTRAINT IF EXISTS ck_gain_origine;
ALTER TABLE jeu.gain ADD CONSTRAINT ck_gain_origine
    CHECK (origine IN ('partie', 'defi', 'duel', 'concours', 'quiz', 'tour', 'visite'));
-- (+ règle d'engagement à 0 point `jeu_visite_terminee` et badges 1/10/25 visites,
--    sur le modèle de `jeu_tour_pays_reussi` en 44.)
```

**Crédits idempotents** (tous par `crediter`) :
- `visite:{uid}:{visite_id}` — prime de **première** complétion (`origine = 'visite'`, `reference_id = visite_id`) ; rejouer la visite ne rapporte plus.
- `visite:{uid}:{visite_id}:{k}` — prime par étoile k ∈ {1,2,3}, sur le modèle `tour:{uid}:{pays}:{k}` : améliorer son score paie la différence, jamais deux fois.
- `poi:{uid}:{point_id}` — petit gain par point d'intérêt trouvé (optionnel).
- Épreuve d'arrêt : clé de **découverte** existante `decouverte:{uid}:{epreuve}` — une épreuve déjà rencontrée ailleurs ne repaie pas.

**Étoiles** = `jeu_tour::etoiles(bonnes, comptees)` appliqué à (quiz réussis + points obligatoires trouvés) / total, épreuves injouables exclues — fonction partagée, pas recopiée.

**Routes** (proposition) : `GET /api/jeu/visites` (visiteur compris), `GET /api/jeu/visites/{slug}` (arrêts **sans** positions de points), `POST /api/jeu/visites/{id}/arrets/{arret}/viser` (`{cap, inclinaison}` → `{trouve, point?}`), `POST …/arrets/{arret}/partie` (ouvre une partie cadre `visite`), `POST /api/jeu/visites/{id}/terminer` (étoiles + crédits sous verrou de la ligne `progression_visite`) ; admin `/api/admin/jeu/visites/**` (CRUD, ordre, placement des points en cliquant dans le viewer — le plugin *markers* rend le placement trivial).

---

## 7. Parcours utilisateur

1. **Découvrir** : sur `/activites`, carte « Visites guidées » ; page `/activites/visites` = carte d'Afrique (`CarteAfriqueValeurs`) colorée par visites disponibles + liste filtrable par pays / difficulté.
2. **Entrer** : `/activites/visites/[slug]` — le Griot (`accueil.svg`) présente le site en 2–3 phrases (+ audio optionnel), crédits visibles, bouton « Commencer la visite ».
3. **Arrêt 1…n** : panorama plein écran ; bulle de narration ; **mission** affichée (« Trouvez 2 détails ») ; le joueur oriente la vue (doigt ou gyroscope) et touche ce qu'il croit être le détail → le serveur tranche, le marker apparaît avec l'explication (`bravo.svg` / `oups.svg`).
4. **Quiz de l'arrêt** : une épreuve (choix, carte, ordre, paires) sous horloge serveur ; la correction et l'explication suivent la réponse.
5. **Passage** : flèche « arrêt suivant » (lien du plugin *virtual-tour*), mini-carte du parcours ; possibilité de quitter et reprendre (progression persistée).
6. **Fin** : `EcranFin` — étoiles, gain, **tampon** du site dans le carnet de voyage, lien vers la fiche `/opportunite-afrique/[id]/sites/[siteId]` (« Préparer un vrai voyage ») et vers l'étape du Tour d'Afrique du pays.
7. **Rejouer / explorer** : mode explorateur libre (sans horloge, sans gain) pour revoir tous les arrêts.

---

## 8. Mécaniques ludiques (références et adaptation)

| Mécanique | Référence | Adaptation UAfricas |
|---|---|---|
| **Chasse aux détails** dans le panorama | chasses au trésor muséales, *cherche-et-trouve* | points d'intérêt jugés **côté serveur** (tolérance angulaire), indice textuel, révélation après trouvaille |
| **« Où suis-je ? »** | GeoGuessr | arrêt mystère : le joueur place le site sur la carte (`type_reponse = 'carte'`, déjà existant) ; score selon la distance ou le pays |
| **Quiz par arrêt** | Google Expeditions (questions du guide à chaque scène) | une `jeu.epreuve` liée à l'arrêt, idéalement dérivée du site lui-même |
| **Narration du Griot** | audioguides de musée | bulle + audio court (≤ 45 s) par arrêt, sous-titrée ; expressions du Griot (`accueil`, `bravo`, `oups`, `fin`) |
| **Carnet de voyage à tampons** | passeports de parcs nationaux, *passeport musée* | un tampon SVG par visite terminée sur `/mon-compte/activites` ; badges 1/10/25 visites (distinction à 0 point d'engagement) |
| **Étoiles et rejouabilité** | jeux mobiles à niveaux | étoiles 100/80/60 % comme le Tour ; prime par étoile idempotente |
| **Mode explorateur libre** | Street View, visites virtuelles de musées | toute visite terminée se revoit sans horloge ; galerie des arrêts (plugin *gallery*) |
| **Visite du jour / Journée d'un pays** | défis quotidiens | une visite mise en avant le jour de la Journée du pays : le multiplicateur `jeu_journee::multiplicateur_epreuve` s'applique tel quel aux quiz d'arrêt |

---

## 9. Risques

- **Poids des panoramas (mobile, 3G)** : un équirectangulaire 8192 px pèse 5–15 Mo. Mesures : servir en **4096 px WebP/JPEG progressif** (Pannellum recommande ≤ 4096, 8192 toléré), vignette floue d'attente, **chargement de l'arrêt n+1 seulement** (mode serveur du plugin), tuiles multirésolution au lot « complet ». Réencodage systématique à l'upload (comme `image_validation::photo_et_vignette`), **EXIF/GPS retirés**.
- **Droits** : chaque arrêt porte `credit_auteur`/`credit_licence` NON NULL ; CC BY-SA impose de republier un panorama **modifié** sous CC BY-SA ; rien de Zamani/CyArk/Google n'est copié ; crédits affichés dans la scène.
- **Mobile / gyroscope** : iOS exige une permission explicite (`DeviceOrientationEvent.requestPermission`) sur geste utilisateur → bouton « Activer le mouvement », jamais automatique ; le README Pannellum signale le mobile comme non officiellement supporté (raison de plus pour PSV).
- **Triche** : positions des points jamais envoyées avant trouvaille ; limitation du nombre de « visées » par arrêt (ex. 10) pour éviter le balayage systématique.
- **SSR** : viewer WebGL client uniquement (`<ClientOnly>`, import dynamique) ; la page reste indexable par le texte (titre, narration, crédits, Open Graph).
- **Accessibilité** : alternative texte de chaque arrêt, navigation clavier des points, transcriptions des audios ; mode « photo » pour appareils sans WebGL.
- **Iframe Street View** : non jouable (aucun hotspot ni correction), conditions Google à relire avant prod ; à cantonner au « regard libre ».
- **Contenu** : peu de panoramas libres pour certains pays ; prévoir les arrêts « photo » (5 photos déjà sur la fiche) pour couvrir les 55 pays.

---

## 10. Plan en lots

**Lot 0 — Démo client (aujourd'hui, sans backend)**
- Page `/activites/visites/demo` avec Photo Sphere Viewer (ou Pannellum via CDN), 1 visite codée en dur, 3 arrêts tirés de Wikimedia Commons (licence vérifiée fichier par fichier, crédits affichés), 2 points d'intérêt jugés côté client, 1 quiz, Griot existant, écran de fin.
- Objectif : montrer la sensation ; ne pas présenter la correction client comme définitive.

**Lot 1 — MVP**
- Migration additive `45_jeu_visites.sql` (§ 6), services `jeu_visite.rs` (visée, terminer, étoiles via `jeu_tour::etoiles`), handlers membre + admin, cadre `'visite'`, origine `'visite'`, clés idempotentes.
- Back-office `/admin/activites/visites/**` : création, upload panorama réencodé, placement des points en cliquant, liaison d'épreuves (dont dérivées du site).
- Front `useVisites`, `useAdminVisites`, `components/jeu/visite/{VisionneusePanorama,BulleGriot,MissionArret,CarnetTampons}`, pages `/activites/visites{,/[slug]}`.
- 5 visites (Lalibela, Grand Zimbabwe, Djenné, Tombouctou, île de Gorée) en arrêts photo/Commons ; seed local idempotent.

**Lot 2 — Complet**
- Lien avec le Tour d'Afrique (une visite déverrouillée par pays réussi, ou bonus d'étoile), Journée d'un pays, carte « visite » dans le fil.
- Carnet de voyage, badges, mode explorateur, audio du Griot enregistré.
- Multirésolution (tuiles), gyroscope, outil admin « compléter depuis Wikidata » (requête § 4 + licences Commons).
- Contributions de membres (panoramas proposés, modération avant publication, cession de droits), partenariat Zamani / offices du tourisme.
