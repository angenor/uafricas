// Thème ajouté à la demande d'AfricanS (décembre 2026), absent de la maquette :
// la décolonisation des mentalités et des pratiques. `ideaforces-integrer.mjs`
// l'installe après la copie, pour qu'une nouvelle livraison ne l'efface pas.
// Un défi = [titre, le problème, la question posée], plus son icône (Lucide,
// parmi les dessins de `icones-defis.js`). Un titre est unique sur toute la page.
export const THEME = {
  id: 'mentalites', famille: 'image', nom: 'Décoloniser les mentalités', complet: 'Décolonisation des mentalités et des pratiques',
  // Un maillon qui s'ouvre.
  icone: 'M9 17H7A5 5 0 0 1 7 7h2M15 7h2a5 5 0 0 1 4 8M8 12h4M3 3l18 18',
}

export const DEFIS = [
  // Les noms et les langues
  ['Valoriser les noms et les prénoms africains', 'Un prénom africain est parfois jugé démodé, difficile ou peu sérieux. Certains le cachent à l’école ou sur un CV.', 'Comment redonner aux familles l’envie de transmettre leurs noms et d’en raconter le sens ?', 'badge-check'],
  ['La langue du colonisateur comme preuve d’intelligence', 'Bien parler français, anglais ou portugais passe pour du savoir. Se tromper fait rire, et des gens compétents se taisent.', 'Comment juger une personne sur ce qu’elle sait, et non sur son accent ?', 'languages'],
  ['L’enfant puni pour avoir parlé sa langue', 'Dans certaines écoles, parler sa langue maternelle vaut encore une amende ou une moquerie.', 'Comment faire cesser ces punitions et donner sa place à la langue de la maison ?', 'message-circle'],
  ['Les mots qui rabaissent', '« Dialecte » pour une langue, « tribu » pour un peuple, « folklore » pour un art : ces mots hérités classent les cultures.', 'Quels mots abandonner, et par quoi les remplacer à l’école et dans les médias ?', 'megaphone'],
  // Les savoirs
  ['Les savoirs locaux jugés inférieurs', 'Bâtir, soigner la terre, prévoir la pluie : des savoirs éprouvés sont écartés parce qu’ils ne viennent pas d’un livre.', 'Comment les étudier, les vérifier et leur donner une place à côté des autres sciences ?', 'lightbulb'],
  ['Les penseurs africains absents des programmes', 'Beaucoup d’élèves citent des philosophes d’Europe, mais aucun penseur de leur propre pays.', 'Quels auteurs et quels textes d’Afrique étudier à l’école et à l’université ?', 'book-open'],
  ['La recherche sur l’Afrique décidée ailleurs', 'Les sujets, l’argent et les revues viennent souvent de l’étranger, et les résultats y restent.', 'Comment choisir, financer et publier nos recherches depuis l’Afrique ?', 'flask-conical'],
  ['Le diplôme étranger préféré au diplôme du pays', 'À compétence égale, celui qui a étudié au loin passe souvent devant.', 'Comment faire reconnaître la valeur des formations d’ici, et les améliorer là où il le faut ?', 'award'],
  // Les choix de tous les jours
  ['Croire que ce qui vient d’ailleurs est toujours meilleur', 'Un produit local est parfois vendu sous un nom étranger pour inspirer confiance.', 'Comment gagner la confiance des acheteurs, par la qualité et par la fierté ?', 'shopping-bag'],
  ['Nos aliments vus comme une nourriture de pauvre', 'Mil, fonio, manioc ou feuilles sont délaissés, tandis qu’un plat importé marque la réussite.', 'Comment remettre les aliments du pays à la table des fêtes, des écoles et des hôtels ?', 'sprout'],
  ['Les cheveux naturels mal vus à l’école et au travail', 'Tresses, afros et locks sont parfois interdits ou jugés négligés.', 'Quelles règles changer pour que chacun puisse porter ses cheveux naturels ?', 'sparkles'],
  ['Les tenues africaines au bureau et à l’école', 'Le costume sombre reste la tenue sérieuse, même par grande chaleur. Le pagne attend le vendredi ou les fêtes.', 'Comment faire de nos étoffes une tenue de travail comme une autre ?', 'shirt'],
  ['Des héros africains pour nos enfants', 'Dessins animés, jouets et poupées montrent surtout d’autres visages et d’autres histoires.', 'Comment créer et diffuser des contes, des jeux et des héros d’ici ?', 'baby'],
  // Les institutions et le pouvoir
  ['Une administration faite pour commander', 'L’administration coloniale contrôlait la population. Il en reste parfois le guichet qui ordonne et l’usager qui supplie.', 'Quels gestes et quelles règles changer pour que l’administration soit au service des gens ?', 'landmark'],
  ['Les lois héritées de la colonisation', 'Des textes anciens, écrits pour d’autres buts, s’appliquent encore sans avoir été rediscutés.', 'Quelles lois relire en premier, et avec qui les réécrire ?', 'scale'],
  ['La palabre et nos façons de décider ensemble', 'Écouter chacun, chercher l’accord, réparer le tort : ces pratiques sont peu reconnues par les institutions.', 'Comment s’en inspirer aujourd’hui, avec la voix des femmes et des jeunes ?', 'users'],
  ['Les noms de rues et les monuments coloniaux', 'Des rues, des écoles et des places honorent encore ceux qui ont conquis ou soumis le pays.', 'Faut-il renommer, déplacer ou expliquer, et comment en décider avec les habitants ?', 'signpost'],
  ['L’expert étranger écouté avant celui du pays', 'Le même conseil paraît plus sûr quand il vient de loin, et il coûte souvent plus cher.', 'Comment consulter d’abord les compétences du pays et du continent ?', 'briefcase'],
  // Le regard sur soi et sur les autres
  ['Réussir, est-ce forcément partir ?', 'Pour beaucoup de familles, la réussite se mesure au visa obtenu et au pays où l’on vit.', 'Comment montrer et soutenir d’autres façons de réussir, ici ?', 'plane-takeoff'],
  ['Attendre la solution de l’extérieur', 'Un projet démarre quand un partenaire étranger paie, et s’arrête quand il s’en va.', 'Comment commencer avec nos propres moyens, même petits ?', 'hourglass'],
  ['Les divisions entre peuples durcies par la colonisation', 'Des administrations coloniales ont classé et opposé des peuples voisins. Certaines méfiances durent encore.', 'Comment enseigner cette histoire et retrouver ce qui nous relie ?', 'heart-handshake'],
  ['Les spiritualités africaines traitées avec mépris', 'Des croyances anciennes sont réduites à la sorcellerie, sans être connues.', 'Comment les faire connaître avec respect, sans blesser aucune religion ?', 'flame'],
  ['Garder ce qui élève, changer ce qui blesse', 'Décoloniser n’est pas tout reprendre du passé : certaines pratiques, d’ici ou d’ailleurs, font du tort.', 'Comment choisir ensemble les traditions à transmettre et celles à abandonner ?', 'list-checks'],
]
