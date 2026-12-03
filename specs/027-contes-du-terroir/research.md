# Recherche : Contes du terroir (027)

Chaque décision suit le format : **Décision**, **Pourquoi**, **Alternatives écartées**. Les références de code renvoient à l'état du dépôt au 2026-12-03.

---

## R1. Tables propres, mécanique des visites reprise

**Décision.** Le conte a ses propres tables (`jeu.conte`, `jeu.scene_conte`, …) et son propre service `services/jeu_conte.rs`. Il reprend la **mécanique** des visites guidées :
- la fonction pure `jeu_visite::distance` pour juger un détail caché ;
- les seuils `SEUIL_INDICE_RENFORCE` (5) et `SEUIL_PASSER` (10) ;
- la règle « tentative en cours unique » par index partiel ;
- `jeu_tour::etoiles` pour les étoiles ;
- `moteur::crediter` pour les primes.

**Pourquoi.** Une visite est rattachée à un site touristique (`site_touristique_id NOT NULL`), n'a ni provenance, ni relecture, ni pari, ni personnage. L'élargir obligerait à rendre ces colonnes facultatives et à mettre partout des `CASE nature`. Deux tables qui se ressemblent mais ne se croisent jamais restent lisibles. Une table polymorphe qui change de sens selon une colonne, non.

**Alternatives écartées.**
- Ajouter `nature = 'conte'` à `jeu.visite` : contraintes affaiblies pour les deux usages.
- Factoriser un « parcours » abstrait commun aux deux : trop tôt avec deux cas seulement (Principe V).

---

## R2. Le quiz final est une partie ordinaire, jouée à la fin

**Décision.**
- Au commencement d'une lecture, le service fige la série des épreuves du quiz. Ce sont 3 à 5 épreuves servables, prises d'abord parmi celles dérivées du conte, complétées par les épreuves liées à la main (`jeu.conte_epreuve`).
- Il crée **une** partie de cadre `conte` avec ces `epreuve_ids`, comme `ouvrir_ou_reprendre` des visites.
- Le quiz se joue par les **routes existantes** des parties (`/api/jeu/parties/{id}/…`), après la dernière scène.
- `terminer` exige que la partie soit close, puis compte les bonnes réponses.

**Pourquoi.** Horloge du serveur, correction, épreuve injouable, temps majoré : tout existe déjà. Contrairement aux visites, le quiz n'est pas réparti entre les arrêts. Il vient en bloc à la fin, donc le service n'a pas à décider du moment où chaque question est servie (pas d'équivalent de `servir_quiz`).

**Alternatives écartées.**
- Une question par scène : elle interromprait le récit.
- Un quiz propre au conte : un deuxième moteur de correction.

---

## R3. Quatre formes de dérivation, source `conte`

**Décision.** Nouveau module de jeu `contes` (route `/activites/contes`), nouveau `type_source = 'conte'` dans `jeu.v_source`. La source est visible si le conte est **approuvé ou publié**, non retiré. Quatre formes s'ajoutent à `FORMES` :

| Forme | Type | Contenu |
|---|---|---|
| `conte_ordre_scenes` | ordre | 4 titres de scènes, tirés en gardant leur ordre relatif |
| `conte_paires_personnages` | paires | 3 à 5 personnages du conte ↔ leur trait |
| `conte_morale` | choix | la morale du conte parmi les « fausses morales » écrites par l'auteur |
| `conte_peuple_carte` | carte | le pays principal du conte (seulement si un pays principal est défini) |

**Les mauvaises réponses de la morale sont écrites par l'auteur** (`conte.morales_leurres TEXT[]`, 2 à 3 phrases). Avec 3 contes au départ, tirer des leurres dans les autres contes donnerait toujours les mêmes, et une morale d'un autre conte peut être juste aussi.

**L'empreinte** de la source couvre les titres de scènes, les noms et traits des personnages placés, la morale, les leurres et le pays principal. Changer l'un d'eux renvoie l'épreuve concernée en revue, selon la règle existante des empreintes.

**Pourquoi.** C'est le chemin standard de tous les modules : « dériver puis revoir ». L'écran `/admin/activites/revue` sert sans changement.

**Ordre imposé** : soumettre → relecture approuvée → dériver et revoir → publier. Publier exige au moins 3 épreuves servables (FR-017). On dérive d'un conte approuvé et non d'un brouillon, pour ne pas produire des questions sur un texte que la relecture va changer.

**Alternatives écartées.**
- Saisie manuelle seule : 15 épreuves à écrire par conte.
- Leurres tirés des proverbes Codimoi : un proverbe et une morale ne se lisent pas de la même façon, le bon choix se repère au style.

---

## R4. Paris : la suite est un secret de scène, la narration est découpée autour

**Décision.**
- Une scène porte ses fragments de narration, chacun marqué `avant_pari` ou `apres_pari`.
- Les fragments `apres_pari` d'une scène à pari **ne partent pas** avec la scène. Ils sont renvoyés par `POST …/pari` avec la vraie suite, une fois le choix enregistré (`jeu.pari_lecture`, clé primaire `(lecture, pari)` : le premier choix gagne, le second reçoit 409 et la révélation déjà faite).
- Les suites sont **stockées mélangées** et servies sans indice, comme les propositions d'épreuve. La bonne est un rang (`bonne_suite SMALLINT`), une seule colonne. « Exactement une vraie suite » est vrai par construction.
- La scène suivante ne part qu'au franchissement de la courante. Elle ne peut donc pas trahir la suite.

**Le mode veillée** (visiteur, ou conte terminé) sert la scène entière, suite comprise. Un membre pourrait l'ouvrir pour connaître les suites, mais **un pari ne rapporte rien** (FR-016). Le seul secret qui compte pour le score est la position des détails, et la veillée ne les sert pas.

**Pourquoi.** Un pari dont la réponse est déjà dans la page n'est pas un pari, et la vraie suite se lit dans la narration qui suit. Découper la narration est le seul moyen de garder les deux secrets ensemble.

**Alternatives écartées.**
- Masquer la suite côté client : elle se lirait dans les échanges (SC-003).
- Une scène = un pari en fin de scène : impose une forme d'écriture au conteur.

---

## R5. Voix : un enregistrement par fragment, le sous-titre est le fragment

**Décision.**
- L'audio se rattache au **fragment**, pas à la scène : `fragment_conte.audio_url` (français) et `audio_langue_url` (langue d'origine), facultatifs.
- Le sous-titre est le texte du fragment, affiché pendant sa lecture. Pour la voix en langue d'origine, `texte_langue` (transcription) est affiché au-dessus du texte français.
- Format accepté : MP3, reconnu par sa signature (`admin::jeu::format_audio`), passé par ffmpeg en copie sans **aucune** métadonnée (`-map_metadata -1 -c copy`, comme `services/video.rs`), 1,5 Mo au plus par fragment.

**Pourquoi.**
- Le découpage du R4 l'impose : un audio de scène entière contiendrait la suite du pari.
- Il rend aussi inutile toute synchronisation temporelle : pas de fichier de minutage, pas d'éditeur de sous-titres.
- En 3G, de petits fichiers chargés au fil de la scène vont mieux qu'un long.

**Alternatives écartées.**
- Un audio par scène plus des minutages (WebVTT) : un éditeur de plus, et la suite dans le fichier.
- La synthèse vocale : contraire à l'objet même, qui est de garder la voix du conteur.

---

## R6. Décor en trois couches, coordonnées sur le plan médian

**Décision.**
- Une scène a trois couches : `fond`, `milieu`, `avant`. Le fond est une image opaque ; le milieu et l'avant-plan ont de la transparence.
- Le défilement est horizontal (défilement natif du conteneur, flèches au clavier). Le fond défile à 0,5 fois la vitesse du plan médian et l'avant-plan à 1,3 fois, par `transform` lié à `scrollLeft`.
- **Personnages et détails vivent sur le plan médian.** Leurs positions `u, v ∈ [0, 1]` sont relatives à sa largeur et sa hauteur. Un clic est ramené à ce repère par le client, et le serveur juge avec `distance(nature = 'photo', …)`.
- `prefers-reduced-motion` : les trois couches défilent ensemble, sans effet de profondeur (FR-029).
- Aucune dépendance nouvelle.

**Formats** (réencodage systématique, aucune métadonnée, nom opaque sous `uploads/jeu/contes/`) :

| Couche | Format | Taille |
|---|---|---|
| Fond | JPEG q80 | 2 400 px de large au plus |
| Milieu, avant-plan | WebP sans perte avec transparence | 2 400 px de large au plus |
| Silhouette de personnage | WebP sans perte avec transparence | 600 px de haut au plus |
| Couverture | JPEG | 1 200 px, vignette 480 px |

La caisse `image` 0.25 a déjà les fonctionnalités `png` et `webp` (encodeur sans perte) : aucune dépendance nouvelle. Le style « théâtre d'ombres » (aplats, peu de couleurs) se compresse très bien sans perte.

**Objectif de poids** : 200 Ko par scène hors audio (450 Ko au départ, abaissé à la recette : 450 Ko demandent environ 9 s en « Slow 3G », au-delà des 5 s de SC-002). C'est contrôlé à l'enregistrement : une scène qui dépasse est signalée à l'auteur sans être bloquée.

**Pourquoi.** Trois couches suffisent à l'effet « on se déplace dans la scène » demandé, sans moteur 2D. Fixer le repère sur une seule couche évite de juger un clic dans un plan qui bouge à une autre vitesse.

**Alternatives écartées.**
- Canvas ou moteur 2D (PixiJS) : une dépendance lourde pour trois images qui glissent.
- SVG téléversés : un SVG peut porter du script ; `media_externe` les refuse déjà.

---

## R7. Personnages : répertoire partagé, placement par scène

**Décision.**
- `jeu.personnage_conte` est un répertoire indépendant des contes (nom, nom en langue, langue, trait, symbolique, tradition, silhouette, crédit).
- `jeu.scene_personnage` place un personnage dans une scène (u, v, échelle, miroir).
- La fiche ouverte au toucher est celle du répertoire. La modifier ne touche pas à l'empreinte de relecture des contes (cas limite de la spec), **sauf** le nom et le trait, qui entrent dans l'empreinte de dérivation (R3) : une épreuve « paires » sur un trait changé doit être revue.

**Pourquoi.** Leuk, Bouki, Anansi, Kalulu reviennent de conte en conte. Les ressaisir dupliquerait leur symbolique et la ferait diverger.

---

## R8. Relecture culturelle par empreinte d'approbation

**Décision.**
- Une fonction SQL `jeu.empreinte_conte(conte_id)` calcule un md5 de tout ce que la relecture garantit : provenance, pays, morale, leurres, scènes (titres, fragments, paris et suites, « Le saviez-vous ? », personnages placés), variantes. Elle ne couvre ni les fiches du répertoire, ni les médias décoratifs. Une illustration remplacée ne change pas le récit.
- L'approbation, écrite dans `jeu.relecture_conte`, mémorise l'empreinte relue.
- Un conte est **servable** quand :
  - `etat = 'publie'` ;
  - sa dernière approbation porte l'empreinte **courante**.
- Toute écriture admin qui touche le contenu remet `etat = 'en_relecture'` si le conte était publié (FR-038). Si un chemin l'oublie, la garde de servabilité rattrape quand même : un conte modifié n'est jamais servi sans nouvelle relecture.
- Le droit de relire est une **permission** `conte.relire` (`iam.permission`), ajoutée au rôle `super_admin` seulement. L'administration l'attribue aux relecteurs par la gestion des rôles existante. La qualité du relecteur (conteur, chercheur, membre de la communauté…) est saisie **à chaque décision**.
- En production, un auteur ne peut pas approuver son propre conte (`cree_par <> relecteur`), sauf si la variable `CONTE_AUTO_RELECTURE=true` est posée (en local seulement).

**Machine d'états** :

```
brouillon ──soumettre──▶ en_relecture ──approuver──▶ approuve ──publier──▶ publie
    ▲                          │                                             │
    └────────renvoyer (motif)──┘        modification du contenu ◀────────────┘
                                         (→ en_relecture)
publie | approuve ──retirer (motif, source ?)──▶ retire
```

**Pourquoi.** « Toute modification repasse en relecture » est impossible à tenir par discipline sur une dizaine de routes d'édition. L'empreinte en fait une propriété vérifiée à la lecture. C'est la même idée que `source_empreinte` des épreuves.

**Alternatives écartées.**
- Versionner les contes (deux versions servies en parallèle) : hors MVP (hypothèse de la spec).
- Un nouveau type de compte « relecteur » : la permission suffit.

---

## R9. Provenance : colonnes du conte, garde de soumission en SQL et dans l'API

**Décision.**
- La provenance vit sur `jeu.conte` : un conte a une seule provenance, une table à part n'apporterait rien.
- Les pays sont dans `jeu.conte_pays (conte_id, pays_id, principal)`, avec un index unique partiel pour au plus un pays principal.
- La région reste facultative et ne sert que si aucun pays n'est donné.
- Le CHECK `ck_conte_soumis` rend une provenance incomplète **inexprimable** hors brouillon : peuple, langue, type de source, licence et contexte requis. Pour une `collecte_orale` : conteur, collecteur, date et `consentement_atteste`. Pour une `reecriture` : auteur de la réécriture et références.
- L'API nomme le champ manquant avant d'en arriver là (400 avec la liste).
- Licences : liste fermée identique à la migration 47 (`domaine_public`, `cc0`, `cc_by`, `cc_by_sa`, `cession`), en CHECK sur le conte, chaque couche, chaque silhouette et chaque enregistrement.

---

## R10. Signalement : table du jeu, jamais de retrait automatique

**Décision.**
- `jeu.signalement_conte (conte_id, utilisateur_id, motif, texte)`, unique par membre et conte.
- Motifs : `sacre`, `inexact`, `irrespectueux`, `droits`, `autre`.
- Le signalement apparaît dans l'écran existant `/admin/activites/signalements`, avec une nouvelle section.
- Il n'y a **aucun seuil de suspension**, contrairement aux contributions (FR-032). Un conte relu par un référent ne disparaît pas sur des votes. L'administration le renvoie en relecture ou le retire.

**Retrait à la demande de la source** (FR-040) :
- `retirer` avec `motif_retrait = 'source'` passe le conte en `retire` ;
- il **supprime du disque** les fichiers audio du conte et vide leurs URL ;
- il journalise l'action dans l'audit.
Le carnet lit `etat` et `motif_retrait` pour afficher « retiré à la demande de la source ».

---

## R11. Lecture et mode veillée

**Décision.**
- `jeu.lecture_conte` suit le schéma de `tentative_visite` : une seule en cours par membre et conte, `partie_id`, étoiles, `bonnes`/`comptees` figées à la fin.
- Avancement :
  - `scene_lecture (lecture, scene, essais_manques, franchie_at)` ;
  - `detail_lecture (lecture, detail, issue)` ;
  - `pari_lecture (lecture, pari, choix, juste)`.
- Le carnet et la scène courante **se déduisent**, rien n'est stocké en double.

**Mode veillée** : `GET /api/jeu/contes/{slug}/veillee` (public). Il sert toutes les scènes, fragments, voix, personnages, « Le saviez-vous ? », suites et variantes, sans aucun détail caché. La page le charge scène par scène (`?scene=k`) pour tenir l'objectif 3G (FR-027). Il est ouvert à tous pour un conte servable, et au membre pour un conte qu'il a terminé, même s'il a été modifié depuis.

**Étoiles** (FR-019) : `jeu_tour::etoiles(bonnes, comptees)`, où :
- `comptees` = épreuves du quiz non injouables + détails cachés ;
- `bonnes` = bonnes réponses + détails trouvés.
Un détail passé compte comme manqué. Les paris n'entrent pas dans le calcul.

**Primes** : `jeu.regles.prime_conte` (30) et `prime_etoile_conte` (15), clés `conte:{uid}:{conte}` et `conte:{uid}:{conte}:{k}`, origine de gain `conte`.

**Distinctions** à 0 point :
- règle `jeu_conte_termine`, notée par `engagement` à la **première** complétion de chaque conte, comme les visites ;
- badges `jeu_conte_1` « Auditeur de la veillée », `jeu_conte_5` « Gardien des contes », `jeu_conte_15` « Maître de la parole ».

---

## R12. Contenu de départ : seed généré, illustrations dans le dépôt

**Décision.** Même méthode que les seeds 014 à 017 :
- `seeds/outils/contes_contenu.json` porte les 3 contes, réécrits pour UAfricas, avec provenance, scènes, fragments, paris, détails, personnages, variantes et leurres ;
- `seeds/outils/generer_020_contes.py` le transforme en `seeds/020_jeu_contes.sql`, idempotent, sans UUID en dur ;
- les médias (couches, silhouettes, audios) sont rangés sous `uafricas_frontend/public/medias-contes/` avec `catalogue.json` et `LICENCES.md`, et copiés par `seeds/020_jeu_contes.sh <conteneur>` (ffmpeg pour l'audio, réencodage pour les images).

Le seed pose les contes en état `approuve`, avec une relecture au nom du relecteur réellement désigné par le client. **Le seed ne publie pas** : la publication passe par l'API, après dérivation et revue des épreuves, pour respecter l'ordre du R3.

**Tant que le client n'a ni illustrations commandées ni voix enregistrées**, le générateur produit des silhouettes et décors **provisoires** dessinés pour UAfricas en SVG, puis rastérisés en WebP au build du seed (licence CC BY-SA UAfricas). Le seed ne contient alors aucune voix (elle est facultative, FR-009). C'est noté dans `LICENCES.md` comme provisoire.

**Contes proposés** (spec, hypothèses) :
- Anansi et la boîte aux histoires (Akan) ;
- un conte d'Abunuwasi (Swahili) ;
- un conte de Kalulu (Chewa et Bemba).
Leuk et Bouki (Wolof) servent de variante. **Les trames viennent de sources libres ou d'archives du domaine public, citées une par une dans le JSON** ; le texte est réécrit, jamais recopié.
