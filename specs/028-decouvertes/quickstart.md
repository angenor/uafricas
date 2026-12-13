# Quickstart — 028 Les Découvertes

```bash
docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 < uafricas_backend/doc/bd/schemas/53_jeu_decouvertes.sql
```

```bash
docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 < uafricas_backend/doc/bd/seeds/019_jeu_decouvertes.sql
```

1. **Idempotence** — rejouer la migration et le seed : 10 découvertes, 47 étapes, 30 épreuves `jouable`, rien de plus.
2. **Cadre** — `SELECT pg_get_constraintdef(oid) FROM pg_constraint WHERE conname = 'ck_partie_cadre'` contient `decouverte` et toutes les valeurs d'avant.
3. **Atelier** — `/activites/decouvertes` : 10 objets du plus ancien (Ishango) au plus récent (Cardiopad), filtre par domaine, sans compte.
4. **Découverte** — ouvrir l'os d'Ishango : étapes au bouton, aux flèches, au toucher ; l'auteur n'apparaît qu'à la fin, avec les sources.
5. **Épreuve** — « Passer l'épreuve » : partie de 3 épreuves sur l'écran de partie ; bilan → retour à l'atelier ; rejouer : aucun score sur une épreuve déjà réussie.
6. **Carnet** — après 3 bonnes réponses : tampon « Comprise » et compteur « 1 sur 10 ».
7. **Rendu** — 375 et 1 440 px, aucun défilement horizontal ; animations réduites : changement d'état sans transition.
