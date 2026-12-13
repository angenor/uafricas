# Proposition : une gamification au service des 10 projets d'Africans World

Préparée pour la réunion avec Issa, décembre 2026.

Sources :
- les documents d'engagement d'origine ;
- le document « 10 projets portés par Africans World » (décembre 2026) ;
- l'analyse de l'existant ([analyse-gamification-2026-12-02.md](analyse-gamification-2026-12-02.md)) ;
- le benchmark ([benchmark-gamification-2026-12-02.md](benchmark-gamification-2026-12-02.md)).

## 1. Constat

**Ce qui est en ligne** (africans-world.org/activites) :
- des quiz chronométrés ;
- un défi du jour et un défi de la semaine ;
- des duels entre amis ;
- un Championship par pays ;
- des concours de photos à vote à l'aveugle.

**Ce qui ne va pas :**
- **Le jeu reste à l'écart.** Il vit sur sa propre page, rien n'apparaît dans le fil et la communauté ne voit pas qui joue.
- **C'est surtout du quiz.** Le vote par paires existe, mais il est enfermé dans les concours.
- **Il y a peu de contenu.** Un seul module sur quatre est jouable (Afripulse). Afrolang, Codimoi et FactCheck affichent « Bientôt disponible ».
- **La publication des activités n'est pas terminée.** Le contenu ne devient jouable qu'après une revue manuelle, qui fait goulot.
- **Le jeu ne sert pas les missions.** Il n'est relié à aucun des 10 projets.
- **L'engagement présente des failles à corriger avant de tout mettre en avant.** Le paiement simulé permet de créer des points, les J'aime et les partages ne sont pas plafonnés, et 6 badges sont inatteignables.

## 2. Principe

**Chaque mécanique de jeu doit faire avancer un des 10 projets.** Le jeu devient le moyen de :
- collecter des mémoires, des pratiques et des mots ;
- faire connaître la ZLECAf, les destinations et l'histoire ;
- mobiliser la fierté entre pays sans opposer les communautés.

On garde **trois boucles** :
1. **Jouer seul** : quiz, défis, séries.
2. **S'affronter** : duels, batailles, matchs.
3. **Contribuer** : chaque concours fait entrer des contenus utiles dans les modules.

## 3. Mécaniques proposées et projet servi

| Mécanique | S'inspire de | Projet servi |
|---|---|---|
| **Bataille photo dans le fil, « Qui l'emporte ? »** : deux photos, un tap, résultat par pays (plats, tenues, sites, architecture) | sondages Instagram, TikTok | 8 Tourisme, 7 Héritage |
| **Match en direct de 5 min**, pays contre pays ou créateur contre créateur : barre de score, cadeaux Gô à Viemogo, podium des soutiens, une voix gratuite par membre | TikTok LIVE Match | Monétisation, unité |
| **Bataille des alliances** : « cousins à plaisanterie » qui s'affrontent en joutes amicales (proverbes, chants, devinettes), dans un ton de taquinerie bienveillante | Festival des alliances interethniques | 10 Langues, 9 Valeurs |
| **Défis culturels en vidéo côte à côte** : « dis ce proverbe dans ta langue », « 3 mots en wolof » (spec 015) | Duo et Stitch de TikTok | 10 Langues, Afrolang |
| **Grand concours annuel « Mémoire des familles »** : photos anciennes et récits, avec un prix du jury et un prix du public | Wiki Loves Africa | 6 Mémoires |
| **Tournoi à élimination directe** des bonnes pratiques ou des innovations, une manche par jour dans le fil | tableau de type March Madness | 9 Bonnes pratiques (prix annuel) |
| **Grand Quiz du dimanche** en direct, pays contre pays, sur des thèmes qui tournent : ZLECAf, histoire, destinations, désinformation | HQ Trivia (sans argent ni vidéo lourde) | 1 ZLECAf, 5 Désinformation, 7 Héritage |
| **« Vrai ou fake ? »** : épreuve rapide dans le fil, tirée des fact-checks publiés | quiz Instagram | 5 Désinformation |
| **Journée d'un pays**, une fois par mois : épreuves à points doublés, badge, concours photo éclair sur ses destinations | Pokémon GO Community Day | 8 Tourisme, « Découvre ton continent » |
| **Ligues hebdomadaires** de 30 joueurs, divisions aux noms africains, et séries de jours joués | Duolingo | Fidélisation |
| **Deux classements par module** : Champion pour le score, Légende locale pour l'assiduité | Strava | Fidélisation |
| **Fresque d'Afrique** pendant 72 h, une fois par an, carte de l'Afrique en pixels | r/place | 1 Unité, diaspora |

## 4. Ce qui existe déjà et qu'on réutilise

- **Vote par paires à l'aveugle, modération, jury et signalement** (feature 014) : c'est déjà le cœur d'une bataille photo. Il faut :
  - le sortir dans le fil sous forme de carte ;
  - passer à un score Elo.
- **LiveKit** (Afrolang, événements en direct) : il porte déjà les matchs en direct.
- **Cadeaux Gô à Viemogo** (feature 008) : ils deviennent les points de soutien des matchs.
- **Championship par pays et carte** : il devient une suite de matchs datés, et plus seulement un classement.
- **Duels** et **parties à horloge serveur** : ils servent de base au Grand Quiz et aux défis.

## 5. Garde-fous

- **Pas de pay-to-win.**
  - Le prix du public se joue avec une voix gratuite par membre.
  - Les cadeaux ne pèsent que dans les batailles de soutien, avec un rendement décroissant.
  - Ils ne comptent jamais dans un concours qui décerne un titre (décision H2 du 2026-10-04).
- **Aucun gain en argent et pas de hasard payant**, pour éviter d'être assimilé à un jeu d'argent (ARJEL et équivalents). Validation juridique à prévoir.
- **Mineurs** : âge minimum pour les cadeaux et les directs.
- **Unité d'abord** : les batailles entre pays ou entre ethnies restent bienveillantes. Elles sont modérées et ne peuvent pas porter sur des sujets qui divisent (projet 5 : discours de haine et xénophobie).
- **Anti-fraude** : comptes vérifiés et anciens pour voter, voix suspectes écartées, audit public des finales.
- **Faible bande passante** : vignettes légères, résultats poussés par SSE, mode « score seul » pour les directs.

## 6. Feuille de route proposée

**Lot 0 : assainir (1 à 2 semaines)**
- Bloquer la création de points par le paiement simulé.
- Plafonner les J'aime et les partages.
- Corriger les 6 badges inatteignables.
- Terminer la publication des activités : désengorger la revue admin et ouvrir Afrolang, Codimoi et FactCheck.

**Lot 1 : le jeu entre dans le fil**
- Cartes « Qui l'emporte ? » et « Vrai ou fake ? ».
- Résultats de concours et de duels republiés dans le fil.
- Score Elo.

**Lot 2 : les batailles**
- Tournois à élimination directe.
- Bataille des alliances.
- Ligues hebdomadaires et séries.

**Lot 3 : le direct**
- Match de 5 min alimenté par les cadeaux, une fois CinetPay branché.
- Grand Quiz du dimanche.

**Lot 4 : les événements**
- Journée d'un pays.
- Concours annuel « Mémoire des familles ».
- Défis vidéo (spec 015).
- Fresque d'Afrique.

## 7. Décisions à prendre en réunion

1. Valider le principe « chaque jeu sert un des 10 projets », et choisir les 2 projets à servir en premier.
2. Fixer le poids des cadeaux dans les matchs : plafond par donateur ou rendement décroissant.
3. Choisir la cible du Lot 1 : le fil, ou d'abord la page Activités.
4. Désigner qui alimente les épreuves (équipe éditoriale ou contributeurs) et à quel rythme.
5. Fixer la date de branchement de CinetPay, condition préalable aux matchs en direct.
