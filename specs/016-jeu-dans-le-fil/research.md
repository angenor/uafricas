# Recherche : le jeu entre dans le fil d'actualité (016)

Chaque décision suit le format Décision / Raison / Alternatives écartées.

## R1. Où vivent les cartes de jeu du fil

**Décision** : un seul endpoint `GET /api/jeu/fil` (authentification FACULTATIVE) renvoie la liste des cartes de jeu disponibles pour le lecteur. La page d'accueil l'appelle en parallèle de ses 13 sources et intercale les cartes côté client.

**Raison** : le fil est déjà assemblé côté client (`pages/index.vue`, `Promise.allSettled` sur 13 sources). Une 14ᵉ source qui renvoie des cartes déjà prêtes respecte ce modèle. Le serveur choisit le CONTENU (quelle manche, quelle affirmation, quels résultats, pour qui), le client choisit la PLACE (FR-022). L'échec de l'appel ne touche pas les autres sources (FR-026), par construction de `allSettled`.

**Alternatives écartées** :
- un agrégateur serveur du fil entier : réécriture des 13 sources, hors périmètre ;
- un endpoint par type de carte : 4 appels de plus par chargement du fil, pour rien.

## R2. Intercalation

**Décision** : fonction pure `intercalerCartesJeu(publications, cartes)` dans `app/utils/`.
- Première carte après la 2ᵉ publication, puis une toutes les 6.
- Alternance des types (on ne pose jamais deux cartes du même type à la suite : la carte suivante d'un autre type est prise en priorité).
- Une seule carte par bataille.
- Fil de moins de 3 publications : au plus 2 cartes en fin.
- Le filtre « Activités » ne renvoie que les cartes ; les autres filtres thématiques n'en renvoient aucune.
- Le tri « Tendances » s'applique aux publications, puis on intercale.

**Raison** : pure et testable à la main sur un tableau ; le fil n'a ni pagination ni défilement infini (30 éléments par source), le calcul se fait une fois.

**Alternatives écartées** :
- un champ `position` donné par le serveur : le serveur ne connaît pas l'ordre final du fil (tri et filtres sont côté client).

## R3. Cycle d'une bataille résolu à la lecture

**Décision** : `services/jeu_bataille.rs::resoudre_bataille(conn, bataille_id)`, appelée par TOUTE lecture ou écriture qui touche une bataille (fil, page publique, vote, back-office), sur le modèle de `resoudre_duel` et `resoudre_concours`.

Elle s'exécute dans une transaction qui verrouille la ligne `jeu.bataille` (`SELECT … FOR UPDATE`), puis :
1. si la manche ouverte est échue ou si l'une de ses deux photos n'est plus présentable : elle la clôt ;
2. si la bataille est publiée sans manche ouverte : elle ouvre la suivante ;
3. si aucun challenger ne reste : elle termine la bataille.

**Raison** :
- aucune tâche de fond (contrainte du schéma `jeu`) ;
- le verrou de ligne garantit une clôture unique en cas de lectures simultanées (spec, cas limites) ;
- l'index unique partiel « une manche ouverte par bataille » en est la ceinture.

**Coût** : une ligne verrouillée par bataille et par lecture. Le fil lit au plus 3 batailles ; le verrou n'est pris que si une transition est due. On lit d'abord sans verrou et on ne verrouille que si `echeance_at <= NOW()`, ou si une photo est devenue non présentable (une jointure sur `jeu.v_source`).

**Alternatives écartées** : un `pg_cron` ou une tâche tokio périodique, qui contredisent la règle « aucune tâche de fond ».

## R4. La file du roi de la colline

**Décision** :
- Chaque photo porte `rang` (ordre de la file) et `a_concouru` (elle a déjà été tenant initial ou challenger).
- La première manche oppose les deux premiers rangs présentables.
- Le challenger suivant est la photo présentable de plus petit rang dont `a_concouru = FALSE`.
- Une photo ajoutée naît avec `a_concouru = FALSE` : elle prend son tour à la suite (US2, scénario 5).
- Ajouter une photo à une bataille terminée la repasse « publiée » (relance).

**Raison** : la file reste lisible et réordonnable par l'administration tant qu'une photo n'a pas concouru.

**Égalité et absence de voix** : le tenant reste en place sans victoire ajoutée (FR-007).

**Photo retirée ou dont la source disparaît** :
- c'était le tenant : la manche est close, le challenger devient tenant, sans victoire ajoutée ;
- c'était le challenger : la manche est close, le tenant reste, sans victoire.

## R5. Cote Elo

**Décision** : départ à 1 000, facteur K = 24, attente classique `E = 1 / (1 + 10^((Rb − Ra) / 400))`.
- Mise à jour des deux photos à CHAQUE voix comptée, dans la transaction du vote.
- Stockage en `DOUBLE PRECISION`, affichage arrondi à l'entier.

**Raison** :
- K = 24 reste lisible avec peu de votants (une voix déplace la cote de 12 points entre deux photos égales) ;
- le classement par thème bouge à chaque vote, comme demandé (« classement vivant ») ;
- le flottant évite l'érosion des arrondis sur des milliers de voix.

**Concurrence** : le vote verrouille la ligne de la manche (`FOR UPDATE`). Les deux lectures-écritures de cote sont donc sérialisées par manche ; une même photo n'est que dans une seule manche à la fois.

**Alternatives écartées** :
- Bradley-Terry recalculé à la lecture : plus juste, mais coûte un recalcul sur tout l'historique à chaque affichage, et n'est pas nécessaire à ce volume ;
- un simple pourcentage de victoires : ne départage pas une photo qui n'a battu que des photos faibles.

## R6. Anti-fraude des voix

**Décision** : `comptee = (utilisateur.created_at < manche.ouverte_at)`.
- Seul `garde_joueur` (compte `actif`) peut voter.
- La voix non comptée est enregistrée sans être exposée au votant.
- Le résultat qu'il voit après son vote est le même que celui des autres (voix comptées seulement).

**Raison** : même règle silencieuse que les concours, réduite à son cas le plus net (comptes fabriqués pendant la manche). La détection des préférences systématiques des concours suppose de nombreuses confrontations par votant, ce qu'une manche à une voix n'offre pas.

## R7. Pays majoritaire d'une photo

**Décision** : `pays_id` FIGÉ sur la voix à l'écriture, avec `COALESCE(pays_origine_id, pays_residence_id)`, comme `jeu.gain`.
- Le pays majoritaire d'une photo est le `pays_id` le plus fréquent parmi ses voix comptées non nulles.
- En cas d'égalité, on prend le pays de la voix la plus ancienne.

**Raison** : cohérent avec le Championship ; un changement de profil ne réécrit pas l'histoire d'une manche.

## R8. Photos : copie, nettoyage, vignette

**Décision** : une photo de bataille POSSÈDE ses fichiers, comme les épreuves à image de la feature 014 (`copier_media`).
- **Photo choisie dans une fiche** (recette, site, personnalité) : l'image de la fiche est copiée sous `uploads/jeu/batailles/`.
- **Photo déposée** : elle suit le même traitement.

Dans les deux cas, l'image est TOUJOURS décodée puis réencodée en JPEG, ce qui élimine EXIF et GPS. On produit deux fichiers :
- **grand format** : 1 600 px au plus de côté, qualité 82 ;
- **vignette** : 480 px de large, qualité 72.

La fiche d'origine n'est pas copiée, seulement LIÉE (`type_source`, `source_id`) : sa visibilité (`jeu.v_source.visible`) dit si la photo reste présentable (FR-014).

**Raison** :
- `normaliser_photo` conserve les octets d'origine quand l'image est déjà petite, donc ses métadonnées ; il ne suffit pas pour FR-003 ;
- la vignette tient FR-027 et SC-006 (environ 30 à 60 Ko par photo dans le fil) ;
- la copie protège la bataille contre un lien externe cassé ou révélateur (défaut relevé sur les images source servies telles quelles dans la feature 014).

**Alternatives écartées** :
- servir l'URL d'origine : fuite de métadonnées, lien cassable, aucune vignette.

## R9. « Vrai ou fake ? » sans partie de 10

**Décision** : une réponse du fil crée une partie à cadre `'fil'` d'UNE seule épreuve, `etat = 'terminee'`. La réponse est écrite dans `jeu.reponse` avec `cadre = 'fil'` et `rang = 1`.
- La migration élargit le CHECK `ck_partie_cadre` à `'fil'`.
- Un index unique partiel `(utilisateur_id, epreuve_id) WHERE cadre = 'fil'` empêche deux réponses.
- La correction passe par `evaluer` et le gain par `crediter` (clé `reponse:{id}`, montant `score_pour(difficulte)`, sans bonus de rapidité).

**Raison** : on réutilise TOUT, sans contournement :
- l'anti-jointure « jamais répondu » du tirage exclut d'office l'épreuve des parties futures (FR-018) ;
- l'idempotence du gain ;
- le Championship ;
- la clé opaque de correction.

`jeu.reponse.partie_id` est `NOT NULL` : une partie d'une épreuve est le chemin le moins intrusif.

**Choix de l'épreuve servie** :
- tirage `SERVABLE_SQL` restreint à `module_code = 'factcheck' AND forme = 'vrai_ou_faux'` ;
- jamais répondue par le membre, ordre aléatoire stable par jour (graine = membre + date) : la même affirmation reste servie toute la journée tant qu'elle n'est pas répondue ;
- pour un visiteur, graine = date seule.

**Part de bonnes réponses de la communauté** : `COUNT(*) FILTER (WHERE issue = 'bonne') / COUNT(*)` sur `jeu.reponse` de cette épreuve, tous cadres confondus. Elle n'est affichée qu'après réponse.

## R10. Cartes de résultat

**Décision** : toutes calculées à la lecture, sans table nouvelle.
- **Manche close** depuis moins de 48 h : la plus récente par bataille.
- **Bataille terminée** depuis moins de 7 jours.
- **Concours** : `etat = 'resultats'` et `resultats_at` de moins de 7 jours, via `jeu.resultat_concours` (rang ≤ 3).
- **Duel** :
  - condition : `etat = 'termine'`, `issue IN ('victoire', 'nul')`, `termine_at` de moins de 48 h ;
  - un des deux joueurs est le lecteur, ou un ami du lecteur (`social.amitie`, paire ordonnée `utilisateur_a_id < utilisateur_b_id`) ;
  - pas de carte de duel pour un visiteur.
- **Bornes** : au plus 2 cartes de résultat de bataille, 1 podium et 2 duels par réponse du fil.

**Raison** : FR-019 à FR-021 ; les bornes empêchent qu'un fil de 30 publications soit dominé par des résultats (SC-002).

## R11. Visiteur et retour après connexion

**Décision** :
- Côté client, le tap d'un visiteur redirige vers `/login?redirect=/%23carte-jeu-<id>`.
- Chaque carte porte `id="carte-jeu-<id>"`.
- Au retour, la page fait défiler jusqu'à l'ancre, sans voter à sa place : le membre retape.

**Raison** : voter automatiquement après connexion surprendrait (et pourrait voter dans une manche close entre-temps). L'ancre suffit à « revenir sur la même carte » (FR-024).

**Vérifié** : `/login` lit `?redirect=` et le borne aux chemins internes (`pages/login.vue`).

## R12. Projet servi

**Décision** : `projet_servi SMALLINT NULL CHECK (projet_servi BETWEEN 1 AND 10)`. Les libellés des 10 projets sont une constante TypeScript partagée par le back-office et la page publique.

**Raison** : simple étiquette (spec, Hypothèses) ; une table de référence serait de l'avance sur un besoin qui n'existe pas (Principe V).
