# Relecture des textes Humantech (13 langues)

Ces 46 textes viennent de « Mon espace Humantech », de la rubrique des récits dans Librafrica et du menu du compte. Ils ont été traduits du français sans relecture par une personne dont c'est la langue. Ils sont déjà en ligne.

Le dossier contient deux choses :
- **`textes-humantech.csv`** : un tableau à ouvrir dans Excel ou LibreOffice. Chaque ligne est un texte, avec le français et ses 13 traductions côte à côte.
- **`a-importer/<langue>.json`** : un fichier par langue, avec la traduction actuelle de ces 46 textes. C'est ce fichier que l'on corrige.

## Pour la personne qui relit

1. Lisez le français, puis la traduction de votre langue dans le tableau.
2. Corrigez dans `a-importer/<langue>.json`. Ne touchez qu'au texte entre guillemets, à droite des deux-points, jamais au nom de gauche.
3. Gardez tels quels les mots entre accolades : `{nom}`, `{jour}`, `{heure}`, `{fuseau}`, `{n}`, `{motif}`. Le site les remplace par une valeur.
4. Renvoyez le fichier corrigé.

## Pour la personne qui l'installe

Back-office, **Traductions › Langues**, ligne de la langue, bouton d'import (« Importer un JSON »). Choisissez le fichier et cochez **« Écraser les valeurs existantes »**. Sans cette case, rien n'est remplacé.

Le site sert le texte corrigé dès l'import, sans redéploiement.
