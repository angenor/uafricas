# 20 idées d'épreuves à partir de ces médias

Chemins relatifs à `public/medias-jeu/`. Les métadonnées (pays, région, description) sont dans `catalogue.json` : la `description_fr` de chaque fichier fournit la bonne réponse ou l'explication affichée après la réponse.

1. **« Quel site ? »** (photo → 4 choix) : afficher `sites/ml-mosquee-djenne.jpg` ; choix « Grande mosquée de Djenné / Tombouctou / Agadez / Ghardaïa » (leurres : `sites/ml-tombouctou-djingareyber.jpg`, `sites/ne-mosquee-agadez.jpg`, `sites/dz-ghardaia.jpg`, même architecture de terre).
2. **« Pose le pays »** (photo → carte) : `sites/zw-grand-zimbabwe.jpg`, `sites/er-asmara-fiat-tagliero.jpg`, `sites/bf-ruines-loropeni.jpg` : le joueur clique le pays sur la carte (`pays_iso2` = réponse).
3. **« Pose le drapeau »** (drapeau → carte) : `drapeaux/*.svg` (54 pays), clic sur la carte ; série « drapeaux voisins qui se ressemblent » : `drapeaux/ml.svg`, `drapeaux/gn.svg`, `drapeaux/sn.svg`, `drapeaux/cm.svg`.
4. **« À qui est ce drapeau ? »** (drapeau → 4 noms) : miser sur les drapeaux proches : `drapeaux/ml.svg` / `drapeaux/gn.svg` (mêmes couleurs, ordre inversé), `drapeaux/ci.svg` / `drapeaux/ne.svg` (orange, blanc, vert), `drapeaux/cg.svg` / `drapeaux/sn.svg`.
5. **« Reconnais l'instrument »** (son → 4 photos) : jouer `sons/balafon-senoufo.ogg` ; proposer `culture/balafon.jpg`, `culture/kora.jpg`, `culture/djembe.jpg`, `culture/mbira.jpg`. Variantes avec `sons/kora-metro.m4a`, `sons/mbira.mp3`, `sons/talking-drum.ogg`, `sons/djembe-boucle.mp3`.
6. **« Quelle langue ? »** (son → 4 langues) : `sons/langue-swahili-mfalme.ogg`, `sons/langue-yoruba-oruko.ogg`, `sons/langue-wolof-jigeen.ogg`, `sons/langue-lingala-matondo.wav`, `sons/langue-haoussa-afirka.ogg`, `sons/langue-amharique-question.wav`.
7. **« Que veut dire ce mot ? »** (son → 4 traductions) : `sons/langue-lingala-matondo.wav` (merci), `sons/langue-swahili-nyoka.ogg` (serpent), `sons/langue-wolof-jigeen.ogg` (femme), `sons/langue-yoruba-oruko.ogg` (nom).
8. **« Où suis-je ? » à l'oreille** (son d'ambiance → 4 lieux) : `sons/ambiance-souks-marrakech.mp3` (Maroc), `sons/ambiance-marche-diafarabe.m4a` (Mali), `sons/ambiance-savane.m4a`, `sons/pluie-tropicale.mp3`.
9. **« Quel plat ? »** (photo → 4 noms + pays) : `culture/thieboudienne.jpg`, `culture/injera.jpg`, `culture/jollof.jpg`, `culture/attieke.jpg` ; deuxième temps : poser le pays du plat sur la carte.
10. **« Quel tissu ? »** (photo → nom + pays) : `culture/kente.jpg` (Ghana), `culture/bogolan.jpg` (Mali).
11. **« Vrai ou fake ? »** (photo + affirmation) : `sites/ci-basilique-yamoussoukro.jpg` + « Cette basilique se trouve à Abidjan » (fake : Yamoussoukro) ; `sites/ng-zuma-rock.jpg` + « Ce rocher figure sur un billet de banque » (vrai).
12. **« Ordre chronologique »** (4 photos à ordonner) : `sites/eg-pyramides-gizeh.jpg` (≈ 2500 av. J.-C.), `sites/et-axoum.jpg` (Ier–VIIe s.), `sites/ml-tombouctou-djingareyber.jpg` (XIVe s.), `sites/ci-basilique-yamoussoukro.jpg` (1989).
13. **« Paires site ↔ pays »** (épreuve paires) : `sites/mg-allee-baobabs.jpg` ↔ Madagascar, `sites/sc-anse-source-d-argent.jpg` ↔ Seychelles, `sites/mu-le-morne-brabant.jpg` ↔ Maurice, `sites/cv-pico-do-fogo.jpg` ↔ Cap-Vert (série « îles »).
14. **« Région du continent »** (photo → nord/ouest/centre/est/australe) : tirage dans `sites/` à l'aide du champ `region` (ex. `sites/sd-pyramides-meroe.jpg` → nord, `sites/cm-mont-cameroun.jpg` → centre).
15. **« L'intrus »** (4 photos, une hors série) : trois sites romains `sites/ly-leptis-magna.jpg`, `sites/tn-amphitheatre-el-jem.jpg`, `sites/tn-carthage-thermes-antonin.jpg` + `sites/sd-pyramides-meroe.jpg`.
16. **« Plus haut / plus grand ? »** (comparaison de 2 photos) : `sites/tz-kilimandjaro.jpg` contre `sites/cm-mont-cameroun.jpg` ; `sites/zm-chutes-victoria.jpg` contre `sites/ls-chutes-maletsunyane.jpg` (description à l'appui).
17. **« Quel animal, quel parc ? »** (photo/vidéo → parc + pays) : `sites/ug-bwindi-gorille.jpg`, `videos/rw-gorille-parc-des-volcans.webm`, `videos/cf-elephants-dzanga-bai.webm`, `sites/ga-elephants-lope.jpg`, `sites/tz-serengeti-lion.jpg`.
18. **« Devine en vidéo »** (clip de 10–15 s → 4 choix) : `videos/chutes-victoria.webm` (chutes Victoria / Kalandula / Owu / Maletsunyane, leurres `sites/ao-chutes-kalandula.jpg`, `videos/ng-chutes-owu.webm`), `videos/pyramides-gizeh-survol-3d.webm`.
19. **« Visite guidée 360° »** (panorama Pannellum + points d'intérêt questionnés) : `panoramas/za-montagne-de-la-table.jpg`, `panoramas/za-cape-point-phare.jpg`, `panoramas/za-manchots-simons-town.jpg`, `panoramas/na-foret-kokerboom.jpg`, `panoramas/sn-plage-ouakam.jpg` ; à chaque arrêt, « dans quel pays es-tu ? » puis une question sur la `description_fr`.
20. **« Le Tour d'Afrique en images »** (étape d'un pays = 5 épreuves) : pour le Sénégal, `drapeaux/sn.svg` (drapeau), `sites/sn-ile-de-goree.jpg` et `sites/sn-lac-retba.jpg` (sites), `culture/thieboudienne.jpg` (plat), `sons/langue-wolof-jigeen.ogg` (langue), `panoramas/sn-plage-ouakam.jpg` (visite) ; même gabarit pour l'Égypte, l'Éthiopie, le Nigeria, le Mali, l'Afrique du Sud.

## Remarques pratiques

- Les leurres doivent venir de la même famille (architecture de terre, chutes, îles) : sinon la question se devine par élimination.
- Les clips longs (`sons/kora-metro.m4a`, `sons/ambiance-*.m4a`) peuvent être joués sur un extrait de 10 s.
- Afficher le crédit (`auteur` + `licence`) sous chaque média, voir `LICENCES.md`.
