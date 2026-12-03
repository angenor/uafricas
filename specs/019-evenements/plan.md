# Implementation Plan: Les événements

**Branch**: `019-evenements` | **Date**: 2026-12-03 | **Spec**: [spec.md](spec.md)

## Summary

Quatre événements livrés en quatre incréments, dans l'ordre décidé : A Journée d'un pays, B Mémoire des familles, C défis vidéo, D Fresque d'Afrique. Une seule migration, `43_jeu_evenements.sql`, additive.

## Technical Context

**Language/Version** : Rust Edition 2024 · TypeScript 5, Nuxt 4

**Primary Dependencies** : aucune nouvelle crate ni paquet. **ffmpeg/ffprobe** ajoutés à l'image d'exécution du backend (`apt-get install ffmpeg`), appelés par `std::process::Command` dans `tokio::task::spawn_blocking`.

**Storage** : PostgreSQL 16, schéma `jeu` ; uploads sous `uploads/jeu/concours/` (photos, vidéos, vignettes).

**Testing** : recette scriptée (`quickstart.md`), horloge décalée par mise à jour des dates.

## Décisions de conception

### R1. Le multiplicateur de la journée : une seule définition

`services::jeu_journee::multiplicateur_epreuve(conn, epreuve_id)` est la seule définition de la règle : il renvoie le multiplicateur de la journée publiée qui couvre `CURRENT_DATE` UTC si `epreuve.pays_id = journee.pays_id`, sinon 1. Les deux seuls sites qui créditent une bonne réponse à une épreuve l'appellent : la partie (libre et défi, `services/jeu.rs`) et « Vrai ou fake ? » (`services/jeu_fil.rs`). Les primes (défi, duel, concours, quiz) ne passent jamais par lui.

**Écartée** : modifier la signature de `crediter`, appelée par une dizaine de sites qui n'ont pas d'épreuve à lui donner.

### R2. La distinction de la journée

Après la fin d'une partie (`apres_fin_de_partie`, post-COMMIT), si la partie contient une réponse à une épreuve du pays de la journée en cours, on attribue la règle `jeu_journee_pays` (0 point) avec la clé `journee:{journee_id}:{uid}`. Le badge `jeu_explorateur_continent` se déclenche à 3 actions comptées.

### R3. Mémoire des familles = un concours ordinaire, enrichi

`jeu.concours` gagne `collection` (`NULL` ou `memoire_familles`) et `recit_requis`. `jeu.participation` gagne `recit` et `annee`. Le cycle (appel, modération, vote, tournoi, jury, résultats) ne change pas. La galerie permanente est une lecture : concours de la collection, `resultats_at` passé, participations publiées.

### R4. Vidéo : remux sans conversion

Conformément à la spec 015 (« la plateforme ne convertit pas les vidéos ») :
1. `ffprobe` lit la durée (`format=duration`) ; refus si absente ou > 61 s.
2. `ffmpeg -i in -map 0:v:0 -map 0:a? -c copy -map_metadata -1 -map_metadata:s -1 -movflags +faststart out.mp4` (ou `.webm` pour une source WebM) : toutes les métadonnées globales et de flux sont retirées, dont `location` et `com.apple.quicktime.location.ISO6709`.
3. `ffmpeg -ss <apercu> -i out -frames:v 1 -vf scale=480:-2` produit la vignette JPEG.

Le délai minimal de visionnage (FR-017 de la 015) est `min(durée la plus courte, 20 s)`, comparé à `confrontation.presentee_at` côté serveur ; sous le seuil, la voix est enregistrée et écartée (motif `trop_rapide`).

### R5. Fresque : un octet par pixel, un journal des poses

- `jeu.fresque.masque BYTEA` : `largeur × hauteur` octets, 1 dans la silhouette. Rasterisé **par le navigateur de l'administrateur** depuis la carte d'Afrique déjà utilisée (`@svg-maps/world`, `AFRICA_VIEWBOX`), envoyé comme une chaîne de `0`/`1`.
- `jeu.pixel_fresque (fresque_id, x, y)` : l'état courant ; `jeu.pose_fresque (id BIGSERIAL, …)` : le journal, qui sert le délai entre deux poses, le rattrapage (`?depuis=<id>`) et l'audit.
- L'image complète est servie en `largeur × hauteur` LETTRES (`0`–`f` pour la couleur, `.` pour vide), la silhouette en `0`/`1` : rien à décoder côté navigateur, et gzip (Nginx) la réduit à quelques centaines d'octets. Aucune dépendance base64 ajoutée.
- Délai entre deux poses : dernière pose du membre dans le journal, sous `pg_advisory_xact_lock(hash(fresque, membre))` pour qu'un double clic ne passe pas deux fois.
- Effacement d'une zone : une pose « vide » journalisée par case effacée (auteur = administrateur), pour que les spectateurs la rattrapent comme une pose ordinaire.

**Écartée** : un canevas par WebSocket. Le relevé par curseur toutes les 3 s suffit (SC-004) et reste dans l'architecture des Lots 1 à 3.

## Project Structure

```text
uafricas_backend/
├── doc/bd/schemas/43_jeu_evenements.sql
├── Dockerfile                                   # + ffmpeg
└── src/
    ├── models/jeu_evenement.rs                  # journée, fresque
    ├── services/{jeu_journee,jeu_fresque,video}.rs
    ├── handlers/jeu_evenement.rs
    └── handlers/admin/jeu_evenement.rs
uafricas_frontend/app/
├── composables/{useEvenements,useAdminJeuEvenements}.ts
├── components/jeu/{CarteJourneeFil,CarteFresqueFil}.vue, jeu/fresque/*, jeu/LecteurVideoConcours.vue
├── pages/activites/{journees/[id],memoire-des-familles,fresques/[id]}.vue
└── pages/admin/activites/{journees,fresques}/**
```
