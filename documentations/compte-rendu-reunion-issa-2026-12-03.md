# Compte rendu — réunion avec Issa, 3 décembre 2026

Démonstration du module Activités et de la nouvelle apparence « Carnet de route », puis présentation par Issa de ses 10 projets et de ses priorités avant le lancement.

## Ce qu'Issa a validé

- **Les jeux dans leur ensemble** : visites guidées (Djenné testée), Découvertes, En cuisine (bobotie testé), batailles, concours, Bataille des alliances. Il juge la plateforme « quasiment prête ».
- **L'apparence** (polices, couleurs, angles moins arrondis).
- **Les cartes de jeu dans le fil d'actualité.**
- **La modération de la Bataille des alliances** par le back-office (sa crainte : les insultes entre camps).

## Ce qu'il a demandé

Les quatre chantiers qu'il attend vraiment de toi :

### 1. AfroZMarket (projet 3 : marché numérique, ZLECAf)
- Renommer **Afro Market → AfroZMarket** (le Z renvoie à la ZLECAf).
- Pour chaque pays, montrer sur une carte **5 à 10 filières** (exemple Côte d'Ivoire : cacao, or, gaz, café, anacarde ; Sénégal : arachide…).
- Constituer un **annuaire par pays et à l'échelle de l'Afrique**, rempli par les acteurs eux-mêmes :
  - autorités du commerce (direction du ministère, chambre de commerce et d'industrie) ;
  - organismes de filière (ex. Conseil café-cacao) ;
  - normes et contrôles à l'importation ;
  - vendeurs et exportateurs par produit ;
  - transporteurs et transitaires, nationaux ou continentaux.
- Les annonces actuelles du marché restent, à côté de cet annuaire.
- Le but est de faciliter les échanges entre pays d'Afrique grâce aux données, pas d'ouvrir une boutique en ligne de plus.

### 2. Statut des membres dans les formulaires (Diapertise et profil)
- Demander le statut de la personne : **résident en Afrique / diaspora / afro-descendant / ami de l'Afrique**, en suivant sa fiche (liste « Africans suivi du 3 décembre 2026 », point 6).
- Pour un afro-descendant, demander aussi son **pays de naissance** (Brésil, États-Unis, France…).

### 3. Les jeux
- **Comparer sa liste « Jeux africains » à ce qui existe déjà** (fichier envoyé par e-mail le 1er décembre, renvoyé pendant la réunion : « 34 jeux simples à jouer »), puis ajouter ce qui manque. Son objectif : le plus de jeux possible, et seulement des jeux qui apprennent quelque chose.
  - Ses propositions à lui : **Langue d'Afrique** (une langue, par exemple le bambara : cocher tous les pays où on la parle, donc plusieurs bonnes réponses) et **Alliances interéthniques** (désigner les alliés d'un peuple, par exemple des Abé ou des Dida).
- **Bâtisseurs d'Afrique** : remplacer l'affichage du gagnant par « Majorité des votants : Gabon », ou mieux, un **top 3 des pays en pourcentage**.
- **Découvertes** :
  - ajouter des inventeurs **afro-descendants** en indiquant leur pays de naissance ;
  - ajouter des inventions d'actualité (téléphone, internet…) ;
  - à la révélation (où, qui, quand), mettre des **liens vers la fiche du pays et vers la page de la personnalité**. Pour un afro-descendant : son nom, sans carte de pays africain.
- **Placer les jeux dans les applications concernées**, en plus de la page Activités (exemples : les jeux de langue dans Afrolang, En cuisine et Découvertes dans Afripulse, et parfois aussi dans Africa Live). Un même jeu peut apparaître à plusieurs endroits.
- **À la connexion**, proposer « Tu veux jouer ? » avec les icônes des jeux.

### 4. Page des partenaires et des bailleurs
- Une page structurée où les partenaires s'inscrivent et demandent de la visibilité.
- Un moyen de **publier des annonces ou de la publicité dans le fil d'actualité**.

## À vérifier ou à prendre en compte

- **Fil d'actualité** : le rendre plus varié (photos avec les proverbes, plats, jeux, classements). Aujourd'hui il ressemble trop à une suite de proverbes.
- **Coffre-fort privé dans Codimoi** : une famille doit pouvoir numériser un document (un livre de famille, par exemple) sans le publier, et ce document doit être protégé contre les attaques. Le même besoin existe pour l'arbre généalogique.
- **Carte de l'Afrique et Sahara occidental** : suivre la carte des Nations Unies pour ne prendre parti ni pour le Maroc ni pour l'Algérie. Vérifier toutes les cartes du site.
- **Logo** : Richemont garde le logo et y met la nouvelle carte de l'Afrique, celle que les Nations Unies ont modifiée à la demande du Togo.
- **Partage et compatibilité avec les autres réseaux sociaux** sur toute la plateforme.
- **Données existantes à intégrer** : un écran de validation pour les nouvelles données, comme la file de revue des épreuves de jeu.
- **Tests de charge et sécurité**, à préparer avant le lancement (demande des collègues d'Orange). Les montées en charge pourront se faire au fil du déploiement ; la priorité va à la sécurité et aux accès.
- **Sécurité des données personnelles** : un dispositif spécial pour l'arbre généalogique (Rootstree) et Africonnect (point 7 de sa liste).
- **IA entraînée sur Africans World** (point 13 de sa liste) : à préciser avec lui.
- **Stratégie d'affichage** (2 applications prioritaires mises en ligne par mois, et lancement de chaque application pays par pays) : après le lancement.

## Suivi au 13 décembre 2026

### Les quatre chantiers

| Demande | État | Où |
|---|---|---|
| AfroZMarket : renommage, 5 à 10 filières par pays sur la carte, annuaire rempli par les acteurs, annonces conservées | Fait : filières semées pour 54 pays (sources OEC et CNUCED), inscription des acteurs vérifiée par l'équipe | migration 56, `bdfff215` |
| Statut du membre (résident, diaspora, afro-descendant, ami de l'Afrique) et pays de naissance de l'afro-descendant, dans Diapertise et le profil | Fait | migration 55, `398fe3c2` |
| Découvertes : inventeurs afro-descendants et leur pays de naissance, liens vers la fiche du pays et vers la personnalité | Fait : Latimer, West, Croak, sans carte d'Afrique | migration 58, `2fd6bc91` |
| Découvertes : inventions d'actualité | En partie : le micro (West) et la téléphonie par internet (Croak) ; ni le téléphone ni internet eux-mêmes | `2fd6bc91` |
| Jeux placés dans les applications concernées | Fait pour Afripulse, Codimoi et Afroculture ; reste Afrolang et Africa Live | `2fd6bc91` |
| « Tu veux jouer ? » à la connexion | Fait, avec « Ne plus me le proposer » | `2fd6bc91` |
| Bâtisseurs d'Afrique : top 3 des pays en pourcentage | Pas fait : aucun écran ne porte ce nom, à préciser avec Issa | — |
| Langue d'Afrique (plusieurs pays à cocher) et Alliances interethniques | Faits, en relecture : 22 langues (pays de statut officiel ou national à cocher, pays de grande communauté acceptés) dans Afrolang, 22 peuples et 69 alliances sourcées (dont Abbey et Dida) dans Codimoi. Les 44 épreuves attendent d'être relues avant publication ; les alliances mériteraient un référent culturel par pays | migration 60 |
| Comparaison avec la liste « 34 jeux » | Pas faite : la liste n'est pas dans le dépôt | — |
| Page des partenaires et des bailleurs, annonces dans le fil | Fait : demande, validation par l'équipe, annonces relues, ciblées par pays | migration 57, `5cb1d5e2` |

### Les points à vérifier

| Point | État | Où |
|---|---|---|
| Fil d'actualité plus varié | Fait : sites, plats, personnalités et Découvertes intercalés, jamais plus de 2 publications de la même source à la suite | `bad4e1f4` |
| Coffre-fort privé dans Codimoi et l'arbre généalogique | Fait : documents chiffrés, visibles des seuls proches invités, journal des ouvertures, rattachables à une personne de l'arbre | migration 59 |
| Sahara occidental comme sur la carte des Nations Unies | Fait : territoire distinct, limite avec le Maroc en pointillé sur les 4 cartes du site | sans migration |
| Logo avec la nouvelle carte | Chez Richemont | — |
| Partage et compatibilité avec les réseaux sociaux | Fait : un lien collé dans WhatsApp, Facebook, LinkedIn, X ou Telegram montre le titre, le texte et la photo de la fiche (vidéos, annonces, formations, profils, initiatives, jeux, plats, contes, concours, filières, programmations) ; bouton « Partager » sur ces fiches, avec la feuille de partage du téléphone | sans migration |
| Écran de validation des données existantes | À faire | — |
| Tests de charge et sécurité | À faire. Le travail sur le coffre a déjà fermé une faille : l'adresse `/uploads/` permettait de lire n'importe quel fichier du serveur | — |
| Données personnelles de Rootstree et d'Africonnect | En partie : le coffre protège les documents de famille ; l'audit des données personnelles reste à faire | — |
| IA entraînée sur Africans World | À préciser avec Issa | — |
| Stratégie d'affichage | Après le lancement | — |

### Avant la mise en ligne

- Appeler Angelo, puis faire pousser la branche par un compte qui en a le droit.
- Coffre : générer `COFFRE_CLE` (`openssl rand -base64 32`), la garder aussi hors du serveur, appliquer la migration 59 et ajouter le volume `coffre_data` aux sauvegardes. Sans cette clé, les documents déposés sont perdus.

### À demander à Issa

- Quel écran il appelle « Bâtisseurs d'Afrique ».
- La liste « Jeux africains » (34 jeux) et les « 10 projets portés par Africans World ».
- Ce qu'il attend de l'IA entraînée sur Africans World.

## Organisation

- **Appeler Angelo avant de pousser** : la refonte de l'apparence risque de casser son travail en cours sur Africamood (Télé) et Afrolang.
- Ensuite, **pousser la mise à jour** pour qu'Issa voie la nouvelle apparence.
- Lors de la prochaine réunion, ses priorités et les 10 projets serviront de référence pour valider le reste.

## Les 10 projets d'Issa et les applications qui les servent

| # | Projet | Applications |
|---|---|---|
| 1 | Libre circulation des personnes et des biens (ZLECAf) | AfroZMarket, Afripulse |
| 2 | Observatoire de la ZLECAf (visas, prix des billets, protection des investisseurs de la diaspora) | à définir |
| 3 | Marché numérique africain | **AfroZMarket** |
| 4 | Contribution de la diaspora et des afro-descendants (informations fiables, foncier, visas, résidence) | Diapertise, profils |
| 5 | Lutte contre la désinformation et la mauvaise gouvernance | NovaGouv, FactCheck |
| 6 | Sauvegarde des mémoires précoloniales et familiales | Codimoi (avec coffre-fort), Humantech |
| 7 | Valorisation des pratiques positives de l'Afrique | Codimoi, Africa Live |
| 8 | Pôle d'attraction touristique | Afripulse |
| 9 | Valeurs et mentalités | Activités (jeux) |
| 10 | Préservation et promotion des langues | Afrolang |

> Documents à récupérer dans la boîte mail : la liste « Jeux africains » (34 jeux) et les « 10 projets portés par Africans World ». Ni l'un ni l'autre n'est dans le dépôt.
