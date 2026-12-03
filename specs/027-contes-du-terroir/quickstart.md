# Quickstart : vérifier les Contes du terroir (027)

## Prérequis (local)

- Conteneurs démarrés : `uafricas_postgres` (port 5433) et `uafricas_rust` (backend sur 8080). Frontend sur 3000. Voir la mémoire « Environnement local ».
- Migrations appliquées jusqu'à 50 ; la 51 seulement si la feature 026 est livrée. Puis :

```bash
docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 < uafricas_backend/doc/bd/schemas/52_jeu_contes.sql
```

- Contenu de départ (research R12), d'abord les médias, puis le SQL :

```bash
uafricas_backend/doc/bd/seeds/020_jeu_contes.sh uafricas_rust
```

```bash
docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 < uafricas_backend/doc/bd/seeds/020_jeu_contes.sql
```

- Backend recompilé et relancé avec `CONTE_AUTO_RELECTURE=true`, pour pouvoir relire ses propres contes en local.
- Comptes : `test-admin@test.com` et `martialdjezou@gmail.com`.
- Les 3 contes sont semés `approuve`. Depuis `/admin/activites/revue`, dériver la source « Contes », valider les épreuves, puis publier les 3 contes depuis `/admin/activites/contes`.

## Scénarios

| # | Action | Attendu | Couvre |
|---|---|---|---|
| 1 | Rejouer la migration 52 | Aucune erreur, aucun doublon (module, permission, badges) | idempotence |
| 2 | Rejouer le seed 020 | Aucune ligne en double ; contes, scènes et personnages inchangés | R12 |
| 3 | Déconnecté, ouvrir `/activites/contes` | Carte avec les pays des 3 contes colorés, 3 contes listés, filtre par langue opérant | US2, FR-023, SC-009 |
| 4 | Déconnecté, ouvrir un conte puis « Écouter la veillée » | Les 6 scènes se suivent avec narration, personnages, « Le saviez-vous ? » ; pas de pari posé ni de détail à chercher ; invitation à se connecter à la fin ; aucune ligne ajoutée à `jeu.lecture_conte` | US2, FR-024 |
| 5 | Présentation d'un conte | Peuple, langue, pays, type de source, références, licence, contexte, relecteur, qualité et date affichés avant de commencer | US1-1, FR-006, SC-004 |
| 6 | Connecté, commencer « Anansi » | Plein écran, formule d'ouverture dite par le griot, scène 1 | US1, FR-025 |
| 7 | Faire défiler le décor au doigt, à la souris, puis aux flèches | Les trois couches glissent à des vitesses différentes ; avec « réduire les animations » activé dans le système, elles glissent ensemble | FR-008, FR-029 |
| 8 | Toucher un personnage | Sa fiche s'ouvre (nom, nom en langue, trait, symbolique) ; la narration reprend où elle était | US1-2, FR-010 |
| 9 | Outils réseau : lire la scène d'un pari avant de parier | Ni `vraie`, ni fragment `apres_pari`, ni position de détail dans la réponse | FR-012, FR-014, SC-003 |
| 10 | Parier faux, puis renvoyer le même pari par `curl` | Le conte continue avec la vraie suite ; le second envoi renvoie la même révélation avec `deja_fait: true`, sans changer le choix | US1-3, FR-014 |
| 11 | Lire le même conte avec l'autre compte en pariant autrement | Les fragments servis après chaque pari sont identiques entre les deux comptes | FR-015, SC-005 |
| 12 | Viser à côté d'un détail 5 fois, puis 10 fois | Indice renforcé à 5 essais, « Passer » à 10 ; aucune position révélée avant | edge, FR-012 |
| 13 | Viser dans la tolérance | Le détail apparaît avec son explication | US1-4 |
| 14 | Quitter à la scène 3, revenir | Reprise à la scène 3 | US1-7, FR-026 |
| 15 | Fragment avec voix | La voix se lit, le texte du fragment s'affiche en sous-titre ; voix en langue d'origine au choix, transcription au-dessus du français | FR-009 |
| 16 | Couper le réseau du fichier audio (bloquer l'URL dans les outils) | Le texte reste lisible, la scène se franchit | edge |
| 17 | Terminer les scènes, jouer le quiz (3 épreuves) | Épreuves ordinaires sous minuteur ; écran de fin avec étoiles, gain, paris devinés, morale, proverbe, formule de clôture, variantes | US1-5, FR-016–FR-019 |
| 18 | Rappeler `POST …/terminer` deux fois en parallèle, puis relire le conte sans faire mieux | Une seule prime de complétion dans `jeu.gain` ; aucune prime à la relecture | US1-6, FR-020, SC-006 |
| 19 | Relire en faisant mieux | Seules les primes des étoiles nouvelles sont créditées | US1-6 |
| 20 | `engagement.mouvement_points` du membre | Aucun point d'engagement ; badge « Auditeur de la veillée » obtenu | FR-021 |
| 21 | « Mes activités » → carnet de contes | Une entrée par conte terminé (peuple, morale, date, étoiles) ; variantes avec leurs pays sur la carte | US4, FR-030, FR-031 |
| 22 | Parcourir un conte entier au clavier seul, puis avec VoiceOver | Défilement, fiche, pari, visée, scène suivante et quiz atteignables ; texte de remplacement et narration lus | FR-028, SC-007 |
| 23 | Outils réseau en « Slow 3G » | Scène 1 visible en moins de 8 s, scènes suivantes en moins de 5 s ; la scène suivante n'est pas téléchargée avant le franchissement | FR-027, SC-002 |
| 24 | Signaler un conte (motif « sacré ») | Le signalement apparaît dans `/admin/activites/signalements` ; le conte reste publié ; un second signalement du même membre renvoie 409 | FR-032 |
| 25 | Admin : créer un conte, le soumettre sans peuple ni consentement (collecte orale) | 400 qui nomme `peuple` et `consentement_atteste` | US3-1, US3-2, FR-002, FR-003 |
| 26 | Admin : téléverser une couche sous licence « CC BY-NC », puis un PNG renommé en `.mp3` | Les deux sont refusés avec leur raison | US3-3, FR-005, FR-035 |
| 27 | Admin : téléverser une couche avec transparence et des données EXIF/GPS | Fichier servi sous un nom opaque, en WebP avec transparence, sans métadonnées (`exiftool` n'affiche rien) | FR-035 |
| 28 | Admin : placer 3 personnages en cliquant dans la scène, poser un pari et 2 détails, soumettre | Conte `en_relecture` ; audit `CONTE_SOUMIS` | US3, FR-033, FR-034 |
| 29 | Compte sans `conte.relire` : ouvrir `/admin/activites/contes/relecture` | 403 | FR-036 |
| 30 | Relecteur : renvoyer avec motif, l'auteur corrige et resoumet, le relecteur approuve avec qualité et attestation | Motif visible de l'auteur ; journal de 2 décisions dans `jeu.relecture_conte` ; audit `CONTE_RENVOYE` puis `CONTE_APPROUVE` | US3-4, FR-037 |
| 31 | Sans `CONTE_AUTO_RELECTURE`, l'auteur tente d'approuver son propre conte | 403 | R8 |
| 32 | Publier un conte approuvé avec seulement 2 épreuves servables | 409 qui le dit ; avec 3, il est publié | FR-017, R3 |
| 33 | Modifier un fragment d'un conte publié | Il passe `en_relecture`, disparaît de la liste publique ; un membre qui l'avait commencé peut le finir | US3-5, FR-038 |
| 34 | Modifier la fiche d'un personnage du répertoire | Aucun conte ne repasse en relecture ; une épreuve « paires » qui porte son trait repasse en revue | edge, R7 |
| 35 | Retirer un conte avec le motif « source » | Conte absent de la liste ; fichiers audio supprimés du disque ; le carnet garde l'entrée avec « retiré à la demande de la source » ; audit `CONTE_RETIRE` | FR-040 |
| 36 | Règles du jeu : passer `prime_conte` à 40 | La prochaine première complétion rapporte 40 | FR-022 |

## Ce que ce guide ne couvre pas

- La qualité culturelle des textes : c'est le travail du relecteur, pas un test.
- Le rendu final des illustrations commandées : le seed peut livrer des décors provisoires (research R12).
