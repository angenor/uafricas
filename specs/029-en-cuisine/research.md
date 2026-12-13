# Research — 029 En cuisine

## R1 — Bâtir sur les recettes publiées
- **Decision** : un plat référence une `country_profile.recette_culinaire` (FK unique). Étapes, histoire, photo et crédit viennent de la recette ; le jeu ajoute l'accroche, les ingrédients clés, les intrus et les épreuves.
- **Rationale** : 54 recettes rédigées existent (seed 016) ; les réécrire créerait deux vérités.
- **Choix des plats** : seulement des recettes du seed 016, le seul déployé. Thiéboudienne et attiéké ne sont semés qu'en local (seed 98) : écartés.

## R2 — Épreuves rattachées à la recette comme source
- **Decision** : `type_source = 'recette_culinaire'`, `source_id = recette`, `module_code = 'cuisine'`, `origine = 'saisie'`. `SERVABLE_SQL` les retire d'office si la recette est dépubliée (`jeu.v_source`), et `lien_source` mène à la recette dans la fiche pays.
- **Cadre** : `cuisine`, ajouté à `ck_partie_cadre` par un bloc `DO` qui relit la contrainte (même procédé que la 53) ; score « à la découverte seulement ».

## R3 — Le marché ne compte pas
- **Decision** : l'étal (clés + intrus, appartenance et origine) est servi au client, qui vérifie localement. Aucun score, donc rien à protéger ; le score vient des épreuves, servies par le moteur (anti-fuite).
- **Marché fait** : `localStorage`, préférence de confort.

## R4 — Origines vérifiées (rapport du 2026-12-03, Wikipédia, FAO, IITA, PROTA, études génomiques)
Formulations retenues :
- **Amériques** : tomate (domestiquée au Mexique), manioc (sud de l'Amazonie ; apporté par les Portugais à l'embouchure du Congo avant 1600), arachide (Amérique du Sud ; ne pas confondre avec le voandzou, africain), patate douce, piment (Mexique pour *Capsicum annuum*), maïs (Mexique, en Afrique au XVIᵉ siècle).
- **Afrique** : teff (hauts plateaux éthiopiens et érythréens), riz africain *Oryza glaberrima* (probablement le delta intérieur du Niger, ~3 000 ans), mil perlé (Sahel, vallée du Tilemsi au Mali, ~4 500 ans), igname (bassin du Niger), niébé (Afrique, probablement de l'Ouest), aubergine africaine, tamarin (« probablement » d'Afrique tropicale), gombo (« probablement » d'Afrique de l'Est).
- **Asie** : riz asiatique (Chine, vallée du Yangzi ; arrivé en Afrique de l'Est et à Madagascar au Iᵉʳ millénaire), citron (nord-est de l'Inde et contreforts himalayens), curcuma (Asie du Sud), oignon (« probablement » d'Asie centrale), ail (Asie centrale), carotte (Asie centrale ; l'orange sélectionnée en Europe — pas de légende de la maison d'Orange), poudre de curry (mélange inventé par les Britanniques au XVIIIᵉ siècle d'après des épices indiennes).
- **Proche-Orient** : lentilles (Croissant fertile), pois chiches (sud-est de la Turquie), vigne et raisins secs (Caucase du Sud et Levant), cumin, blé.
- **Europe** : chou (Méditerranée).
- **Plats** : koshari « souvent attribué » au khichdi indien et aux pâtes italiennes, fin XIXᵉ – début XXᵉ siècle ; bobotie associé à la cuisine du Cap (Malais du Cap), avec des racines discutées.
