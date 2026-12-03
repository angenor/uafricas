# Recette locale : les événements (019)

Prérequis : l'environnement des lots précédents, la migration 43 jouée deux fois, ffmpeg dans le conteneur du backend (`apt-get install ffmpeg`), et les comptes jetables `votantN@recette.test`.

## Journée d'un pays

1. Programmer et publier une journée pour aujourd'hui (Sénégal).
   - **Attendu** : carte `journee_pays` en tête du fil ; seconde publication le même jour refusée (409) ; date passée refusée (400).
2. Jouer une partie Afripulse filtrée sur le Sénégal et répondre juste.
   - **Attendu** : chaque `jeu.gain` de la partie vaut le double du score de base ; une épreuve d'un autre pays reste au score normal.
3. **Attendu** : mouvement `jeu_journee_pays` (clé `journee:{id}:{uid}`), `j_ai_joue` vrai sur la page.

## Mémoire des familles

1. Créer un concours photo, collection `memoire_familles`, récit obligatoire.
2. Déposer sans récit, avec un récit de 10 signes, avec l'année 1700.
   - **Attendu** : trois refus clairs (400).
3. Déposer avec récit et année, modérer, ouvrir le vote.
   - **Attendu** : la paire montre la photo, l'année et le récit, sans l'auteur.
4. Après les résultats : `GET /api/jeu/memoire-des-familles` renvoie l'édition avec ses participations classées.

## Défis vidéo

Vidéos de contrôle fabriquées par ffmpeg : 8 s géolocalisée (MOV, balises `location` et `ISO6709`), 12 s verticale, 70 s, fichier illisible.

1. Créer un concours `format: video` ; un tournoi vidéo est refusé.
2. Déposer chaque vidéo.
   - **Attendu** : photo refusée, 70 s refusée (durée constatée), illisible refusée ; les deux autres acceptées avec `duree_ms`, `.mp4` et vignette `.jpg`.
3. `ffprobe -show_entries format_tags:stream_tags` sur la vidéo publiée.
   - **Attendu** : aucune balise de localisation ; aucun fichier `.source` restant.
4. Voter aussitôt la paire présentée.
   - **Attendu** : voix enregistrée, `comptee = false`, motif `trop_rapide`.
5. Déclarer « ne se lit pas ».
   - **Attendu** : `illisible_id` renseigné, aucun choix, paire suivante tirée.

## Fresque d'Afrique

1. Créer une fresque 60 × 60 (délai 30 s), silhouette mal formée refusée, publier, avancer l'ouverture.
2. Poses :
   - **Attendu** : pose acceptée ; deuxième pose avant 30 s refusée (429) ; hors silhouette refusée (400) ; compte créé après l'ouverture refusé (403) ; 5 poses simultanées d'un même compte = 1 seule.
3. Ouvrir la page dans un navigateur, poser par l'API depuis un autre compte.
   - **Attendu** : le pixel apparaît en moins de 5 s.
4. Effacer une zone depuis l'administration.
   - **Attendu** : `couleur` nulle rattrapée par les spectateurs ; audit `FRESQUE_ZONE_EFFACEE`.
5. Dépasser la fin.
   - **Attendu** : phase `terminee`, pose refusée (409), fresque toujours consultable.
