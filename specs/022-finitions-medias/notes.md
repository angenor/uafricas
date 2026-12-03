# Lot 7 : fuite des drapeaux et finitions

**Branche** : `022-finitions-medias` · **Date** : 2026-12-03 · Lot court, sans migration.

## Défaut corrigé : la réponse partait avec la question

Les épreuves `drapeau` (014) et `carte_drapeau` (020) servaient `https://flagcdn.com/<iso>.svg` : le code ISO du pays attendu se lisait dans l'adresse de l'image. Cela contredisait la règle « la bonne réponse ne part jamais avant la réponse ». La cause : la dérivation gardait telle quelle toute URL externe, faute de client HTTP.

**Correction** (`services/media_externe.rs`) :

- **Rapatriement** : une image externe est copiée sous `uploads/jeu/images/<uuid>.<ext>`. Le téléchargement passe par `curl`, déjà dans l'image d'exécution et appelé comme ffmpeg : aucune dépendance nouvelle.
- **Garde-fous** :
  - HTTPS seulement, y compris pour les redirections ;
  - hôtes autorisés seulement (`flagcdn.com`, `upload.wikimedia.org`) : aucune requête vers une adresse saisie par un membre ;
  - 2 Mo et 15 s au plus ;
  - le contenu doit être reconnu comme image par sa signature ;
  - un SVG portant un script, un lien `javascript:`, un `foreignObject` ou un attribut `on…=` est refusé.
- **Dérivation** : une image externe est rapatriée. Si elle ne peut pas l'être, la source ne produit pas d'épreuve (`sans_media`) plutôt qu'une épreuve qui fuit.
- **Épreuves existantes** :
  - `GET /api/admin/jeu/epreuves/medias-externes` donne le décompte ;
  - `POST /api/admin/jeu/epreuves/rapatrier-medias` rapatrie, de façon rejouable et sous audit `MEDIAS_EPREUVES_RAPATRIES` ;
  - un bandeau sur `/admin/activites/revue` montre le décompte et propose le bouton.
- **En local** : 110 épreuves rapatriées, 0 échec, en 45 s.

**En production**, après le déploiement : ouvrir `/admin/activites/revue` et cliquer sur « Rapatrier les images », une fois.

## Vérifications restées ouvertes des Lots 4 à 6

| Point | Résultat |
|---|---|
| Puzzle trop rapide (021) | 88 ms → `suspecte`, ni prime ni record, seconde fin refusée (409) |
| Animations réduites (020, 021) | toutes les animations de mouvement sont sous `motion-safe:` ou `prefers-reduced-motion` ; seules des transitions de couleur au survol restent |
| Mémoire des familles, édition terminée (019) | galerie en phase résultats : année, récit et auteur, révélé après les résultats |
| Publier et annuler une Journée depuis l'écran (019) | confirmations affichées, « Journée publiée », puis « Journée annulée » |

## Non vérifié

Les sons réellement audibles, l'effacement d'une zone de fresque depuis l'écran, le contrôle de types (`vue-tsc` absent du projet).
