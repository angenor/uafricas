# Recherche : ligues, tournois et Bataille des alliances (017)

Chaque décision suit le format Décision / Raison / Alternatives écartées.

## R1. Placement en ligue : paresseux, au premier gain de la semaine

**Décision** : `services::jeu_ligue::placer(conn, uid)` est appelée par `services::jeu::crediter`, l'UNIQUE chemin de tout gain de score de jeu, dans la même transaction, quand le gain vient d'être inséré.

Si le membre n'a pas de place dans la semaine en cours :
1. elle calcule sa division (R2) ;
2. elle prend une ligue de cette division et de cette semaine qui compte moins de 30 membres, sous `FOR UPDATE SKIP LOCKED` ;
3. sinon elle en crée une ;
4. elle insère la place.

**Raison** :
- aucune tâche du lundi (contrainte « aucune tâche de fond ») ;
- un membre inactif n'occupe aucune place, donc les ligues sont faites de joueurs actifs ;
- greffé sur `crediter`, aucun chemin de gain n'est oublié (parties, défis, duels, primes de concours, Vrai ou fake).

**Alternatives écartées** : un placement par tâche planifiée le lundi, interdit ; un placement à la consultation de la page, qui laisse en dehors ceux qui jouent sans la regarder.

## R2. Division d'un membre au placement

**Décision** :
- **Dernière place connue** (semaine S0, ligue L, division d0) : le résultat de S0 est calculé à la lecture (R3), soit +1 (montée), 0 ou −1 (descente).
- **Semaines pleines sans activité** entre S0 et la semaine courante S : k = (S − S0) / 7 − 1.
- **Division** = borne(d0 + delta − k, 1, 5).
- **Premier placement** : division 1 (Baobab).

Le résultat de S0 est FIGÉ dans `membre_ligue.resultat` au moment où on le calcule pour un placement. L'affichage de la semaine précédente relit donc toujours la même valeur, même si un gain de S0 est annulé ensuite.

**Raison** : FR-005 et FR-006. Un calcul unique, déterministe et rejouable.

## R3. Classement et zones d'une ligue

**Décision** : le score de semaine est `SUM(gain.montant)` des gains non annulés du membre, créés dans `[lundi, lundi + 7 jours)` en temps universel.
- **Égalité** : départagée par `MAX(gain.created_at)`, le plus ancien devant (« le premier arrivé »).
- **Zones** :
  - 20 membres ou plus : montée = rangs 1 à 7 avec un score > 0 ; descente = les 5 derniers ;
  - sous 20 membres : montée = `max(1, n / 4)` (arrondi inférieur) premiers avec un score > 0 ; descente = `n / 6` (arrondi inférieur) derniers.
- **Bornes** : division 5, montée transformée en maintien ; division 1, descente transformée en maintien.

**Raison** : FR-004 et FR-005, cas limite « ligue presque vide ». Le recalcul à la lecture suit les annulations (cas limite « score annulé »).

## R4. Série d'activité et gels

**Décision** : 4 colonnes ajoutées à `jeu.joueur` :
- `serie_activite` ;
- `serie_activite_max` ;
- `gels` (CHECK entre 0 et 2) ;
- `dernier_jour_activite` (DATE en temps universel).

Une fonction SQL `jeu.noter_activite(uid)` fait l'`INSERT … ON CONFLICT DO UPDATE` atomique. Avec `d` = jours écoulés depuis `dernier_jour_activite` :

| Valeur de `d` | Série | Gels |
|---|---|---|
| `d = 0` | inchangée | inchangés |
| `d = 1` | +1 | +1 si la nouvelle série est un multiple de 7 (2 au plus) |
| `d ≥ 2` et `gels ≥ d − 1` | +1 | − (d − 1) |
| `d ≥ 2` et gels insuffisants | 1 | conservés |

**Appels** depuis le code Rust, après le COMMIT de l'action concernée et en non bloquant : fin de partie (y compris défi, duel et cadre `fil`), vote de bataille, vote de confrontation de concours, vote de match de tournoi, soumission de réplique, vote de joute.

**Raison** : une fonction SQL est la façon la plus simple d'avoir une mise à jour atomique et réutilisable par plusieurs handlers. Elle est distincte de `serie_jours`, la série des défis du jour qui porte le badge « Assidu » : la spec exige deux séries.

**Alternatives écartées** :
- un calcul à la lecture depuis l'historique : il faudrait unir 6 tables à chaque affichage ;
- un événement par activité dans une table journal : ce serait une table de plus sans besoin réel.

## R5. Titres par module

**Décision** : calculés à la lecture, sans table.
- **Champion** : `SUM(gain.montant)` des gains non annulés du module sur 90 jours, le plus haut ; à égalité, le `MAX(created_at)` le plus ancien.
- **Légende locale** : `COUNT(DISTINCT created_at::date)` des `jeu.reponse` du module (jointure sur `jeu.epreuve.module_code`) sur 90 jours, le plus haut ; à égalité, le plus ancien premier jour.

Deux endpoints :
- `GET /api/jeu/modules/{code}/titres` (public) ;
- `GET /api/jeu/titres/{utilisateur_id}` (public), qui renvoie les titres détenus par un membre, pour son profil.

**Raison** : volume faible, deux agrégations indexées (`idx_gain_utilisateur`, `idx_reponse_utilisateur_epreuve`). Aucune donnée à tenir à jour.

## R6. Tournoi greffé sur le concours

**Décision** : le tournoi est un MODE du concours, pas une entité séparée. Nouvelles colonnes de `jeu.concours` :
- `mode` (`aveugle` par défaut, ou `tournoi`) ;
- `taille_tableau` (8, 16 ou 32) ;
- `duree_tour_heures` (12 à 72) ;
- `tableau_fin_at`, figé quand la finale est tranchée.

Calendrier :
- `appel_debut` → `vote_debut` : dépôt, modération, signalement, inchangés.
- Si le nombre de photos publiées à `vote_debut` dépasse la taille du tableau, il y a une qualification de `vote_debut` à `vote_fin`, par le vote à l'aveugle existant, sans changement. Le tableau démarre à `vote_fin`.
- Sinon, le tableau démarre à `vote_debut`, et `vote_fin` ne sert pas.
- Après la finale (`tableau_fin_at`) : délibération du jury (si `jury`, pendant `jury_delai_jours`), puis résultats.

`Phase` gagne la variante `Tableau`. `ConcoursRow::phase()` devient sensible au mode. La phase `Vote` (qualification) n'existe que si elle est nécessaire, et cette nécessité se fige à la constitution du tableau : la colonne `qualification BOOLEAN NULL` est posée à `vote_debut`.

**Raison** : dépôt, modération, signalement, jury, primes, distinction « Lauréat », notifications, carte de podium et page de concours sont réutilisés tels quels. Seuls le départage et la construction des résultats changent.

**Alternatives écartées** : un objet « tournoi » à part, qui dupliquerait tout le cycle de la feature 014.

## R7. Tableau : têtes de série, exemptions, tours

**Décision** :
- **Constitution**, à la lecture, sous `FOR UPDATE` du concours :
  - avec qualification : les N premières par `classement()` existant, ordonnées par rang ;
  - sans : toutes les photos publiées, ordonnées par `md5(id || concours_id)`, un tirage au sort déterministe et rejouable.
- **Taille** P = plus petite puissance de 2 qui contient le nombre de photos, au plus `taille_tableau`.
- **Placement** des têtes de série selon l'ordre standard (1 contre P, 2 contre P−1…), construit récursivement. Les places au-delà du nombre de photos sont des exemptions : le match a `b_id NULL`, et son vainqueur est A d'office.
- **Tours** : `jeu.match_tournoi (concours_id, tour, position)`. Le tour t a P / 2^t matchs. Le vainqueur du match (t, p) va dans (t + 1, p / 2), côté A si p est pair, côté B sinon.
- **Échéance** d'un tour = ouverture du tour + `duree_tour_heures`. Le tour suivant s'ouvre quand tous les matchs du tour précédent sont tranchés, c'est-à-dire à la lecture qui suit l'échéance.
- **Départage** : le plus de voix comptées ; à égalité ou sans voix, la meilleure tête de série (le plus petit seed).
- **Photo non publiée** au moment de trancher (suspendue ou retirée) : elle perd sans vote.

**Raison** : FR-017 à FR-021. Un seul verrou (le concours) sérialise toutes les transitions.

## R8. Vote de match

**Décision** : `jeu.voix_match (match_id, utilisateur_id, choix_id, comptee, created_at)`, avec UNIQUE `(match_id, utilisateur_id)`.
- `comptee` = compte créé avant l'ouverture du tour.
- Le votant ne peut pas voter dans un match où figure l'une de SES participations (contrôle par `auteur_id`, jamais exposé).
- L'auteur reste anonyme jusqu'aux résultats : le match expose `media_url`, `legende` et seed, jamais `auteur_id`.

**Raison** : FR-020, FR-022, FR-024. Même modèle que `voix_bataille`.

## R9. Résultats d'un tournoi

**Décision** : `etablir_resultats` gagne une branche `mode = 'tournoi'`. Les lignes de `resultat_concours` sont produites depuis le tableau :

| Rang | Photos |
|---|---|
| 1 | vainqueur de la finale |
| 2 | finaliste |
| 3 | les deux demi-finalistes battus |
| 5 | les perdants des quarts, et ainsi de suite (rang = 2^(tours restants) + 1) |

- Le podium du jury prend la tête comme aujourd'hui.
- `victoires` et `duels` sont les matchs gagnés et joués, `taux` leur rapport.

Primes, réputation, distinction et notifications existantes s'appliquent sans changement.

**Raison** : FR-023. Toute la suite du concours (page de résultats, carte de podium du Lot 1) lit `resultat_concours` sans savoir comment il a été produit.

## R10. Bataille des alliances

**Décision** :
- **Manches** : à horaires FIXES dérivés de l'ouverture de la joute. La manche n s'ouvre à `ouverture_at + (n − 1) × durée` et dure `durée`.
- **Résolution** à la lecture, sous `FOR UPDATE` de la joute : elle clôt toute manche échue et fixe le vainqueur de la joute après la 3ᵉ.
- **Camp** : `jeu.camp_joute (joute_id, utilisateur_id)` PK, posé à la PREMIÈRE soumission, jamais modifiable.
- **Réplique** : au plus une en attente ou publiée par membre et par manche (index unique partiel). Une réplique rejetée libère la place (FR-034).
- **Vote** : une voix par membre et par manche, sur une réplique publiée d'un autre auteur ; comptée si le compte existait à l'ouverture de la manche.
- **Gagnant de manche** :
  - la réplique au plus de voix comptées (à égalité dans un même camp, la plus ancienne) ;
  - deux camps à égalité en tête : `egalite` ;
  - aucune réplique publiée : `nulle` ;
  - un seul camp avec des répliques : ce camp gagne même sans voix (cas limite).
- **Audio** : 1 Mo au plus, même détection de format que les extraits sonores d'épreuves (`format_audio`). Stocké sous `uploads/jeu/alliances/`.
- **Codimoi** : versement par l'administration, `culture.codimoi` de type `proverbe` (ou `citation` selon le défi), `cree_par` = l'auteur, `etat = 'publie'` ; `replique.codimoi_id` garde le lien.
- **Griot de la semaine** : à la lecture. Parmi les répliques gagnantes des manches closes la semaine précédente (lundi au dimanche, en temps universel), celle qui a le plus de voix comptées.
- **Signalement** : `jeu.signalement_replique`, UNIQUE `(replique_id, utilisateur_id)`, suspension au-delà de 10.

**Raison** : FR-030 à FR-041. Mêmes patrons que les concours (modération, signalement) et les batailles (voix, résolution).

## R11. Cartes du fil

**Décision** : `CarteJeu` gagne trois variantes : `match_tournoi` (au plus 2), `joute` (au plus 1, manche ouverte) et `resultat_joute` (au plus 1, joute close depuis moins de 48 h).
- L'intercalation du Lot 1 alterne déjà les types.
- Le dédoublonnage par bataille s'étend aux joutes : jamais deux cartes de la même joute.

## R12. Page Activités et tableau de bord du joueur

**Décision** : `GET /api/jeu/moi/tableau` (membre) renvoie en une réponse :
- la ligue en cours (division, rang, effectif, zone, fin de semaine) ;
- le résultat de la semaine précédente ;
- la série (jours, gels, meilleure) ;
- le titre « Griot de la semaine » courant.

Le reste de la page vient d'endpoints publics existants ou nouveaux : batailles, joutes ouvertes, tournois en cours, défis, modules. `GET /api/jeu/ligues/{id}` sert la page de la ligue.

**Raison** : un seul appel pour le rail (SC-001, SC-007).
