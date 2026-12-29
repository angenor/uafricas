// Les 309 sujets, repris du document « Ideaforces - sujets proposes » : titre, enjeu, question au débat.
const SUJETS_PAR_THEME = {
  police: [
    ["Les rackets aux postes de contrôle routiers","Les prélèvements informels exigés aux chauffeurs et aux voyageurs renchérissent le transport des personnes et des marchandises, et minent la confiance envers les forces de l’ordre.","Comment supprimer les paiements illégaux aux contrôles routiers tout en maintenant la sécurité ?"],
    ["Le nombre et l’emplacement des postes de contrôle","Sur certains axes, les postes se succèdent sans justification claire de sécurité, ce qui multiplie les arrêts, les pertes de temps et les occasions de racket.","Selon quels critères faudrait-il fixer, publier et limiter les postes de contrôle sur les routes ?"],
    ["Les amendes payées sans reçu","Une amende réglée en espèces sans quittance n’entre pas dans les caisses publiques et entretient l’arbitraire.","Comment généraliser le paiement des amendes par voie traçable, avec un reçu systématique ?"],
    ["Les relations entre la police et les citoyens","Beaucoup de citoyens évitent de porter plainte ou de témoigner, par crainte d’être mal reçus ou de devoir payer.","Quelles mesures rendraient les commissariats plus accueillants et plus redevables envers la population ?"],
    ["Le contrôle interne des forces de l’ordre","Les inspections internes manquent souvent de moyens et d’indépendance, et les sanctions sont rarement rendues publiques.","Comment renforcer un contrôle indépendant des abus commis par des agents de police ou de gendarmerie ?"],
    ["La rémunération et les conditions de travail des agents","Des salaires faibles, payés en retard, et un manque d’équipement sont souvent avancés pour expliquer les dérives.","Quel équilibre trouver entre meilleure rémunération, moyens de travail et exigence d’intégrité ?"],
    ["La protection des lanceurs d’alerte","Ceux qui dénoncent la corruption s’exposent à des représailles, faute de protection juridique effective.","Quelles garanties concrètes faut-il pour protéger ceux qui signalent des faits de corruption ?"],
    ["L’éducation à l’intégrité dès l’école","La tolérance envers les « petits arrangements » s’installe tôt et se transmet d’une génération à l’autre.","Comment enseigner l’intégrité et le refus de la corruption à l’école et dans les familles ?"],
    ["Les arrestations arbitraires pour obtenir de l’argent","Des contrôles d’identité, surtout la nuit, se terminent par une « amende » sans fondement pour éviter le commissariat.","Comment protéger les citoyens contre les interpellations abusives et les extorsions ?"],
    ["Les paiements pour obtenir un document officiel","Carte d’identité, passeport, casier judiciaire ou permis de construire : payer « pour aller vite » est devenu courant.","Quelles réformes rendraient l’obtention d’un document rapide, traçable et sans paiement informel ?"],
    ["Le permis de conduire obtenu sans examen réel","Des permis sont délivrés contre paiement, sans formation ni épreuve sérieuse, ce qui met des vies en danger.","Comment garantir que chaque permis corresponde à une vraie formation et à un vrai examen ?"],
    ["Les recrutements dans la fonction publique contre paiement","Des candidats versent de l’argent pour réussir un concours ou obtenir un poste, au détriment du mérite.","Comment rendre les concours administratifs transparents et fondés sur le mérite ?"],
    ["Les « frais de dossier » illégaux dans les administrations","Des usagers paient des frais qui ne figurent dans aucun texte, sans reçu.","Comment afficher et faire respecter les tarifs officiels de chaque démarche ?"],
    ["Les prélèvements sur les petits commerçants","Des agents encaissent des taxes non officielles auprès des vendeurs de marché et des commerçants ambulants.","Comment protéger les petits commerçants contre les prélèvements illégaux ?"],
    ["La corruption dans les aéroports","Voyageurs et membres de la diaspora sont parfois sollicités pour des paiements au contrôle des bagages ou des documents.","Comment rendre les contrôles aéroportuaires transparents et sans sollicitation ?"]
  ],
  finances: [
    ["Les détournements de deniers publics dans la fonction publique","Les fonds publics détournés manquent ensuite aux écoles, aux centres de santé et aux routes, et l’impunité encourage la répétition.","Quels dispositifs de prévention, de contrôle et de sanction rendraient les détournements plus difficiles et plus risqués ?"],
    ["Les agents fictifs et les doublons dans les fichiers de paie","Des salaires continuent d’être versés à des agents absents, décédés ou inexistants, au détriment du budget.","Comment assainir durablement les fichiers de la fonction publique et contrôler la présence réelle des agents ?"],
    ["L’orientation prioritaire du budget de l’État vers l’investissement","Dans beaucoup de budgets, le fonctionnement absorbe l’essentiel des ressources, au détriment des investissements qui préparent l’avenir.","Quelle part minimale du budget devrait aller à l’investissement, et comment la protéger d’une année à l’autre ?"],
    ["Le train de vie de l’État","Véhicules de fonction, missions, cérémonies et institutions nombreuses pèsent sur les finances publiques et choquent les citoyens.","Quelles dépenses de prestige ou de confort pourraient être réduites, et comment rendre ces dépenses publiques ?"],
    ["La transparence du budget pour les citoyens","Le budget de l’État reste un document technique, peu lisible et rarement publié sous une forme accessible.","Comment présenter le budget et son exécution de façon claire, en langues nationales, pour que chaque citoyen puisse le suivre ?"],
    ["Le recouvrement de l’impôt et l’élargissement de l’assiette fiscale","La charge fiscale repose sur un petit nombre de contribuables, tandis qu’une grande partie de l’activité échappe à l’impôt.","Comment élargir la base fiscale de façon juste, sans étouffer les petites activités ?"],
    ["Les exonérations fiscales accordées sans évaluation","Des avantages fiscaux importants sont accordés à certaines entreprises sans que leurs effets sur l’emploi ou l’investissement soient mesurés.","Comment encadrer, publier et évaluer les exonérations fiscales ?"],
    ["L’endettement public et l’usage des emprunts","Les citoyens savent rarement à quoi servent les emprunts contractés en leur nom, ni à quelles conditions.","Quelles règles garantiraient que la dette finance des projets utiles et que ses conditions soient connues ?"],
    ["Les flux financiers illicites et l’évasion fiscale","L’Afrique perd chaque année des ressources importantes par la fausse facturation, l’évasion fiscale et le transfert illicite de capitaux.","Quelles actions nationales et continentales permettraient de retenir ces ressources sur le continent ?"],
    ["Les retards de paiement de l’État envers les entreprises","Les PME qui travaillent pour l’État attendent parfois des mois, voire des années, avant d’être payées, ce qui les met en difficulté.","Comment garantir des délais de paiement raisonnables aux fournisseurs de l’État ?"],
    ["Le contrôle des comptes publics","Les rapports des cours des comptes et des inspections sont parfois peu publiés et rarement suivis de sanctions.","Comment donner plus de force et de visibilité aux organes de contrôle des finances publiques ?"],
    ["La récupération des biens mal acquis","Les avoirs issus de détournements sont souvent placés à l’étranger et rarement restitués aux populations.","Comment identifier, saisir et restituer les biens mal acquis au profit des citoyens ?"],
    ["Les fonds spéciaux et les caisses non contrôlées","Certaines lignes budgétaires échappent à tout contrôle et à toute justification publique.","Faut-il limiter les fonds spéciaux et soumettre leur usage à un contrôle indépendant ?"],
    ["Les marchés passés de gré à gré","Des marchés importants sont attribués sans mise en concurrence, ce qui ouvre la porte aux surfacturations.","Dans quels cas limiter strictement les marchés de gré à gré, et comment publier leurs justifications ?"],
    ["Les surfacturations dans les achats publics","Fournitures, véhicules ou travaux sont parfois payés plusieurs fois leur prix réel.","Comment publier des prix de référence et comparer les achats publics à ces prix ?"],
    ["L’enrichissement illicite et la déclaration de patrimoine","Les déclarations de patrimoine des responsables publics sont rarement publiées ou vérifiées.","Comment rendre les déclarations de patrimoine obligatoires, publiques et contrôlées ?"],
    ["Les avantages des anciens dirigeants","Pensions, véhicules, logements et personnel accordés à vie aux anciens responsables pèsent sur le budget.","Quels avantages sont justifiés, et comment les plafonner et les rendre publics ?"],
    ["Les entreprises publiques déficitaires","Des sociétés d’État accumulent les pertes, renflouées chaque année par le budget sans plan de redressement.","Comment évaluer, réformer ou restructurer les entreprises publiques déficitaires ?"],
    ["Les salaires des agents publics payés en retard","Les retards de salaire démotivent les agents et favorisent la corruption et l’absentéisme.","Comment garantir le paiement régulier des salaires de la fonction publique ?"],
    ["L’usage de l’argent public en période électorale","Moyens de l’État et dépenses publiques sont parfois mobilisés au service de campagnes électorales.","Quelles règles pour empêcher l’usage des moyens publics à des fins de campagne ?"]
  ],
  sante: [
    ["Les détournements de matériels et de médicaments dans les services publics de santé","Des médicaments, des réactifs ou du matériel fournis gratuitement par l’État se retrouvent revendus ou disparaissent avant d’atteindre les patients.","Comment assurer la traçabilité des médicaments et du matériel, du dépôt central jusqu’au patient ?"],
    ["Les ruptures de stock de médicaments essentiels","Les patients doivent souvent acheter eux-mêmes des produits de base qui devraient être disponibles dans les centres publics.","Comment mieux prévoir, commander et distribuer les médicaments essentiels ?"],
    ["Les médicaments contrefaits et la vente de rue","Des médicaments de qualité douteuse circulent librement et mettent des vies en danger.","Comment lutter contre les faux médicaments tout en rendant les vrais accessibles et abordables ?"],
    ["Les paiements informels exigés aux patients","Des patients doivent payer « pour être servis » ou pour obtenir un lit, même lorsque les soins sont censés être gratuits.","Comment supprimer les paiements informels dans les structures publiques de santé ?"],
    ["L’absentéisme et la double activité des soignants","Des agents de santé publics sont absents de leur poste ou orientent les patients vers leur activité privée.","Comment concilier l’activité privée des soignants avec leur présence effective à l’hôpital public ?"],
    ["L’entretien des équipements médicaux","Des appareils coûteux restent en panne pendant des mois faute de maintenance, de pièces ou de techniciens.","Comment organiser et financer la maintenance des équipements hospitaliers ?"],
    ["Le financement de la santé et la couverture maladie","Une grande partie des dépenses de santé est payée directement par les familles, ce qui pousse certaines à renoncer aux soins.","Comment étendre une couverture maladie accessible à tous, y compris aux travailleurs de l’économie informelle ?"],
    ["Les soins à l’étranger des dirigeants","Lorsque les responsables publics se font soigner à l’étranger, les hôpitaux nationaux ne bénéficient pas des mêmes exigences.","Faut-il encadrer les évacuations sanitaires financées par l’État, et comment investir plutôt dans les hôpitaux locaux ?"],
    ["L’hygiène hospitalière et les déchets biomédicaux","Le manque d’eau, de toilettes et de traitement des déchets expose patients, soignants et riverains à des infections.","Quelles normes minimales d’hygiène et de gestion des déchets imposer dans chaque structure de santé ?"],
    ["L’accès aux soins en zone rurale","Les distances, le coût du transport et le manque de personnel rendent les soins difficiles d’accès hors des villes.","Comment rapprocher les soins des populations rurales, notamment pour les femmes enceintes et les enfants ?"],
    ["Le départ des médecins et des infirmiers","De nombreux soignants formés en Afrique partent exercer à l’étranger, ce qui affaiblit les systèmes de santé.","Comment retenir les soignants et associer ceux de la diaspora au renforcement des systèmes de santé ?"],
    ["Le paiement exigé avant les soins d’urgence","Des blessés ou des malades graves attendent que leur famille paie avant d’être pris en charge.","Comment garantir les premiers soins d’urgence sans paiement préalable ?"],
    ["La rétention des patients ou des corps pour impayés","Des patients guéris ou des défunts sont retenus à l’hôpital tant que la facture n’est pas réglée.","Comment mettre fin à ces pratiques tout en assurant le financement des hôpitaux ?"],
    ["La santé mentale","Les troubles psychiques sont peu pris en charge, souvent stigmatisés, et les malades parfois enchaînés ou abandonnés.","Comment développer des soins de santé mentale accessibles et respectueux de la dignité ?"],
    ["Les moustiquaires et les produits de prévention revendus","Des moustiquaires ou médicaments distribués gratuitement sont détournés de leur usage ou revendus.","Comment s’assurer que les produits de prévention atteignent et protègent les familles visées ?"],
    ["Le manque de sang dans les hôpitaux","Les banques de sang manquent de réserves, ce qui coûte des vies lors des accouchements et des accidents.","Comment encourager le don de sang volontaire et organiser l’approvisionnement ?"],
    ["Les maladies chroniques","Diabète, hypertension et insuffisance rénale progressent, alors que les traitements de longue durée restent hors de portée de beaucoup.","Comment rendre le dépistage et le traitement des maladies chroniques accessibles ?"],
    ["Les certificats médicaux de complaisance","Des certificats sont délivrés contre paiement, sans examen, pour un emploi, un permis ou un arrêt de travail.","Comment garantir la fiabilité des certificats médicaux ?"]
  ],
  infrastructures: [
    ["L’entretien des infrastructures publiques","Bâtiments administratifs, écoles et hôpitaux se dégradent rapidement faute d’entretien prévu et financé.","Comment inscrire et protéger un budget d’entretien pour chaque infrastructure publique dès sa construction ?"],
    ["L’entretien des infrastructures routières","Des routes neuves se dégradent en quelques années, faute d’entretien courant, ce qui coûte ensuite bien plus cher à reconstruire.","Comment organiser un entretien régulier des routes, avec qui et avec quels moyens ?"],
    ["Le financement durable de l’entretien routier","Les fonds d’entretien routier sont parfois sous-alimentés ou détournés de leur objet.","Quelles ressources dédiées (péages, taxes sur les carburants, fonds routiers) faut-il mobiliser, et comment les protéger ?"],
    ["La surcharge des camions","Les camions surchargés détruisent prématurément les chaussées et les ponts.","Comment faire respecter les charges à l’essieu sans créer de nouvelles occasions de racket ?"],
    ["Les chantiers inachevés ou abandonnés","Des écoles, des centres de santé ou des routes restent à l’état de chantier pendant des années, malgré les fonds engagés.","Comment recenser les chantiers abandonnés, en expliquer les causes et les achever ?"],
    ["La qualité des travaux publics","Des ouvrages mal construits se fissurent ou s’effondrent peu après leur réception.","Comment renforcer le contrôle des travaux et la responsabilité des entreprises et des contrôleurs ?"],
    ["Le suivi citoyen des chantiers","Les habitants voient les travaux mais ignorent souvent le coût, le délai et l’entreprise responsable.","Comment permettre aux citoyens de suivre et de signaler l’avancement des chantiers publics près de chez eux ?"],
    ["L’éclairage public","Des quartiers entiers restent dans l’obscurité, ce qui augmente l’insécurité et limite l’activité économique le soir.","Comment étendre et entretenir l’éclairage public, par exemple avec l’énergie solaire ?"],
    ["Les caniveaux et l’évacuation des eaux de pluie","Des caniveaux bouchés par les déchets provoquent inondations, maladies et dégradation des routes.","Qui doit curer les caniveaux, avec quels moyens, et comment associer les habitants ?"],
    ["Les pistes rurales","Sans pistes praticables, les producteurs ne peuvent pas écouler leurs récoltes et les malades ne peuvent pas rejoindre les centres de santé.","Comment ouvrir et entretenir les pistes rurales avec les communautés locales ?"],
    ["Le vol et le vandalisme des équipements publics","Câbles électriques, panneaux, plaques d’égout et équipements scolaires sont volés ou dégradés.","Comment protéger les équipements publics et responsabiliser les habitants dans leur préservation ?"],
    ["Les bâtiments qui s’effondrent","Des immeubles construits sans respect des normes s’effondrent, faisant des victimes.","Comment faire respecter les normes de construction et contrôler les chantiers privés ?"],
    ["L’inspection des ponts et des ouvrages","Ponts et ouvrages d’art sont rarement inspectés, jusqu’à la rupture.","Comment organiser l’inspection régulière des ponts et des ouvrages sensibles ?"],
    ["La sécurité incendie des marchés","Des marchés partent régulièrement en fumée, ruinant des milliers de commerçants.","Quelles mesures de prévention incendie imposer dans les marchés et comment les financer ?"],
    ["Les toilettes publiques","Gares, marchés et lieux publics manquent de toilettes propres et accessibles.","Comment installer et entretenir des toilettes publiques dans les lieux fréquentés ?"],
    ["Les feux de signalisation en panne","Des carrefours restent sans feux ou avec des feux éteints pendant des mois.","Qui doit entretenir la signalisation routière, avec quels moyens ?"]
  ],
  communes: [
    ["Le financement des communes","Beaucoup de communes disposent de ressources trop faibles pour assurer les services de base qu’on attend d’elles.","Quelles ressources stables et prévisibles faudrait-il garantir aux communes ?"],
    ["Les compétences transférées sans les moyens","L’État transfère des responsabilités aux collectivités (écoles, santé, eau) sans transférer les budgets correspondants.","Comment faire en sorte que chaque compétence transférée s’accompagne des moyens nécessaires ?"],
    ["La fiscalité locale et son recouvrement","Les taxes locales sont mal recouvrées, parfois détournées, et les habitants ne voient pas à quoi elles servent.","Comment améliorer le recouvrement des taxes locales et montrer leur utilisation aux contribuables ?"],
    ["Le budget participatif","Les habitants sont rarement consultés sur les priorités d’investissement de leur commune.","Comment associer les habitants au choix des investissements communaux ?"],
    ["La transparence des comptes communaux","Les budgets et les comptes des communes sont rarement publiés ou affichés.","Quelles informations chaque commune devrait-elle publier, et sous quelle forme ?"],
    ["La gestion des marchés municipaux et des gares routières","Ces équipements génèrent des recettes importantes, souvent mal suivies et sources de conflits.","Comment gérer marchés et gares routières de façon transparente et rentable pour la commune ?"],
    ["L’enregistrement des naissances et l’état civil","Des millions d’enfants ne sont pas déclarés à la naissance, ce qui les prive ensuite de droits essentiels.","Comment rendre l’enregistrement des naissances simple, gratuit et accessible partout ?"],
    ["Le rôle des autorités traditionnelles","Chefs coutumiers et religieux jouent un rôle important dans la vie locale, sans toujours être associés à la gouvernance communale.","Comment articuler autorités traditionnelles et élus locaux au service des populations ?"],
    ["La coopération entre communes","Les petites communes n’ont pas la taille suffisante pour gérer seules les déchets, l’eau ou les transports.","Comment encourager les communes à mutualiser leurs services et leurs investissements ?"],
    ["La formation des élus et des agents locaux","Les élus et le personnel communal manquent souvent de formation en gestion, en finances et en planification.","Quels programmes de formation proposer aux élus et aux agents des collectivités ?"],
    ["Les ventes multiples de parcelles","Une même parcelle est parfois attribuée ou vendue à plusieurs personnes, avec la complicité d’agents.","Comment fiabiliser l’attribution des parcelles et le registre foncier communal ?"],
    ["Les taxes municipales perçues sans reçu","Des collecteurs encaissent les taxes en espèces sans remettre de reçu, et les recettes disparaissent.","Comment rendre la collecte des taxes municipales traçable ?"],
    ["Les déguerpissements sans relogement","Des habitants ou commerçants sont expulsés sans préavis suffisant ni solution de relogement.","Quelles règles respecter avant tout déguerpissement ?"],
    ["L’adressage des rues","Sans noms de rues ni numéros, les secours, les livraisons et la collecte des impôts locaux sont compliqués.","Comment généraliser l’adressage des rues dans les villes et les quartiers ?"],
    ["Les cimetières saturés","Dans plusieurs villes, les cimetières sont pleins et les nouveaux espaces manquent.","Comment planifier et gérer les espaces funéraires dans les communes ?"]
  ],
  environnement: [
    ["La gestion des déchets plastiques","Sachets, bouteilles et emballages plastiques envahissent les rues, les champs, les cours d’eau et les côtes.","Comment réduire les plastiques à la source, organiser leur collecte et développer leur recyclage ?"],
    ["L’application des interdictions de sacs plastiques","Plusieurs pays ont interdit certains sacs plastiques, mais l’application reste inégale faute d’alternatives et de contrôles.","Comment faire respecter ces interdictions et rendre les alternatives accessibles et bon marché ?"],
    ["La collecte des ordures ménagères","Dans de nombreux quartiers, la collecte est irrégulière ou inexistante, et les déchets s’accumulent.","Comment organiser une collecte régulière et abordable, y compris dans les quartiers populaires ?"],
    ["Les dépôts sauvages et le brûlage à l’air libre","Les déchets brûlés ou abandonnés polluent l’air, les sols et l’eau, et nuisent à la santé.","Comment supprimer les dépôts sauvages et créer des décharges contrôlées ?"],
    ["Le recyclage et l’économie circulaire","Les récupérateurs informels font déjà vivre une partie du recyclage, sans reconnaissance ni protection.","Comment structurer une filière de recyclage créatrice d’emplois, en y intégrant les récupérateurs ?"],
    ["Les déchets électroniques","Des équipements électroniques usagés arrivent en grand nombre et sont démantelés dans des conditions dangereuses.","Comment encadrer l’importation et le traitement des déchets électroniques ?"],
    ["La responsabilité des producteurs d’emballages","Les entreprises qui mettent des emballages sur le marché contribuent rarement au coût de leur élimination.","Faut-il rendre les producteurs et importateurs responsables du financement de la collecte et du recyclage ?"],
    ["La pollution de l’air dans les grandes villes","Véhicules anciens, générateurs et brûlage des déchets dégradent la qualité de l’air urbain.","Quelles mesures prioritaires prendre pour améliorer l’air des villes africaines ?"],
    ["La déforestation et le charbon de bois","La demande en bois de chauffe et en charbon accélère la disparition des forêts.","Comment réduire la dépendance au charbon de bois tout en protégeant les revenus de ceux qui en vivent ?"],
    ["L’érosion côtière","Le recul du littoral menace des habitations, des routes et des activités de pêche et de tourisme.","Comment protéger les côtes et accompagner les populations menacées ?"],
    ["Les inondations urbaines","Constructions en zones inondables et absence de drainage transforment chaque saison des pluies en catastrophe.","Comment prévenir les inondations par l’urbanisme, le drainage et l’alerte précoce ?"],
    ["La pollution des cours d’eau","Orpaillage, rejets industriels et eaux usées non traitées contaminent rivières et nappes.","Comment surveiller et sanctionner la pollution des cours d’eau ?"],
    ["Les sachets d’eau en plastique","Les sachets d’eau vendus partout sont une source majeure de déchets plastiques dans les rues.","Quelles alternatives et quel système de collecte pour les sachets d’eau ?"],
    ["La vidange des fosses septiques et les eaux usées","Les boues de vidange sont souvent déversées dans la nature, faute de stations de traitement.","Comment organiser la collecte et le traitement des eaux usées et des boues de vidange ?"],
    ["Les pesticides interdits et dangereux","Des pesticides interdits ailleurs circulent encore et intoxiquent agriculteurs, sols et consommateurs.","Comment contrôler la vente des pesticides et promouvoir des alternatives plus sûres ?"],
    ["L’extraction de sable sur les plages et dans les rivières","Le prélèvement de sable pour la construction accélère l’érosion et détruit des écosystèmes.","Comment encadrer l’extraction de sable et développer des matériaux de substitution ?"],
    ["Les feux de brousse","Les feux de brousse incontrôlés détruisent les sols, la végétation et parfois des villages.","Comment prévenir les feux de brousse avec les communautés ?"],
    ["La pollution sonore","Bruit des générateurs, des klaxons et des haut-parleurs nuit au repos et à la santé des citadins.","Quelles règles contre le bruit, et comment les faire respecter ?"]
  ],
  eau: [
    ["L’accès à l’eau potable","Une partie importante de la population, surtout rurale, n’a pas accès à une eau potable sûre et proche.","Comment accélérer l’accès à l’eau potable pour tous, à un coût supportable ?"],
    ["Les forages en panne","De nombreux forages et pompes tombent en panne quelques années après leur installation, faute de maintenance.","Comment organiser et financer la maintenance des points d’eau avec les communautés ?"],
    ["Les coupures d’électricité","Les délestages fréquents pénalisent les ménages, les entreprises, les hôpitaux et les écoles.","Quelles réformes permettraient une fourniture d’électricité fiable ?"],
    ["Les branchements illégaux et les pertes sur le réseau","Les fraudes et les pertes techniques privent les sociétés d’électricité de revenus nécessaires à l’investissement.","Comment réduire les pertes et les fraudes sur les réseaux d’eau et d’électricité ?"],
    ["L’énergie solaire décentralisée","Le potentiel solaire du continent reste largement sous-exploité, notamment pour les villages non raccordés.","Comment développer les mini-réseaux et les kits solaires dans les zones rurales ?"],
    ["La cuisson propre","La cuisson au bois et au charbon expose les femmes et les enfants à des fumées nocives.","Comment rendre le gaz, les foyers améliorés ou d’autres solutions propres accessibles aux ménages modestes ?"],
    ["La tarification sociale de l’eau et de l’électricité","Les tarifs pèsent lourdement sur les ménages pauvres, tandis que certains gros consommateurs bénéficient d’avantages.","Comment fixer des tarifs justes, qui protègent les plus modestes sans fragiliser les services ?"],
    ["Les factures d’électricité estimées","Des ménages reçoivent des factures estimées sans rapport avec leur consommation réelle.","Comment généraliser les compteurs fiables et des factures justes ?"],
    ["Les subventions aux carburants","Les subventions aux carburants coûtent cher à l’État et profitent souvent davantage aux ménages aisés.","Comment réorienter ces subventions vers ceux qui en ont vraiment besoin ?"],
    ["Le carburant de contrebande","Du carburant vendu au bord des routes, souvent frelaté, échappe aux taxes et provoque des accidents.","Comment réduire la contrebande de carburant sans priver les zones mal desservies ?"],
    ["Le prix de l’eau vendue par les revendeurs","Faute de réseau, les ménages pauvres achètent l’eau plus cher aux revendeurs que les ménages raccordés.","Comment rapprocher les points d’eau à prix social des quartiers non raccordés ?"]
  ],
  education: [
    ["L’absentéisme des enseignants et les classes surchargées","Des élèves passent des journées sans enseignant ou dans des classes de plus de cent élèves.","Comment assurer la présence des enseignants et des effectifs raisonnables par classe ?"],
    ["Les frais illégaux dans les écoles publiques","Des parents doivent payer des frais non prévus par la loi pour inscrire leurs enfants ou obtenir des documents.","Comment supprimer les frais illégaux et rendre la gratuité réelle ?"],
    ["Les fraudes et les fuites aux examens","Les fuites de sujets et la vente de diplômes dévalorisent les titres et découragent les élèves méritants.","Comment sécuriser les examens et garantir la valeur des diplômes ?"],
    ["L’adéquation entre formation et emploi","Des diplômés ne trouvent pas d’emploi pendant que des entreprises manquent de compétences.","Comment rapprocher les formations des besoins réels de l’économie ?"],
    ["La formation professionnelle et l’apprentissage","Les métiers techniques restent peu valorisés, alors qu’ils offrent de vrais débouchés.","Comment revaloriser et développer l’apprentissage et la formation aux métiers ?"],
    ["Les cantines scolaires","Un repas à l’école améliore la présence et la réussite des élèves, mais beaucoup d’écoles n’en proposent pas.","Comment généraliser les cantines scolaires en s’appuyant sur la production agricole locale ?"],
    ["La scolarisation et le maintien des filles à l’école","Mariages précoces, tâches domestiques et manque de toilettes poussent de nombreuses filles à quitter l’école.","Quelles mesures garderaient les filles à l’école jusqu’au bout de leur parcours ?"],
    ["Les langues africaines à l’école","Apprendre à lire dans une langue que l’enfant ne parle pas à la maison freine les apprentissages.","Quelle place donner aux langues africaines dans l’enseignement ?"],
    ["L’état des bâtiments scolaires","Des écoles fonctionnent sans eau, sans toilettes, sans électricité, parfois sous des abris provisoires.","Quelles normes minimales garantir à chaque école, et comment les financer ?"],
    ["La recherche et l’enseignement supérieur","Les universités manquent de moyens, et la recherche africaine reste peu financée et peu valorisée.","Comment financer la recherche et la mettre au service des problèmes du continent ?"],
    ["L’emploi des jeunes","Chaque année, des millions de jeunes arrivent sur le marché du travail, avec peu d’emplois formels disponibles.","Quelles politiques concrètes créeraient des emplois pour les jeunes, en ville comme à la campagne ?"],
    ["Les écoles privées non agréées","Des écoles ouvrent sans autorisation, sans enseignants qualifiés, et délivrent des certificats sans valeur.","Comment contrôler les écoles privées et protéger les familles ?"],
    ["Le harcèlement sexuel dans les écoles et les universités","Des élèves et étudiantes subissent des pressions sexuelles en échange de notes ou de passages.","Comment prévenir, signaler et sanctionner le harcèlement sexuel dans l’enseignement ?"],
    ["Les années universitaires perturbées","Grèves répétées et retards de calendrier allongent les études et découragent les étudiants.","Comment garantir des calendriers universitaires stables ?"],
    ["Les manuels scolaires","Les manuels gratuits manquent ou sont revendus, et beaucoup d’élèves étudient sans livre.","Comment fournir et suivre la distribution des manuels scolaires ?"],
    ["Les enfants mendiants et les enfants des rues","Des enfants confiés à des maîtres ou livrés à eux-mêmes mendient dans les rues au lieu d’aller à l’école.","Comment protéger ces enfants et leur garantir une éducation ?"],
    ["L’accès à Internet pour apprendre","Le coût et la faible couverture d’Internet privent beaucoup d’élèves et d’étudiants des ressources numériques.","Comment connecter les écoles et rendre Internet abordable pour les élèves ?"],
    ["La fuite des cerveaux","Médecins, ingénieurs, chercheurs et diplômés quittent le continent faute de débouchés, de salaires décents ou de conditions de travail, et l’Afrique perd l’investissement consacré à leur formation.","Comment retenir les talents formés en Afrique et rendre le retour attractif pour ceux qui sont partis ?"]
  ],
  administration: [
    ["La répartition des agents publics","Les agents se concentrent dans les capitales, tandis que les services en région manquent de personnel.","Comment mieux répartir les agents publics selon les besoins réels des territoires ?"],
    ["Les promotions à l’ancienneté plutôt qu’au mérite","L’avancement dépend souvent de l’ancienneté ou des relations, pas des résultats.","Comment évaluer les agents publics et récompenser ceux qui servent bien les usagers ?"],
    ["Les objectifs et les résultats des administrations","Les services publics ont rarement des objectifs mesurables et rendent peu compte de leurs résultats.","Faut-il fixer à chaque administration des objectifs chiffrés et publier ses résultats chaque année ?"],
    ["La formation continue des agents","Beaucoup d’agents n’ont reçu aucune formation depuis leur recrutement, alors que les outils et les règles changent.","Comment organiser la formation continue des agents publics ?"],
    ["Les moyens de travail des agents","Sans ordinateur, électricité, Internet ni fournitures, les agents ne peuvent pas traiter les dossiers à temps.","Quels moyens minimaux garantir à chaque service pour qu’il fonctionne ?"],
    ["La ponctualité et la présence au poste","Arrivées tardives, départs anticipés et absences non justifiées réduisent le temps de service rendu aux usagers.","Comment faire respecter les horaires de travail dans l’administration ?"],
    ["Les doublons entre administrations","Plusieurs ministères ou agences se partagent les mêmes missions, ce qui coûte cher et dilue les responsabilités.","Quelles structures fusionner ou supprimer pour une administration plus simple et plus efficace ?"],
    ["Les procédures et les textes dépassés","Des procédures reposent sur des textes anciens, contradictoires ou jamais appliqués.","Comment simplifier régulièrement les procédures et abroger les textes inutiles ?"],
    ["La coordination entre ministères","Des projets restent bloqués parce que les ministères concernés ne se coordonnent pas.","Comment améliorer la coordination entre administrations sur les dossiers communs ?"],
    ["Les nominations politiques dans l’administration","Lorsque les postes de direction changent à chaque changement politique, la continuité du service est compromise.","Comment garantir une administration professionnelle, stable et neutre ?"],
    ["Les dossiers perdus et l’archivage","Des dossiers disparaissent, obligeant les usagers à tout recommencer.","Comment organiser l’archivage, papier et numérique, des dossiers administratifs ?"],
    ["Les délais de traitement des dossiers","Un document ou une autorisation peut prendre des semaines, voire des mois, sans que l’usager sache pourquoi.","Faut-il fixer et afficher un délai maximal pour chaque démarche administrative ?"],
    ["Le silence de l’administration","Des demandes restent sans réponse indéfiniment, ce qui bloque projets, investissements et carrières.","Faut-il qu’un silence prolongé de l’administration vaille accord pour certaines démarches ?"],
    ["Les circuits de signature trop longs","Un même dossier doit parfois recueillir de nombreuses signatures et visas avant d’aboutir.","Comment réduire le nombre d’étapes et de signatures pour chaque démarche ?"],
    ["L’absence des responsables qui doivent signer","Des dossiers attendent parce que le seul agent habilité à signer est absent ou en mission.","Comment organiser la délégation de signature pour que le service continue ?"],
    ["Les files d’attente","Des usagers perdent des journées entières à attendre devant les guichets, parfois pour revenir le lendemain.","Comment réduire l’attente (prise de rendez-vous, guichets supplémentaires, horaires élargis) ?"],
    ["Le suivi de son dossier","L’usager ne peut pas savoir où en est sa demande sans se déplacer ou « relancer » un agent.","Comment permettre à chacun de suivre l’avancement de son dossier, par SMS ou en ligne ?"],
    ["Les réclamations des usagers","Il est rare de pouvoir se plaindre d’un service lent ou d’un mauvais accueil, et d’obtenir une réponse.","Comment mettre en place un service de réclamation efficace, avec obligation de réponse ?"],
    ["L’évaluation des services publics par les usagers","Les administrations sont rarement évaluées sur leur rapidité et leur qualité de service.","Comment publier des indicateurs de délai et de satisfaction pour chaque service public ?"],
    ["La lenteur des procédures judiciaires","Des affaires simples durent des années, ce qui décourage les justiciables et les investisseurs.","Comment accélérer le traitement des affaires sans sacrifier les droits de la défense ?"],
    ["La détention préventive prolongée","De nombreuses personnes attendent leur jugement en prison pendant des durées excessives.","Comment réduire la détention préventive et désengorger les prisons ?"],
    ["L’accès au droit pour les plus modestes","Les frais d’avocat et la complexité des procédures éloignent les pauvres de la justice.","Comment développer l’aide juridique et l’information sur les droits ?"],
    ["Les conflits fonciers","L’insécurité foncière provoque des litiges nombreux, parfois violents, et freine l’investissement.","Comment sécuriser les droits fonciers, y compris coutumiers, et prévenir les conflits ?"],
    ["Les conflits entre agriculteurs et éleveurs","La concurrence pour la terre et l’eau entraîne des affrontements meurtriers dans plusieurs régions.","Quels mécanismes locaux de prévention et de médiation faut-il soutenir ?"],
    ["L’accueil des usagers dans les administrations","Files d’attente, informations contradictoires et mauvais accueil découragent les citoyens.","Comment améliorer l’accueil et l’information des usagers dans les services publics ?"],
    ["La sécurité de proximité","Le sentiment d’insécurité dans les quartiers pèse sur la vie quotidienne et sur l’activité économique.","Comment construire une sécurité de proximité associant police, élus et habitants ?"],
    ["L’exécution des décisions de justice","Des jugements gagnés restent sans effet, faute d’exécution.","Comment garantir que les décisions de justice soient effectivement appliquées ?"],
    ["Les conditions de détention","Prisons surpeuplées, manque de nourriture et de soins portent atteinte à la dignité des détenus.","Quelles mesures prioritaires pour améliorer les conditions de détention ?"],
    ["Les jugements supplétifs d’acte de naissance","Des adultes doivent engager une procédure longue et coûteuse pour obtenir un acte de naissance.","Comment simplifier l’établissement tardif des actes d’état civil ?"],
    ["La justice populaire","Faute de confiance dans la police et la justice, des suspects sont lynchés par la foule.","Comment restaurer la confiance dans la justice et prévenir la justice populaire ?"],
    ["L’éloignement des tribunaux","Dans les zones rurales, le tribunal le plus proche peut être à des heures de route.","Comment rapprocher la justice des citoyens (audiences foraines, justice de proximité) ?"]
  ],
  numerique: [
    ["La dématérialisation des démarches administratives","Les démarches en ligne évitent les déplacements et réduisent les occasions de corruption, mais restent peu répandues.","Quels services publics mettre en ligne en priorité, et comment les rendre simples à utiliser ?"],
    ["L’identité numérique","Sans identité fiable et vérifiable en ligne, il est difficile d’accéder aux services publics, bancaires et sociaux.","Comment mettre en place une identité numérique sûre, inclusive et respectueuse de la vie privée ?"],
    ["La numérisation de l’état civil et du cadastre","Des registres papier se perdent, se falsifient ou brûlent, et les recherches prennent des semaines.","Comment numériser et sécuriser les registres d’état civil et les registres fonciers ?"],
    ["Le guichet unique numérique","Les usagers doivent fournir plusieurs fois les mêmes pièces à des administrations qui ne communiquent pas entre elles.","Comment faire partager les informations entre administrations pour ne demander chaque pièce qu’une seule fois ?"],
    ["Le paiement numérique des impôts, taxes et amendes","Le paiement en espèces favorise les pertes et les détournements de recettes publiques.","Comment généraliser le paiement électronique des impôts, taxes, amendes et frais administratifs, avec reçu automatique ?"],
    ["Le versement numérique des salaires et des aides","Les paiements en espèces des salaires, bourses et aides sociales exposent aux prélèvements et aux bénéficiaires fictifs.","Comment verser salaires et aides directement sur un compte ou un portefeuille mobile ?"],
    ["L’interopérabilité du paiement mobile","Envoyer de l’argent d’un opérateur à un autre, ou d’un pays à l’autre, reste coûteux ou impossible.","Comment rendre les portefeuilles mobiles compatibles entre opérateurs, entre banques et entre pays africains ?"],
    ["La fiscalité du paiement mobile","Les taxes sur les transactions par téléphone peuvent freiner l’inclusion financière des plus modestes.","Comment taxer équitablement le paiement mobile sans décourager son usage ?"],
    ["Les fraudes et escroqueries au paiement mobile","Arnaques par SMS, faux agents et vols de comptes font perdre de l’argent aux usagers les moins familiers du numérique.","Comment protéger les usagers contre les fraudes et garantir le remboursement des victimes ?"],
    ["L’acceptation des paiements numériques par les commerçants","Beaucoup de commerces, de transports et de services publics n’acceptent encore que les espèces.","Comment encourager les commerçants et les services publics à accepter les paiements numériques ?"],
    ["Le coût d’Internet","Le prix des données mobiles reste élevé par rapport aux revenus, ce qui freine l’économie numérique.","Comment faire baisser le coût d’Internet pour les citoyens et les entreprises ?"],
    ["La couverture réseau en zone rurale","Des villages entiers n’ont pas de réseau mobile fiable, ce qui les exclut des services numériques.","Comment étendre la couverture mobile et Internet aux zones rurales ?"],
    ["L’inclusion numérique","Personnes âgées, personnes peu alphabétisées et ruraux risquent d’être exclus quand les services passent au numérique.","Comment garder un accompagnement humain et des services accessibles à tous, y compris en langues locales ?"],
    ["La protection des données personnelles","La numérisation multiplie les données collectées sur les citoyens, sans toujours de règles claires de protection.","Quelles garanties pour protéger les données personnelles des citoyens ?"],
    ["La cybersécurité des services publics","Des administrations et des entreprises subissent des cyberattaques qui paralysent des services essentiels.","Comment protéger les systèmes informatiques publics et former les agents ?"],
    ["Le commerce en ligne et la livraison","Vendre en ligne reste difficile faute d’adresses, de livraison fiable et de confiance dans les paiements.","Comment développer un commerce en ligne fiable entre Africains, y compris entre pays ?"]
  ],
  economie: [
    ["L’économie informelle","La majorité des actifs travaillent dans l’informel, sans protection sociale ni accès au crédit.","Comment accompagner l’informel vers plus de protection et de reconnaissance, sans le pénaliser ?"],
    ["L’accès au crédit des PME","Les petites entreprises ont du mal à obtenir des prêts, faute de garanties et en raison de taux élevés.","Quelles solutions de financement adaptées aux PME et aux jeunes entrepreneurs faut-il développer ?"],
    ["La place des entreprises locales dans les marchés publics","Les grands marchés publics échappent souvent aux entreprises nationales et locales.","Comment favoriser les entreprises locales dans la commande publique, tout en garantissant la qualité ?"],
    ["La transformation locale des matières premières","Le continent exporte surtout des produits bruts et importe des produits transformés.","Comment encourager la transformation sur place des produits agricoles et miniers ?"],
    ["La création d’entreprise","Démarches longues, coûts multiples et interlocuteurs nombreux découragent les créateurs d’entreprise.","Comment rendre la création et la gestion d’une entreprise simple, rapide et peu coûteuse ?"],
    ["Le contenu local dans les grands projets","Les grands projets d’infrastructure ou d’extraction emploient parfois peu de main-d’œuvre et de sous-traitants locaux.","Quelles règles de contenu local imposer, et comment en contrôler le respect ?"],
    ["La vie chère","Les prix des produits de base augmentent plus vite que les revenus, notamment à cause de la spéculation et des intermédiaires.","Quelles mesures contre la vie chère, sans décourager la production locale ?"],
    ["Le harcèlement des vendeurs ambulants","Les vendeurs de rue sont chassés ou rançonnés, sans espace prévu pour exercer.","Comment organiser le commerce de rue plutôt que de le réprimer ?"],
    ["Les produits contrefaits et de mauvaise qualité","Des produits importés de mauvaise qualité ou contrefaits concurrencent les producteurs locaux et mettent les consommateurs en danger.","Comment contrôler la qualité des produits importés et protéger les consommateurs ?"],
    ["L’accès des femmes au crédit et à la propriété","Les femmes entrepreneures accèdent plus difficilement au crédit, faute de garanties à leur nom.","Comment faciliter l’accès des femmes au financement et aux actifs ?"]
  ],
  circulation: [
    ["Les visas entre pays africains","Dans beaucoup de pays, un Africain doit encore obtenir un visa coûteux, long à délivrer, parfois uniquement dans une ambassade lointaine, pour se rendre dans un pays voisin.","Quels pays devraient supprimer les visas pour les Africains en priorité, et comment généraliser le visa à l’arrivée ou le visa électronique ?"],
    ["Le passeport africain et les documents de voyage","Le passeport africain reste peu délivré, et les cartes d’identité nationales ne suffisent pas encore pour voyager dans la plupart des régions.","Comment rendre le passeport africain accessible et faire accepter les cartes d’identité comme document de voyage ?"],
    ["Les délais et les paiements informels aux postes-frontières","Voyageurs et commerçants, notamment les femmes du petit commerce transfrontalier, subissent des attentes longues, des paiements informels et des retenues de marchandises.","Comment rendre le passage des frontières rapide, prévisible et sans paiement informel ?"],
    ["Les horaires et l’organisation des postes-frontières","Postes fermés la nuit ou le week-end, contrôles répétés de chaque côté de la frontière, guichets qui ne communiquent pas entre eux : tout cela allonge les trajets.","Comment généraliser les postes-frontières à contrôle unique, ouverts sur des horaires étendus ?"],
    ["La multiplicité des documents pour les marchandises","Un même chargement peut exiger de nombreux documents, visés par plusieurs administrations, souvent sur papier.","Comment réduire et dématérialiser les documents exigés pour faire passer des marchandises d’un pays africain à l’autre ?"],
    ["Les règles d’origine de la ZLECAf","Beaucoup de PME ignorent comment prouver que leurs produits sont africains et ne profitent donc pas des réductions de droits.","Comment rendre les règles d’origine et le certificat d’origine simples et accessibles aux petites entreprises ?"],
    ["Les normes et les certifications non reconnues entre pays","Un produit certifié dans un pays doit souvent être à nouveau testé et certifié dans le pays voisin.","Comment avancer vers la reconnaissance mutuelle des normes, des analyses et des certificats sanitaires ?"],
    ["Le transit des marchandises","Escortes douanières, cautions, scellés et contrôles répétés renchérissent les marchandises qui traversent plusieurs pays.","Comment simplifier le transit, par exemple avec une caution unique et un suivi électronique des camions ?"],
    ["Les coûts et les délais dans les ports","Les délais de dédouanement et les frais portuaires pèsent sur le prix des produits, surtout pour les pays sans accès à la mer.","Quelles réformes portuaires réduiraient les délais et les coûts pour les importateurs et les pays enclavés ?"],
    ["Les interdictions soudaines d’exporter et les fermetures de frontières","Des décisions prises du jour au lendemain bloquent des camions, ruinent des commerçants et perturbent l’approvisionnement des pays voisins.","Comment encadrer ces décisions pour qu’elles soient concertées, annoncées à l’avance et limitées dans le temps ?"],
    ["La circulation des véhicules et l’assurance","Faire circuler un véhicule d’un pays à l’autre suppose des assurances, des autorisations et des permis pas toujours reconnus.","Comment simplifier l’assurance automobile régionale et la reconnaissance des permis de conduire ?"],
    ["Le coût et la rareté des liaisons aériennes entre pays africains","Il faut parfois passer par un autre continent pour relier deux capitales africaines, à des prix élevés.","Comment ouvrir le ciel africain et multiplier les liaisons directes à des prix abordables ?"],
    ["Les liaisons routières et ferroviaires entre pays","Les tronçons manquants, les routes dégradées aux frontières et l’absence de trains entre pays freinent les échanges.","Quels corridors routiers et ferroviaires relier en priorité ?"],
    ["Les paiements entre pays africains","Payer un fournisseur dans un pays voisin passe souvent par des devises étrangères et des intermédiaires coûteux.","Comment faciliter les paiements directs en monnaies africaines entre pays ?"],
    ["Le coût des transferts d’argent","Les frais d’envoi d’argent vers l’Afrique et entre pays africains restent parmi les plus élevés au monde.","Comment réduire le coût des transferts de la diaspora et des paiements entre pays africains ?"],
    ["Les frais de téléphone et de données à l’étranger","Les frais d’itinérance découragent les échanges et compliquent la vie des voyageurs et des commerçants.","Faut-il supprimer l’itinérance entre pays africains, comme certaines régions l’ont déjà fait ?"],
    ["Le droit de séjour, de travail et d’établissement","Un Africain qui veut travailler ou ouvrir une entreprise dans un autre pays africain se heurte souvent à des autorisations difficiles à obtenir.","Comment faciliter le séjour, le travail et l’établissement des Africains dans un autre pays du continent ?"],
    ["Le signalement des barrières non tarifaires","Les commerçants ne savent pas toujours où signaler un obstacle, et les signalements restent souvent sans suite.","Comment rendre les signalements simples, publics et suivis de réponses ?"],
    ["Les restrictions de change aux frontières","Les voyageurs et commerçants doivent déclarer ou changer leurs devises à des conditions défavorables.","Comment faciliter le change et le transport de devises entre pays africains ?"],
    ["Les produits vivriers bloqués aux frontières","Céréales, fruits et bétail sont retenus à la frontière pour des contrôles sanitaires ou des taxes imprévues.","Comment fluidifier le commerce des produits alimentaires entre pays voisins ?"],
    ["Les franchises de bagages des voyageurs","Les biens personnels transportés par les voyageurs sont parfois taxés ou retenus de façon arbitraire.","Quelles franchises claires et affichées pour les biens des voyageurs ?"],
    ["Le fret ferroviaire entre pays","Les écartements de rails différents et l’absence de lignes communes empêchent le transport par train d’un pays à l’autre.","Comment développer le fret ferroviaire entre pays africains ?"],
    ["La reconnaissance des cartes grises et des plaques","Les véhicules immatriculés dans un pays voisin sont souvent soumis à des démarches et contrôles supplémentaires.","Comment simplifier la circulation des véhicules immatriculés dans un autre pays africain ?"]
  ],
  tourisme: [
    ["Les visas et les formalités pour les touristes","Des démarches longues et coûteuses découragent les visiteurs, y compris les Africains et les afrodescendants.","Quelles facilités d’entrée proposer aux touristes, en particulier africains et afrodescendants ?"],
    ["Le tourisme des Africains en Afrique","Les destinations africaines sont surtout promues auprès des visiteurs d’autres continents, peu auprès des Africains eux-mêmes.","Comment développer le tourisme interne et entre pays africains ?"],
    ["Le tourisme de mémoire et des racines","Lieux de la traite, sites historiques et villages d’origine attirent les afrodescendants, mais sont souvent peu aménagés et mal présentés.","Comment valoriser les lieux de mémoire et organiser des parcours de racines respectueux et de qualité ?"],
    ["L’entretien et la mise en valeur des sites touristiques","Des sites naturels et historiques remarquables se dégradent faute d’entretien, de signalisation et d’accès.","Comment financer l’entretien des sites et améliorer leur accès ?"],
    ["La qualité de l’accueil et des services","Accueil inégal, prestations irrégulières et manque de personnel formé nuisent à l’image des destinations.","Comment former les professionnels du tourisme et garantir un niveau de service fiable ?"],
    ["Les prix « spécial étrangers » et le harcèlement des visiteurs","Des visiteurs se voient appliquer des prix gonflés ou sont harcelés par des rabatteurs.","Comment protéger les visiteurs et rendre les prix transparents ?"],
    ["La sécurité et l’image des destinations","L’insécurité réelle ou supposée dans certaines régions éloigne les visiteurs de pays entiers.","Comment améliorer la sécurité des visiteurs et donner une image juste des destinations ?"],
    ["Le paiement des touristes","Cartes bancaires refusées, distributeurs rares et paiements mobiles réservés aux résidents compliquent le séjour.","Comment permettre aux visiteurs de payer facilement pendant leur séjour ?"],
    ["Les taxes sur les billets et les nuitées","Les taxes élevées sur les billets d’avion et l’hébergement renchérissent les séjours en Afrique.","Comment fixer des taxes touristiques qui financent le secteur sans faire fuir les visiteurs ?"],
    ["Le tourisme communautaire","Les revenus du tourisme profitent souvent peu aux communautés qui vivent autour des sites.","Comment faire en sorte que les communautés locales tirent un revenu juste du tourisme ?"],
    ["Les données sur le tourisme","Le nombre de visiteurs, leurs dépenses et leurs attentes sont mal connus.","Quelles données collecter pour mieux piloter le développement touristique ?"],
    ["Les hébergements sans normes","Faute de classement et de contrôle, la qualité des hébergements varie fortement et rassure peu les visiteurs.","Comment mettre en place un classement fiable des hébergements ?"],
    ["Les guides touristiques non formés","Des guides non formés ou non agréés donnent des informations fausses ou pratiquent des tarifs abusifs.","Comment former, agréer et identifier les guides touristiques ?"],
    ["Les déplacements des touristes sur place","Transports peu fiables, horaires inexistants et taxis sans compteur compliquent les visites.","Comment organiser des transports sûrs et lisibles pour les visiteurs ?"],
    ["L’exploitation des enfants liée au tourisme","Certains touristes exploitent des enfants, profitant de la pauvreté et de contrôles insuffisants.","Comment protéger les enfants contre toute exploitation liée au tourisme ?"],
    ["Les festivals et les événements culturels","Festivals et événements attirent des visiteurs, mais sont souvent mal annoncés et mal organisés.","Comment faire des événements culturels de vrais moteurs du tourisme ?"]
  ],
  agriculture: [
    ["Les pertes après récolte","Une part importante des récoltes se perd faute de stockage, de transformation et de transport adaptés.","Comment réduire les pertes après récolte, du champ jusqu’au marché ?"],
    ["Les intrants agricoles subventionnés","Engrais et semences subventionnés n’atteignent pas toujours les petits producteurs auxquels ils sont destinés.","Comment faire arriver les intrants subventionnés aux bons bénéficiaires, de façon traçable ?"],
    ["Le prix payé aux producteurs","Les producteurs reçoivent souvent une faible part du prix final, au profit des intermédiaires.","Comment améliorer le revenu des producteurs (coopératives, bourses, contrats) ?"],
    ["L’accès des femmes et des jeunes à la terre","Les femmes, qui produisent une grande partie de l’alimentation, accèdent difficilement à la propriété foncière.","Comment sécuriser l’accès des femmes et des jeunes à la terre agricole ?"],
    ["Les semences paysannes","Les variétés locales, adaptées au climat, risquent de disparaître au profit de semences importées.","Comment préserver, améliorer et diffuser les semences paysannes ?"],
    ["L’irrigation et la maîtrise de l’eau","L’agriculture dépend largement de la pluie, ce qui la rend vulnérable aux sécheresses.","Comment développer une irrigation adaptée aux petites exploitations ?"],
    ["La dépendance aux importations alimentaires","Riz, blé, huile et lait importés pèsent sur les budgets et exposent les pays aux chocs des prix mondiaux.","Comment produire et consommer davantage d’aliments locaux ?"],
    ["Le vol de bétail","Le vol de bétail ruine des éleveurs et alimente l’insécurité dans plusieurs régions.","Comment identifier le bétail et lutter contre les vols ?"],
    ["L’accaparement des terres agricoles","De grandes surfaces sont cédées à des investisseurs, parfois au détriment des communautés locales.","Quelles règles pour que les cessions de terres respectent les droits des communautés ?"],
    ["Les ravageurs et les maladies des cultures","Criquets, chenilles et maladies détruisent des récoltes entières, faute d’alerte et de traitement rapide.","Comment organiser la surveillance et la lutte contre les ravageurs ?"],
    ["L’assurance des récoltes","Une sécheresse ou une inondation peut ruiner un producteur en une saison.","Comment proposer une assurance agricole accessible aux petits producteurs ?"],
    ["Le conseil agricole","Les agents de conseil agricole sont trop peu nombreux pour accompagner les producteurs.","Comment renforcer le conseil agricole, y compris par le téléphone et la radio ?"]
  ],
  transport: [
    ["Les accidents de la route","Les accidents tuent et blessent chaque année un grand nombre de personnes, souvent jeunes.","Quelles mesures prioritaires réduiraient le nombre de morts sur les routes ?"],
    ["Le contrôle technique des véhicules","Des véhicules en mauvais état circulent avec des certificats obtenus sans contrôle réel.","Comment garantir un contrôle technique sérieux et sans complaisance ?"],
    ["Les transports urbains","Embouteillages et transports collectifs insuffisants font perdre des heures chaque jour aux citadins.","Comment organiser des transports urbains efficaces, sûrs et abordables ?"],
    ["Les motos-taxis","Indispensables dans beaucoup de villes, les motos-taxis sont aussi à l’origine de nombreux accidents.","Comment encadrer l’activité des motos-taxis tout en préservant les emplois qu’elle crée ?"],
    ["Les véhicules d’occasion importés","L’importation de véhicules très anciens aggrave la pollution et l’insécurité routière.","Faut-il limiter l’âge des véhicules importés, et comment accompagner une telle mesure ?"],
    ["La surcharge des véhicules de transport de passagers","Minibus et taxis-brousse surchargés circulent avec des passagers sur le toit ou entassés.","Comment faire respecter les capacités de transport sans pénaliser les usagers ?"],
    ["Les gares routières désorganisées","Gares routières sans organisation, ni horaires, ni sécurité, où rabatteurs et taxes informelles se multiplient.","Comment moderniser et organiser les gares routières ?"],
    ["La sécurité des piétons","Sans trottoirs ni passages protégés, les piétons sont les premières victimes de la route.","Comment aménager les villes pour protéger les piétons ?"],
    ["La fatigue des chauffeurs","Des chauffeurs conduisent de très longues heures sans repos, notamment sur les grands axes.","Comment encadrer les temps de conduite des transporteurs ?"]
  ],
  ressources: [
    ["La transparence des contrats miniers et pétroliers","Les conditions des contrats d’extraction sont souvent inconnues des citoyens et des communautés concernées.","Comment publier et rendre compréhensibles les contrats d’exploitation des ressources naturelles ?"],
    ["Le partage des revenus avec les communautés locales","Les zones d’extraction restent souvent pauvres, malgré les richesses tirées de leur sous-sol.","Comment garantir qu’une part des revenus profite réellement aux communautés riveraines ?"],
    ["L’orpaillage artisanal","L’orpaillage fait vivre de nombreuses familles mais entraîne pollution au mercure, accidents et travail des enfants.","Comment encadrer l’orpaillage pour le rendre plus sûr et moins polluant ?"],
    ["La pêche illégale","Des flottes étrangères pêchent illégalement dans les eaux africaines, au détriment des pêcheurs artisanaux.","Comment surveiller les eaux territoriales et protéger la pêche artisanale ?"],
    ["La protection de la faune et des aires protégées","Le braconnage et l’empiètement menacent la faune et les revenus du tourisme.","Comment associer les populations riveraines à la protection des aires protégées ?"],
    ["L’exploitation illégale du bois","Le bois est coupé et exporté illégalement, au détriment des forêts et des recettes publiques.","Comment tracer le bois et lutter contre l’exploitation illégale ?"],
    ["Le trafic d’espèces sauvages","Ivoire, écailles de pangolin et autres produits de la faune alimentent des trafics criminels.","Comment démanteler les réseaux de trafic d’espèces sauvages ?"],
    ["La traçabilité des minerais","Des minerais sortent du continent sans traçabilité, parfois en finançant des conflits.","Comment suivre les minerais de la mine jusqu’à l’exportation ?"]
  ],
  vie: [
    ["Les pensions de retraite trop faibles","Après une carrière entière, beaucoup de retraités touchent une pension qui ne couvre plus les besoins de base.","Comment garantir une pension de retraite qui permette de vivre dignement ?"],
    ["Les pensions payées en retard","Des retraités attendent des mois le versement de leur pension, ou le premier paiement après leur départ.","Comment garantir le versement régulier des pensions dès le départ à la retraite ?"],
    ["La gestion des caisses de retraite","Des caisses de retraite sont mal gérées, placent mal leurs fonds ou subissent des détournements.","Comment rendre la gestion des caisses de retraite transparente et contrôlée par les cotisants ?"],
    ["Les démarches imposées aux retraités","Des retraités âgés doivent se déplacer loin et faire la queue pour prouver qu’ils sont en vie ou toucher leur pension.","Comment simplifier le contrôle et le paiement des pensions (paiement mobile, contrôle à domicile) ?"],
    ["L’absence de retraite pour les travailleurs de l’informel","Commerçants, artisans, agriculteurs et domestiques arrivent à la vieillesse sans aucune pension.","Quel système de retraite accessible proposer aux travailleurs de l’économie informelle ?"],
    ["Les retraités contraints de continuer à travailler","Faute de pension suffisante, de nombreuses personnes âgées continuent à travailler dans des conditions pénibles.","Comment protéger les personnes âgées qui n’ont pas d’autre choix que de travailler ?"],
    ["La prise en charge des personnes âgées","Avec l’urbanisation et l’éloignement des enfants, la solidarité familiale ne suffit plus à prendre soin des aînés.","Comment soutenir les familles et organiser l’accompagnement des personnes âgées dépendantes ?"],
    ["La dégradation du pouvoir d’achat","Salaires et pensions ne suivent pas la hausse des prix de l’alimentation, du transport et du logement.","Comment protéger le pouvoir d’achat des ménages modestes et des classes moyennes ?"],
    ["Le coût du logement et les cautions exigées","Les loyers augmentent fortement, et les propriétaires exigent souvent plusieurs mois d’avance.","Comment encadrer les loyers et les avances exigées, et développer le logement abordable ?"],
    ["La location sans contrat","Beaucoup de locataires n’ont aucun contrat et peuvent être expulsés du jour au lendemain.","Comment protéger locataires et propriétaires par des contrats simples et des recours rapides ?"],
    ["Les quartiers précaires","Une grande partie des citadins vit dans des quartiers sans eau, sans assainissement ni titre foncier.","Comment améliorer les quartiers précaires sans en chasser les habitants ?"],
    ["L’insécurité alimentaire des ménages","Dans les villes comme dans les campagnes, des familles réduisent le nombre ou la qualité de leurs repas.","Quelles mesures pour que chaque ménage puisse se nourrir correctement toute l’année ?"],
    ["Les filets sociaux pour les plus pauvres","Les aides aux ménages pauvres sont rares, irrégulières et parfois mal ciblées.","Comment verser des aides régulières, bien ciblées et sans détournement aux ménages les plus pauvres ?"],
    ["La perte d’emploi sans protection","Un licenciement ou une faillite laisse le plus souvent les travailleurs sans aucun revenu.","Quelle protection minimale prévoir pour ceux qui perdent leur emploi ?"],
    ["L’isolement des personnes âgées","Des personnes âgées vivent seules, sans visite ni aide, surtout en ville.","Comment rompre l’isolement des aînés avec les quartiers, les associations et les jeunes ?"]
  ],
  citoyennete: [
    ["La redevabilité des élus","Les citoyens disposent de peu de moyens pour suivre les engagements et l’action de leurs élus.","Comment permettre aux citoyens de suivre et d’évaluer le travail de leurs élus ?"],
    ["L’accès à l’information publique","Obtenir un document administratif ou une donnée publique reste difficile dans de nombreux pays.","Quelles informations publiques devraient être accessibles à tous, et comment ?"],
    ["La désinformation","Les fausses informations circulent vite sur les réseaux sociaux et alimentent les tensions.","Comment lutter contre la désinformation tout en protégeant la liberté d’expression ?"],
    ["Le civisme au quotidien","Respect de l’espace public, paiement des impôts, propreté : la réussite des politiques publiques dépend aussi des comportements de chacun.","Comment encourager le civisme et valoriser les bons comportements ?"],
    ["La participation des femmes à la décision publique","Les femmes restent sous-représentées dans les instances de décision, malgré leur rôle central dans l’économie et la société.","Quelles mesures renforceraient la place des femmes dans la décision publique ?"],
    ["Les valeurs africaines au service du développement","Solidarité, bien commun, respect de la nature et responsabilité entre générations sont peu mobilisés dans l’action publique.","Quelles valeurs africaines mettre au cœur des politiques publiques, et comment les traduire en pratiques ?"],
    ["La transmission des savoirs des anciens","Des savoirs utiles (agriculture, médiation, médecine, construction) se perdent faute d’être transmis aux jeunes.","Comment organiser la transmission des savoirs entre générations, avec le consentement des communautés ?"],
    ["Les consultations citoyennes","Les grandes décisions sont souvent prises sans que les citoyens soient consultés.","Comment organiser des consultations citoyennes utiles, dont les résultats soient réellement pris en compte ?"],
    ["L’inclusion des personnes handicapées","Bâtiments, transports et emplois restent largement inaccessibles aux personnes handicapées.","Quelles mesures concrètes pour l’accessibilité et l’inclusion des personnes handicapées ?"],
    ["Le tribalisme dans la vie publique","Les recrutements ou les nominations fondés sur l’appartenance ethnique minent la confiance et le mérite.","Comment garantir l’égalité de traitement dans l’accès aux emplois et aux services publics ?"],
    ["Les discours de haine en ligne","Les réseaux sociaux propagent des messages de haine entre communautés ou entre pays africains.","Comment combattre les discours de haine en ligne tout en respectant la liberté d’expression ?"],
    ["Le travail des enfants","Des enfants travaillent dans les mines, les champs ou comme domestiques au lieu d’aller à l’école.","Comment protéger les enfants du travail dangereux et les maintenir à l’école ?"],
    ["Les mariages précoces","Des filles sont mariées avant leur majorité, ce qui interrompt leur scolarité et menace leur santé.","Comment prévenir les mariages précoces avec les familles et les communautés ?"],
    ["La sécurité des journalistes","Des journalistes subissent pressions, arrestations ou violences en raison de leur travail.","Comment protéger les journalistes et garantir l’accès à une information libre ?"]
  ],
  diasporas: [
    ["L’information avant le retour","Ceux qui veulent revenir trouvent des informations dispersées, parfois contradictoires, sur les démarches, les coûts et les opportunités.","Faut-il un guichet unique, physique et en ligne, pour préparer son retour ?"],
    ["L’accès à la nationalité pour les afrodescendants","Les afrodescendants peinent à prouver leur ascendance africaine et les voies d’accès à la nationalité restent rares.","Quelles voies d’accès à la nationalité ou à un statut spécial proposer aux afrodescendants ?"],
    ["La double nationalité","Dans certains pays, prendre une autre nationalité fait perdre la nationalité d’origine.","Faut-il reconnaître partout la double nationalité pour les membres de la diaspora ?"],
    ["Les titres de séjour de longue durée","Les visas courts obligent les personnes qui s’installent à des renouvellements fréquents et coûteux.","Quels titres de séjour longue durée proposer aux diasporas et aux afrodescendants ?"],
    ["L’achat de terrain et la sécurité foncière","Les escroqueries foncières (terrain vendu plusieurs fois, faux titres) touchent souvent ceux qui achètent à distance.","Comment permettre de vérifier un terrain et sécuriser un achat foncier depuis l’étranger ?"],
    ["La sécurisation des investissements de la diaspora","Des membres de la diaspora perdent des fonds à cause d’intermédiaires ou de partenaires malhonnêtes.","Quels dispositifs de vérification et d’accompagnement protégeraient les investisseurs de la diaspora ?"],
    ["L’ouverture de comptes et le transfert de patrimoine","Ouvrir un compte, transférer des économies ou rapatrier un patrimoine reste compliqué pour les non-résidents.","Comment simplifier les démarches bancaires pour ceux qui reviennent ou investissent depuis l’étranger ?"],
    ["La retraite et la protection sociale","Les droits à la retraite acquis à l’étranger sont parfois difficiles à percevoir au pays.","Comment garantir la portabilité des retraites et de la protection sociale pour ceux qui reviennent ?"],
    ["La reconnaissance des diplômes et des qualifications","Les diplômes obtenus à l’étranger sont souvent difficiles à faire reconnaître, ce qui bloque l’accès à certains emplois.","Comment simplifier la reconnaissance des diplômes et de l’expérience acquise à l’étranger ?"],
    ["La scolarisation des enfants","Équivalences de niveaux, langue d’enseignement et places en école compliquent l’arrivée des familles.","Comment faciliter l’inscription et l’intégration scolaire des enfants qui arrivent ?"],
    ["L’accès aux soins à l’arrivée","Les nouveaux arrivants ne savent pas toujours comment s’assurer et où se soigner.","Quelle couverture santé proposer aux personnes qui s’installent ?"],
    ["Le déménagement et les effets personnels","Droits de douane sur les effets personnels, le matériel professionnel ou le véhicule découragent le retour.","Faut-il une franchise douanière pour le retour et l’installation, et à quelles conditions ?"],
    ["La création d’entreprise par les personnes qui reviennent","Les démarches, le financement et la connaissance du marché local manquent souvent à ceux qui créent une activité à leur retour.","Quel accompagnement proposer aux entrepreneurs de la diaspora et afrodescendants ?"],
    ["Le transfert de compétences","Des experts de la diaspora veulent contribuer, à distance ou sur place, sans savoir comment ni avec qui.","Comment mettre en relation les experts de la diaspora avec les besoins concrets des territoires ?"],
    ["L’intégration sociale et la pression familiale","Ceux qui reviennent peuvent être perçus comme des étrangers ou subir de fortes attentes financières de leur entourage.","Comment préparer et accompagner l’intégration sociale des personnes qui reviennent ?"],
    ["Le retour des étudiants formés à l’étranger","Beaucoup d’étudiants formés hors du continent ne reviennent pas, faute de débouchés ou d’informations.","Comment attirer les jeunes diplômés formés à l’étranger vers des emplois et des projets en Afrique ?"],
    ["La participation politique des diasporas","Voter ou être représenté depuis l’étranger reste difficile dans beaucoup de pays.","Comment associer les diasporas à la vie démocratique de leur pays d’origine ?"],
    ["La mesure du retour et de l’intégration africaine","On manque de données fiables sur le retour des diasporas, la mobilité et le commerce entre pays africains.","Quels indicateurs suivre, pays par pays, pour mesurer le retour des diasporas et les progrès de l’intégration africaine ?"],
    ["Les maisons construites à distance qui ne voient jamais le jour","Des membres de la diaspora envoient de l’argent pour construire, et découvrent à leur retour un chantier inachevé ou inexistant.","Comment sécuriser la construction à distance (contrats, suivi, vérification sur place) ?"],
    ["Les terres familiales et les successions","Les terrains familiaux en indivision ou les successions non réglées bloquent l’installation ou l’investissement.","Comment faciliter le règlement des successions et des terres familiales ?"],
    ["Le permis de conduire obtenu à l’étranger","Faire reconnaître ou échanger un permis obtenu à l’étranger est souvent long et compliqué.","Comment simplifier l’échange des permis de conduire pour ceux qui reviennent ?"],
    ["L’accès des binationaux aux emplois publics","Certains postes publics sont fermés aux binationaux, ce qui écarte des compétences de la diaspora.","Faut-il ouvrir davantage d’emplois publics aux binationaux, et lesquels ?"],
    ["Le rapatriement des corps","Le rapatriement d’un défunt vers son pays d’origine est très coûteux pour les familles.","Comment réduire le coût et simplifier les formalités du rapatriement des corps ?"],
    ["Transformer la fuite des cerveaux en circulation des compétences","Ceux qui sont partis peuvent contribuer sans forcément revenir : missions courtes, enseignement à distance, encadrement de projets.","Comment organiser la contribution à distance des talents de la diaspora au profit des territoires ?"]
  ],
};

// Domaine « Image et culture », ajouté le 25 décembre 2026. Textes proposés, à valider par AfricanS.
Object.assign(SUJETS_PAR_THEME, {
  image: [
    ['Le dénigrement de l’Afrique pour gagner des vues', 'Se moquer d’un pays ou de ses habitants attire des clics, et les clics rapportent. Celui qui montre autre chose est moins vu.', 'Comment faire pour que valoriser l’Afrique rapporte autant que la dénigrer ?'],
    ['Critiquer sans dénigrer', 'Dénoncer un problème est utile et doit rester libre. Humilier un peuple n’aide personne.', 'Comment distinguer la critique qui fait avancer du mépris qui rabaisse ?'],
    ['L’Afrique réduite à la misère et aux guerres', 'Beaucoup de reportages ne montrent que les crises, et le reste de la vie disparaît.', 'Comment donner autant de place à l’Afrique qui travaille, crée et réussit ?'],
    ['L’Afrique racontée par les autres', 'Une grande partie des images et des récits sur le continent est produite ailleurs.', 'Comment aider les Africains à raconter eux-mêmes leur continent ?'],
    ['L’Afrique présentée comme un seul pays', 'Cinquante-quatre pays et des centaines de peuples sont souvent confondus.', 'Comment faire connaître la diversité des pays africains ?'],
    ['Les images de pauvreté dans les appels aux dons', 'Certaines campagnes montrent des enfants et des malades sans respecter leur dignité.', 'Comment collecter des dons sans humilier ceux que l’on veut aider ?'],
    ['Les enfants filmés sans accord', 'Des vidéos d’enfants pauvres circulent pour faire de l’audience ou de la générosité spectacle.', 'Comment protéger les enfants des vidéos faites sur leur dos ?'],
    ['Les réussites que personne ne montre', 'Une invention, une école qui progresse ou une commune bien gérée font rarement la une.', 'Comment rendre une bonne nouvelle aussi visible qu’un scandale ?'],
    ['L’Afrique dans les manuels scolaires du monde', 'Beaucoup d’élèves découvrent l’Afrique par l’esclavage et la faim, rarement par ses savoirs et ses États.', 'Comment changer la place de l’Afrique dans les programmes scolaires ?'],
    ['Les Afrodescendants au cinéma et dans les séries', 'Les rôles proposés restent souvent les mêmes, et les histoires aussi.', 'Comment obtenir des rôles et des récits plus justes ?'],
    ['Le mépris de soi', 'On répète parfois sur soi-même les clichés inventés par d’autres : peau, langue, nom, village.', 'Comment redonner aux jeunes la fierté de ce qu’ils sont ?'],
    ['Les fausses vidéos sur l’Afrique', 'Des images anciennes, sorties de leur contexte ou fabriquées par ordinateur font le tour du monde.', 'Comment repérer et corriger vite les fausses images de nos pays ?'],
  ],
  ambassadeurs: [
    ['Des artistes et des influenceurs ambassadeurs de l’Afrique', 'Leur voix porte plus loin que beaucoup de discours officiels, chez les jeunes surtout.', 'Comment donner envie aux personnes suivies de devenir de vrais ambassadeurs ?'],
    ['Une charte des créateurs de contenu', 'Rien ne dit aujourd’hui ce qu’un créateur engagé pour l’Afrique promet à son public.', 'Que mettre dans une charte simple, que chacun signerait librement ?'],
    ['Récompenser les contenus qui valorisent l’Afrique', 'Les prix et les financements vont rarement à ceux qui expliquent, enseignent ou montrent le beau.', 'Quel prix, quel fonds ou quel label créer pour les créateurs qui élèvent ?'],
    ['La rémunération des créateurs africains', 'Une vue faite en Afrique rapporte souvent moins qu’une vue faite ailleurs. Certains cherchent alors le scandale.', 'Comment permettre aux créateurs africains de vivre d’un travail de qualité ?'],
    ['Les publicités cachées ou trompeuses', 'Un produit peut être vanté sans dire que la personne est payée pour cela.', 'Comment obliger à dire clairement « ceci est une publicité » ?'],
    ['Les paris et l’argent facile vantés aux jeunes', 'Des personnes connues prêtent leur image à des jeux d’argent et à des placements risqués.', 'Comment protéger les jeunes des promesses d’argent facile ?'],
    ['Les produits éclaircissants et la beauté noire', 'La peau claire est encore présentée comme un idéal, avec des produits parfois dangereux.', 'Comment faire des artistes les alliés de la beauté noire et de la santé ?'],
    ['Les insultes et les clashs entre célébrités', 'La dispute fait de l’audience, et les plus jeunes l’imitent.', 'Comment remettre le talent au centre plutôt que la querelle ?'],
    ['Les sportifs et les célébrités au service de leur pays', 'Beaucoup aident déjà, chacun de son côté et sans suite.', 'Comment réunir leurs efforts autour de quelques causes utiles ?'],
    ['La formation des créateurs de contenu', 'Vérifier un fait, respecter une personne, raconter une histoire : cela s’apprend.', 'Quelle formation courte proposer aux jeunes créateurs ?'],
    ['Les créateurs de la diaspora, un pont avec le continent', 'Ils parlent à deux publics et peuvent corriger les idées fausses des deux côtés.', 'Comment créer des projets communs entre créateurs du continent et des diasporas ?'],
  ],
  culture: [
    ['Les droits d’auteur des artistes', 'Des chansons, des photos et des films circulent sans que leurs auteurs soient payés.', 'Comment faire arriver les droits jusqu’aux artistes ?'],
    ['Le retour des œuvres et des objets africains', 'Une part importante du patrimoine africain se trouve dans des musées et des collections à l’étranger.', 'Comment organiser leur retour, leur accueil et leur accès au public ?'],
    ['Les films et les séries d’Afrique peu diffusés en Afrique', 'Il est parfois plus facile de voir une série étrangère que celle du pays voisin.', 'Comment faire circuler les films africains d’un pays à l’autre ?'],
    ['Les langues africaines dans les médias et sur Internet', 'Des millions de personnes trouvent peu de contenus dans leur langue.', 'Comment multiplier les contenus en langues africaines ?'],
    ['Les archives en danger', 'Des bandes, des photos et des films de famille ou de radio s’abîment et se perdent.', 'Comment sauver et partager ces archives avant qu’il ne soit trop tard ?'],
    ['La copie des pagnes et des motifs africains', 'Des motifs sont reproduits ailleurs sans nommer ni payer ceux qui les ont créés.', 'Comment protéger les motifs et faire vivre les tisserands ?'],
    ['L’artisanat d’art mal payé', 'L’artisan reçoit souvent une petite part du prix payé par l’acheteur final.', 'Comment assurer un prix juste et un nom sur chaque pièce ?'],
    ['Les salles de spectacle et de cinéma', 'Dans beaucoup de villes, les artistes n’ont pas de lieu où se produire.', 'Comment ouvrir des lieux de culture simples, vivants et entretenus ?'],
    ['Des musées pour les habitants', 'Beaucoup d’habitants ne sont jamais entrés dans le musée de leur ville.', 'Comment faire du musée un lieu pour les familles et les écoles ?'],
    ['La cuisine et la mode africaines dans le monde', 'Elles plaisent partout, mais peu de marques africaines en profitent.', 'Comment en faire des métiers et des marques reconnues ?'],
  ],
});
// La confiance trahie : ajoutés le 25 décembre 2026, à la demande d'AfricanS. Textes à valider.
SUJETS_PAR_THEME.diasporas.push(
  ['L’argent confié à un proche, puis perdu', 'On envoie de quoi ouvrir un commerce ou acheter une parcelle. L’argent sert à autre chose, et la famille se déchire.', 'Comment investir par l’intermédiaire d’un proche sans perdre ni l’argent ni le lien ?'],
  ['Investir en famille, avec un écrit', 'Demander un papier à un frère ou à un oncle est vécu comme une insulte. Sans écrit, chacun garde sa version.', 'Quel accord simple, d’une page, protège à la fois celui qui envoie et celui qui gère ?'],
  ['Les faux contacts et les intermédiaires', 'Un contact recommandé promet un marché, un terrain ou une autorisation, prend une avance et disparaît.', 'Comment vérifier un intermédiaire avant de lui verser le premier franc ?'],
  ['Un argent débloqué étape par étape', 'Tout est souvent payé d’avance. Après, il ne reste aucun moyen d’agir.', 'Comment bloquer l’argent et ne le verser que lorsque chaque étape est prouvée ?'],
  ['Suivre son projet à distance', 'Des photos anciennes ou prises ailleurs servent à faire croire que le projet avance.', 'Quelles preuves simples, datées et vérifiées par un tiers, demander chaque mois ?'],
  ['Porter plainte depuis l’étranger', 'Il faut être sur place, revenir plusieurs fois et payer un avocat. Beaucoup renoncent.', 'Comment ouvrir un recours rapide et à distance pour ceux qui ont été trompés ?'],
  ['Reconnaître une arnaque avant d’envoyer l’argent', 'Urgence, secret, prix trop beau : les mêmes signes reviennent, mais on les découvre après.', 'Comment faire connaître ces signes à ceux qui préparent leur premier investissement ?'],
  ['Le silence de ceux qui ont été trompés', 'Par honte ou pour ne pas accuser un parent, on se tait, et d’autres tombent dans le même piège.', 'Comment en parler et s’entraider sans humilier personne ?'],
);
// Nouveaux thèmes, ajoutés le 25 décembre 2026 à la demande d'AfricanS. Textes proposés, à valider.
Object.assign(SUJETS_PAR_THEME, {
  foncier: [
    ["Les faux titres et les faux vendeurs", "Un titre imité ou un vendeur qui n’est pas le propriétaire suffit pour perdre les économies d’une vie.", "Comment vérifier un titre et un vendeur en quelques minutes ?"],
    ["Un registre des terrains ouvert à tous", "Savoir à qui appartient une parcelle demande des semaines, et parfois un paiement.", "Comment ouvrir à chacun un registre à jour, simple à consulter ?"],
    ["Le prix et la durée d’un titre foncier", "La démarche est longue et chère. Beaucoup restent avec un simple papier signé.", "Comment donner un titre sûr, vite et à un prix juste ?"],
    ["Les terrains à usage commercial", "Boutiques, dépôts et ateliers s’installent sur des terrains au statut flou, puis perdent tout du jour au lendemain.", "Comment sécuriser l’emplacement d’un commerce avant d’y investir ?"],
    ["Le bornage et les limites entre voisins", "Des bornes déplacées ou absentes nourrissent des disputes pendant des années.", "Comment fixer des limites claires, connues de tous les voisins ?"],
    ["Les lotissements sans autorisation", "Des quartiers entiers sont vendus sans plan, sans route et sans eau.", "Comment arrêter un lotissement illégal avant la première vente ?"],
    ["Les constructions en zone inondable", "On vend et on bâtit là où l’eau revient chaque année.", "Comment rendre visibles les zones à risque avant l’achat ?"],
    ["Le terrain des veuves et des orphelins", "Après un décès, la belle-famille reprend parfois la maison et la terre.", "Comment protéger les droits de la veuve et des enfants dès les premiers jours ?"],
    ["Les terres coutumières et la loi", "Le chef, la famille et l’État reconnaissent chacun un propriétaire différent.", "Comment faire tenir ensemble la coutume et la loi écrite ?"],
    ["Les expropriations mal indemnisées", "Une route ou un projet passe, et la compensation arrive tard ou jamais.", "Comment garantir une indemnité juste, versée avant le départ ?"],
    ["Bâtir avec les matériaux du pays", "Le ciment importé coûte cher et garde la chaleur. La terre et le bois local sont mal vus.", "Comment rendre les matériaux locaux sûrs, beaux et recherchés ?"],
    ["Les courtiers et les démarcheurs", "N’importe qui peut se dire agent immobilier et prendre une commission.", "Quelle carte professionnelle et quel recours créer ?"],
  ],
  papiers: [
    ["Les erreurs sur les papiers", "Une lettre ou une date fausse bloque un dossier pendant des mois.", "Comment corriger une erreur simple en un seul passage ?"],
    ["Les faux documents", "Faux diplômes, faux actes et faux certificats font douter même des vrais.", "Comment vérifier un document en un instant, partout ?"],
    ["Les documents à renouveler sans cesse", "Un acte « de moins de trois mois » est exigé à chaque démarche, alors que rien n’a changé.", "Quels papiers pourrait-on ne demander qu’une seule fois ?"],
    ["Les pièces déjà connues de l’administration", "On apporte à un bureau le papier produit par le bureau d’à côté.", "Comment les services peuvent-ils se transmettre les pièces sans déranger l’usager ?"],
    ["Les registres brûlés, perdus ou illisibles", "Quand le registre disparaît, l’identité de milliers de personnes disparaît avec lui.", "Comment sauver et copier les registres anciens ?"],
    ["L’attente du passeport et de la carte d’identité", "Des mois d’attente font perdre une bourse, un emploi ou un voyage.", "Comment tenir un délai annoncé, le même pour tous ?"],
    ["Les rabatteurs devant les bureaux", "Des intermédiaires vendent des places, des formulaires et de fausses promesses.", "Comment rendre la démarche si claire qu’on n’ait plus besoin d’eux ?"],
    ["La légalisation et les traductions de documents", "Faire reconnaître un diplôme ou un acte dans un autre pays coûte cher et prend des semaines.", "Comment faire accepter un document africain dans toute l’Afrique ?"],
    ["Les personnes sans nationalité", "Des familles vivent depuis des générations dans un pays qui ne les reconnaît pas.", "Comment leur donner des papiers et des droits ?"],
    ["Les papiers après un décès", "Au moment du deuil, il faut courir d’un bureau à l’autre pour la pension, le compte et la maison.", "Comment tout régler en un seul rendez-vous ?"],
    ["Le duplicata après un vol ou un incendie", "Perdre ses papiers, c’est souvent repartir de zéro.", "Comment retrouver ses documents en quelques jours ?"],
  ],
  paix: [
    ["Prévenir les conflits entre communautés", "Une rumeur ou une dispute de terrain peut enflammer deux villages.", "Comment donner l’alerte et réunir les deux camps avant la violence ?"],
    ["Le recrutement des jeunes par les groupes armés", "Sans travail ni écoute, certains suivent ceux qui promettent un salaire et un rôle.", "Quelles autres voies proposer, assez tôt et assez concrètes ?"],
    ["Les enlèvements contre rançon", "Des routes et des villages entiers vivent dans la peur.", "Comment protéger les trajets et les familles visées ?"],
    ["Les familles déplacées", "Elles arrivent sans rien dans des villes déjà pleines.", "Comment accueillir dignement et préparer le retour ?"],
    ["Le pardon et la réconciliation", "Après la violence, les victimes et les auteurs vivent souvent côte à côte.", "Quels lieux et quels gestes pour dire la vérité et refaire confiance ?"],
    ["La circulation des armes légères", "Des armes venues d’anciens conflits passent d’un pays à l’autre.", "Comment les faire sortir des maisons et des marchés ?"],
    ["Les transitions et les changements de pouvoir", "Quand les règles changent en cours de route, la rue et l’armée prennent la place du débat.", "Comment garantir des règles stables et acceptées par tous ?"],
    ["La violence pendant les élections", "Des jeunes sont payés pour intimider, et des familles quittent leur quartier.", "Comment faire du vote un moment calme ?"],
    ["Les gangs et les bandes de quartier", "Des adolescents trouvent dans la bande ce qu’ils n’ont pas ailleurs.", "Comment leur rendre une place, un métier et un cadre ?"],
    ["La confiance entre l’armée et la population", "Dans les zones de crise, on craint parfois les deux camps.", "Comment écouter les plaintes et protéger ceux qui parlent ?"],
  ],
  femmes: [
    ["Les violences faites aux femmes", "Beaucoup de victimes se taisent, par peur ou faute d’un lieu sûr.", "Comment offrir partout un accueil, un soin et une protection ?"],
    ["Mourir en donnant la vie", "Trop de femmes accouchent loin d’une sage-femme ou arrivent trop tard.", "Comment amener chaque mère à temps auprès de soignants formés ?"],
    ["Les mutilations sexuelles féminines", "La pratique recule quand les familles et les anciens en parlent ensemble.", "Comment aider une communauté à arrêter d’elle-même ?"],
    ["Les règles et l’école", "Des filles manquent la classe chaque mois, faute de protections et de toilettes.", "Comment supprimer cette absence, école par école ?"],
    ["Les grossesses à l’école", "La jeune fille quitte souvent la classe. Le garçon, rarement.", "Comment prévenir, et garder les jeunes mères à l’école ?"],
    ["Le travail invisible à la maison", "Eau, bois, repas et enfants prennent des heures que personne ne compte.", "Comment alléger et partager ce travail ?"],
    ["La garde des petits enfants", "Sans crèche, des mères renoncent à un emploi ou emmènent leur bébé au marché.", "Quelles crèches simples, près des marchés et des ateliers ?"],
    ["Les petites employées de maison", "Des filles travaillent très jeunes, sans contrat, sans école et sans repos.", "Comment les protéger et les remettre en classe ?"],
    ["Le rôle des pères", "On attend beaucoup des mères et peu des pères.", "Comment encourager des pères présents, dès la naissance ?"],
    ["Le coût des mariages et des funérailles", "Des familles s’endettent pour des années afin de tenir leur rang.", "Comment honorer sans se ruiner ?"],
    ["Les enfants séparés de leurs parents", "Certains sont confiés à un proche ou placés, et personne ne suit leur sort.", "Comment veiller sur eux sans rompre la solidarité familiale ?"],
  ],
  travail: [
    ["Le premier emploi sans piston", "Beaucoup de postes ne sont jamais annoncés. On les obtient par une connaissance.", "Comment rendre les recrutements ouverts et vérifiables ?"],
    ["Les fausses offres d’emploi", "On fait payer un dossier, une visite ou un visa pour un poste qui n’existe pas.", "Comment signaler et bloquer ces offres ?"],
    ["Travailler sans contrat", "Sans écrit, pas de preuve, pas de congé, pas de recours.", "Quel contrat d’une page proposer aux petits employeurs ?"],
    ["Les salaires impayés dans le privé", "Des mois de travail restent dus, et l’employé n’ose pas partir.", "Comment obtenir son dû vite et sans avocat ?"],
    ["Les accidents du travail", "Chantiers, mines et ateliers manquent souvent de casques, de gants et de règles.", "Quels gestes et quel matériel rendre obligatoires en premier ?"],
    ["Les stages sans fin et sans salaire", "Le jeune enchaîne les stages et remplace un vrai poste.", "Comment limiter les stages et les rémunérer ?"],
    ["L’exploitation des travailleurs partis à l’étranger", "Passeport confisqué, salaire retenu : certains départs tournent au piège.", "Comment informer avant le départ et secourir sur place ?"],
    ["La traversée du désert et de la mer", "Des jeunes risquent leur vie parce qu’ils ne voient pas d’avenir chez eux.", "Que proposer, ici, d’assez solide pour qu’ils restent ou partent autrement ?"],
    ["Les métiers manuels mal considérés", "Maçon, soudeuse ou couturier gagnent parfois bien, mais les familles visent un bureau.", "Comment rendre ces métiers fiers et reconnus ?"],
    ["L’emploi des personnes handicapées", "Le diplôme est là, mais la porte reste fermée.", "Comment adapter les postes et changer le regard ?"],
  ],
  sciences: [
    ["Des inventions qui restent au laboratoire", "De bons prototypes ne deviennent jamais des produits.", "Comment relier chercheurs, artisans et entreprises ?"],
    ["Fabriquer nos médicaments et nos vaccins", "La plupart viennent d’ailleurs. En cas de crise, l’Afrique passe après.", "Comment produire à plusieurs pays et acheter en commun ?"],
    ["La médecine traditionnelle étudiée et protégée", "Des savoirs utiles côtoient des promesses dangereuses.", "Comment les tester, les reconnaître et protéger ceux qui les détiennent ?"],
    ["Le coût des brevets", "Protéger une invention coûte plus cher que la fabriquer.", "Comment protéger les petits inventeurs ?"],
    ["Des données africaines gardées en Afrique", "Nos données sont stockées et vendues ailleurs.", "Comment les héberger et en décider ici ?"],
    ["L’intelligence artificielle dans nos langues", "Les outils comprennent mal les langues et les réalités africaines.", "Comment créer des outils qui parlent comme nous ?"],
    ["Les filles dans les sciences", "Elles sont peu nombreuses dans les filières techniques, faute de modèles et d’appui.", "Comment leur ouvrir la voie dès l’école primaire ?"],
    ["Des écoles sans matériel scientifique", "On apprend la chimie au tableau, sans jamais toucher un tube.", "Quel petit laboratoire à bas prix pour chaque collège ?"],
    ["La maintenance des machines importées", "Une pièce manque, et l’appareil devient une étagère.", "Comment réparer, copier ou imprimer les pièces sur place ?"],
  ],
  unite: [
    ["Commercer entre voisins", "On achète au bout du monde ce que le pays d’à côté produit.", "Comment faire connaître et préférer le produit du voisin ?"],
    ["La dépendance à l’aide", "Des projets s’arrêtent le jour où le financement s’arrête.", "Comment financer nous-mêmes ce qui compte le plus ?"],
    ["Les accords signés sans débat", "Des contrats engagent un pays pour des dizaines d’années, sans que les citoyens les lisent.", "Comment les rendre publics avant la signature ?"],
    ["Les décisions africaines jamais appliquées", "Des textes communs sont adoptés, puis oubliés dans les tiroirs.", "Comment suivre, pays par pays, ce qui est tenu ?"],
    ["Le rejet des étrangers africains", "Des Africains sont insultés ou chassés dans d’autres pays africains.", "Comment apprendre à se connaître et à vivre ensemble ?"],
    ["Une voix commune dans le monde", "Chaque pays négocie seul face à plus grand que lui.", "Sur quels sujets parler d’une seule voix ?"],
    ["Apprendre l’histoire de toute l’Afrique", "On connaît mieux les rois d’Europe que ses propres empires.", "Quelle histoire commune enseigner dans toutes les écoles ?"],
  ],
});
// Des défis déjà présents rejoignent le thème où on les cherche.
for (const [theme, titres] of Object.entries({"foncier": ["Les ventes multiples de parcelles", "Les conflits fonciers", "Les déguerpissements sans relogement", "Le coût du logement et les cautions exigées", "La location sans contrat", "Les quartiers précaires"], "papiers": ["L’enregistrement des naissances et l’état civil", "Les jugements supplétifs d’acte de naissance", "Les dossiers perdus et l’archivage"], "travail": ["La perte d’emploi sans protection", "L’emploi des jeunes"]})) {
  for (const l of Object.values(SUJETS_PAR_THEME)) for (let i = l.length - 1; i >= 0; i--) if (l !== SUJETS_PAR_THEME[theme] && titres.includes(l[i][0])) SUJETS_PAR_THEME[theme].push(...l.splice(i, 1));
}
// La demande : terrains d'habitation ou de commerce vendus à plusieurs personnes. En tête du thème.
{
  const l = SUJETS_PAR_THEME.foncier, n = l.findIndex((s) => s[0] === 'Les ventes multiples de parcelles');
  l.splice(n, 1);
  l.unshift(['Les ventes multiples de parcelles', 'Un terrain d’habitation ou de commerce est vendu à deux, trois ou quatre personnes. Chacune a payé, chacune a un papier.', 'Comment rendre impossible la vente d’un terrain déjà vendu ?']);
}

// Ajouté par scripts/ideaforces-mentalites.mjs.
SUJETS_PAR_THEME.mentalites = [
  [
    "Valoriser les noms et les prénoms africains",
    "Un prénom africain est parfois jugé démodé, difficile ou peu sérieux. Certains le cachent à l’école ou sur un CV.",
    "Comment redonner aux familles l’envie de transmettre leurs noms et d’en raconter le sens ?"
  ],
  [
    "La langue du colonisateur comme preuve d’intelligence",
    "Bien parler français, anglais ou portugais passe pour du savoir. Se tromper fait rire, et des gens compétents se taisent.",
    "Comment juger une personne sur ce qu’elle sait, et non sur son accent ?"
  ],
  [
    "L’enfant puni pour avoir parlé sa langue",
    "Dans certaines écoles, parler sa langue maternelle vaut encore une amende ou une moquerie.",
    "Comment faire cesser ces punitions et donner sa place à la langue de la maison ?"
  ],
  [
    "Les mots qui rabaissent",
    "« Dialecte » pour une langue, « tribu » pour un peuple, « folklore » pour un art : ces mots hérités classent les cultures.",
    "Quels mots abandonner, et par quoi les remplacer à l’école et dans les médias ?"
  ],
  [
    "Les savoirs locaux jugés inférieurs",
    "Bâtir, soigner la terre, prévoir la pluie : des savoirs éprouvés sont écartés parce qu’ils ne viennent pas d’un livre.",
    "Comment les étudier, les vérifier et leur donner une place à côté des autres sciences ?"
  ],
  [
    "Les penseurs africains absents des programmes",
    "Beaucoup d’élèves citent des philosophes d’Europe, mais aucun penseur de leur propre pays.",
    "Quels auteurs et quels textes d’Afrique étudier à l’école et à l’université ?"
  ],
  [
    "La recherche sur l’Afrique décidée ailleurs",
    "Les sujets, l’argent et les revues viennent souvent de l’étranger, et les résultats y restent.",
    "Comment choisir, financer et publier nos recherches depuis l’Afrique ?"
  ],
  [
    "Le diplôme étranger préféré au diplôme du pays",
    "À compétence égale, celui qui a étudié au loin passe souvent devant.",
    "Comment faire reconnaître la valeur des formations d’ici, et les améliorer là où il le faut ?"
  ],
  [
    "Croire que ce qui vient d’ailleurs est toujours meilleur",
    "Un produit local est parfois vendu sous un nom étranger pour inspirer confiance.",
    "Comment gagner la confiance des acheteurs, par la qualité et par la fierté ?"
  ],
  [
    "Nos aliments vus comme une nourriture de pauvre",
    "Mil, fonio, manioc ou feuilles sont délaissés, tandis qu’un plat importé marque la réussite.",
    "Comment remettre les aliments du pays à la table des fêtes, des écoles et des hôtels ?"
  ],
  [
    "Les cheveux naturels mal vus à l’école et au travail",
    "Tresses, afros et locks sont parfois interdits ou jugés négligés.",
    "Quelles règles changer pour que chacun puisse porter ses cheveux naturels ?"
  ],
  [
    "Les tenues africaines au bureau et à l’école",
    "Le costume sombre reste la tenue sérieuse, même par grande chaleur. Le pagne attend le vendredi ou les fêtes.",
    "Comment faire de nos étoffes une tenue de travail comme une autre ?"
  ],
  [
    "Des héros africains pour nos enfants",
    "Dessins animés, jouets et poupées montrent surtout d’autres visages et d’autres histoires.",
    "Comment créer et diffuser des contes, des jeux et des héros d’ici ?"
  ],
  [
    "Une administration faite pour commander",
    "L’administration coloniale contrôlait la population. Il en reste parfois le guichet qui ordonne et l’usager qui supplie.",
    "Quels gestes et quelles règles changer pour que l’administration soit au service des gens ?"
  ],
  [
    "Les lois héritées de la colonisation",
    "Des textes anciens, écrits pour d’autres buts, s’appliquent encore sans avoir été rediscutés.",
    "Quelles lois relire en premier, et avec qui les réécrire ?"
  ],
  [
    "La palabre et nos façons de décider ensemble",
    "Écouter chacun, chercher l’accord, réparer le tort : ces pratiques sont peu reconnues par les institutions.",
    "Comment s’en inspirer aujourd’hui, avec la voix des femmes et des jeunes ?"
  ],
  [
    "Les noms de rues et les monuments coloniaux",
    "Des rues, des écoles et des places honorent encore ceux qui ont conquis ou soumis le pays.",
    "Faut-il renommer, déplacer ou expliquer, et comment en décider avec les habitants ?"
  ],
  [
    "L’expert étranger écouté avant celui du pays",
    "Le même conseil paraît plus sûr quand il vient de loin, et il coûte souvent plus cher.",
    "Comment consulter d’abord les compétences du pays et du continent ?"
  ],
  [
    "Réussir, est-ce forcément partir ?",
    "Pour beaucoup de familles, la réussite se mesure au visa obtenu et au pays où l’on vit.",
    "Comment montrer et soutenir d’autres façons de réussir, ici ?"
  ],
  [
    "Attendre la solution de l’extérieur",
    "Un projet démarre quand un partenaire étranger paie, et s’arrête quand il s’en va.",
    "Comment commencer avec nos propres moyens, même petits ?"
  ],
  [
    "Les divisions entre peuples durcies par la colonisation",
    "Des administrations coloniales ont classé et opposé des peuples voisins. Certaines méfiances durent encore.",
    "Comment enseigner cette histoire et retrouver ce qui nous relie ?"
  ],
  [
    "Les spiritualités africaines traitées avec mépris",
    "Des croyances anciennes sont réduites à la sorcellerie, sans être connues.",
    "Comment les faire connaître avec respect, sans blesser aucune religion ?"
  ],
  [
    "Garder ce qui élève, changer ce qui blesse",
    "Décoloniser n’est pas tout reprendre du passé : certaines pratiques, d’ici ou d’ailleurs, font du tort.",
    "Comment choisir ensemble les traditions à transmettre et celles à abandonner ?"
  ]
];

export { SUJETS_PAR_THEME };
