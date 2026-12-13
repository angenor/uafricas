# Quickstart: vérifier le Tour d'Afrique en voyage

## Prérequis

- Environnement local démarré (Postgres `uafricas_postgres`, backend `uafricas_rust` sur 8080, frontend sur 3000).
- Migration appliquée : `docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 < uafricas_backend/doc/bd/schemas/50_jeu_tour_decors.sql`
- Contenu de départ : `uafricas_backend/doc/bd/seeds/017_jeu_tour_decors.sh <conteneur du backend>` puis le `.sql` (deux fois : le second passage ne doit rien dupliquer).
- Comptes de test locaux (voir `CLAUDE.md`, section Test Users).

## Scénarios

### 1. Carte du voyage (US1)

1. Ouvrir `/activites/tour-afrique` connecté avec un compte ayant réussi au moins un pays.
2. Attendu : plein écran, pion sur le dernier pays réussi, pays réussis tamponnés, voisins ouverts mis en valeur, compteur « N / 55 » et étoiles en haut.
3. Toucher un voisin ouvert : le pion suit un trajet en pointillés (~2 s), puis l'arrivée s'affiche.
4. Activer « Réduire les animations » dans le système et recommencer : pas de trajet animé.
5. Couper le son du jeu : aucun bruit de route ni ambiance.
6. Ouvrir la liste des pays : chaque pays touchable y figure et se lance au clavier.

### 2. Arrivée et rencontres (US2)

1. Arriver au Sénégal (décor complet) : photo + crédit, « Nanga def ? » avec sa traduction, **pas** le nom « wolof », trois habitants.
2. Dans les outils réseau, vérifier que la réponse de `GET /api/jeu/tour/decors/sn` ne contient **ni souvenirs ni langue**.
3. « Partir à la rencontre » : 5 épreuves, posées par les habitants 1, 2, 3, 1, 2 ; photo floutée derrière chaque question ; pas d'ambiance pendant les questions.
4. Répondre juste : un paquet emballé apparaît, sans contenu.
5. Fin d'étape avec au moins 1 étoile : tampon daté, souvenirs déballés, langue « wolof » révélée, puis « Retour à la carte » pose le pion au Sénégal et signale les voisins ouverts.
6. Score, étoiles et prime identiques à ce que donnait l'ancien écran pour les mêmes réponses (comparer `jeu.etape_tour` et le journal de score avant/après).

### 3. Anti-fuite du site

1. Rattacher au back-office la photo d'un décor à un site touristique du pays qui a des épreuves dérivées.
2. Lancer plusieurs étapes de ce pays : aucune épreuve tirée de ce site (`jeu.partie.epreuve_ids` → `jeu.epreuve.type_source/source_id`).

### 4. Passeport et sac (US3)

1. Compte avec 3 pays réussis à 1, 2 et 3 étoiles : le passeport montre 3 tampons datés ; le sac montre 1, 2 et 3 souvenirs, le reste « à gagner ».
2. Améliorer un pays de 2 à 3 étoiles : le 3ᵉ souvenir apparaît, aucun second tampon.

### 5. Back-office (US4)

1. `/admin/activites/decors-tour` : 55 pays, état et manques affichés.
2. Composer le décor d'un pays sans décor ; tenter de publier une photo sans crédit → refus.
3. Téléverser une photo de 4000 px avec EXIF GPS : le fichier servi fait ≤ 1600 px et n'a plus de métadonnées (`exiftool`).
4. Publier, vérifier l'arrivée côté membre ; dépublier, vérifier le repli (drapeau, habitant générique).
5. Chaque action figure au journal d'audit.

### 6. Replis et contenu (US5)

1. Compter les décors publiés complets : au moins 19 (16 d'Afrique de l'Ouest + ET, ZW, ZA).
2. Arriver dans un pays sans décor : drapeau en grand, habitant générique, aucun son, étape jouable.

### 7. Mobile et accessibilité

1. Profil réseau « Slow 3G » : carte utilisable en moins de 3 s ; l'arrivée montre le drapeau avant la photo.
2. Parcours complet au clavier ; chaque image a une alternative texte (lecteur d'écran).
3. Aucun son chargé avant le premier geste (onglet Réseau).
