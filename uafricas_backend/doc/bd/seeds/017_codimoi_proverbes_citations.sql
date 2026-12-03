-- ============================================================================
--  CONTENU — Codimoi : 162 proverbes et 47 citations
-- ============================================================================
--
--  GÉNÉRÉ par seeds/outils/generer_017_codimoi.py depuis
--  seeds/outils/codimoi_contenu.json : ne pas éditer à la main.
--
--  Proverbes traditionnels attribués à un peuple et à son pays principal,
--  reformulés pour UAfricas ; citations courtes, sourcées (œuvre ou discours,
--  année), aucune apocryphe. Sources dans codimoi_contenu.json.
--
--  Application (production comme local), aucune migration requise :
--    ./deploy.sh migrate uafricas_backend/doc/bd/seeds/017_codimoi_proverbes_citations.sql
--    (local : docker exec -i uafricas_postgres psql -U uafricas -d africans_db \
--               -v ON_ERROR_STOP=1 < …/017_codimoi_proverbes_citations.sql)
--  puis, au back-office : dériver les épreuves Codimoi et les revoir.
--
--  Idempotent : une publication au texte identique n'est pas recréée.
--  Auteur : le plus ancien administrateur.
-- ============================================================================

BEGIN;

CREATE TEMP TABLE auteur ON COMMIT DROP AS
SELECT u.id FROM iam.utilisateur u
  JOIN iam.utilisateur_role ur ON ur.utilisateur_id = u.id
  JOIN iam.role r ON r.id = ur.role_id
 WHERE r.nom IN ('Super Administrateur', 'Administrateur') AND u.deleted_at IS NULL
 ORDER BY u.created_at LIMIT 1;

DO $$ BEGIN
  IF NOT EXISTS (SELECT 1 FROM auteur) THEN
    RAISE EXCEPTION 'Aucun administrateur : impossible d''attribuer les publications';
  END IF;
END $$;

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Toute calebasse a son couvercle.', 'Chacun finit par rencontrer la personne qui lui correspond, comme un couvercle trouve son récipient.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SN'), 'Wolof', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Toute calebasse a son couvercle.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Un homme se mesure à ce qu''il fait, non à ce qu''il dit.', 'Ce sont les actes, et non les belles paroles, qui révèlent la valeur d''une personne.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SN'), 'Wolof', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Un homme se mesure à ce qu''il fait, non à ce qu''il dit.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'La vraie beauté est dans le caractère.', 'Ce qui rend quelqu''un beau, c''est sa conduite et sa bonté, bien plus que son apparence.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SN'), 'Wolof', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La vraie beauté est dans le caractère.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Tout a une fin, sauf la banane qui en a deux.', 'Dit avec humour : rien en ce monde ne dure toujours, tout finit un jour par s''achever.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ML'), 'Bambara', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Tout a une fin, sauf la banane qui en a deux.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'On dit devant le cadavre du lion ce qu''on taisait de son vivant.', 'On ose critiquer les puissants une fois tombés, alors qu''on les craignait quand ils régnaient.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ML'), 'Bambara', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'On dit devant le cadavre du lion ce qu''on taisait de son vivant.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Même une grande pirogue peut chavirer.', 'Personne n''est à l''abri de la chute, pas même le plus fort ou le plus solide.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ML'), 'Bambara', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Même une grande pirogue peut chavirer.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le cheval soigné par deux palefreniers meurt de faim.', 'Quand une tâche a deux responsables, chacun compte sur l''autre et elle finit négligée.', (SELECT id FROM shared.pays WHERE code_iso2 = 'BF'), 'Mossi', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le cheval soigné par deux palefreniers meurt de faim.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Si l''ombre ne vient pas à la chèvre, la chèvre ira à l''ombre.', 'Ce dont on a besoin ne vient pas tout seul : il faut se déplacer et faire l''effort de l''obtenir.', (SELECT id FROM shared.pays WHERE code_iso2 = 'BF'), 'Mossi', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Si l''ombre ne vient pas à la chèvre, la chèvre ira à l''ombre.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'L''orphelin a Dieu pour père.', 'Celui qui n''a plus personne pour le protéger reste sous la garde de Dieu.', (SELECT id FROM shared.pays WHERE code_iso2 = 'BF'), 'Mossi', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'L''orphelin a Dieu pour père.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le temps est comme l''oiseau : si tu ne l''attrapes pas, il s''enfuit.', 'Une occasion qu''on ne saisit pas au bon moment est perdue pour de bon.', (SELECT id FROM shared.pays WHERE code_iso2 = 'GH'), 'Ashanti (akan)', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le temps est comme l''oiseau : si tu ne l''attrapes pas, il s''enfuit.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le chien ne préfère pas l''os à la viande : c''est qu''on ne lui donne pas de viande.', 'On se contente de peu non par goût, mais parce qu''on n''a pas d''autre choix.', (SELECT id FROM shared.pays WHERE code_iso2 = 'GH'), 'Akan', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le chien ne préfère pas l''os à la viande : c''est qu''on ne lui donne pas de viande.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Retourner chercher ce qu''on a oublié n''a rien de honteux.', 'Revenir vers son passé et ses racines pour y reprendre ce qu''on a perdu est une sagesse, pas un recul.', (SELECT id FROM shared.pays WHERE code_iso2 = 'GH'), 'Akan (twi)', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Retourner chercher ce qu''on a oublié n''a rien de honteux.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Quand l''œil pleure, le nez ne se réjouit pas.', 'Le malheur d''une personne touche aussi ses proches, qui ne peuvent pas s''en réjouir.', (SELECT id FROM shared.pays WHERE code_iso2 = 'CI'), 'Bété', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Quand l''œil pleure, le nez ne se réjouit pas.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'On ne juge pas le python à sa longueur.', 'La taille impressionne, mais elle ne dit rien de la force réelle ni du danger véritable.', (SELECT id FROM shared.pays WHERE code_iso2 = 'CI'), 'Bété', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'On ne juge pas le python à sa longueur.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le doigt désœuvré finit toujours dans le nez.', 'L''oisiveté pousse aux bêtises : qui n''a rien à faire finit par mal faire.', (SELECT id FROM shared.pays WHERE code_iso2 = 'CI'), 'Bété', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le doigt désœuvré finit toujours dans le nez.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Seul le fer peut entamer le fer.', 'Seuls les parents peuvent vraiment corriger les défauts de leurs propres enfants.', NULL, 'Mandinka', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Seul le fer peut entamer le fer.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Un sac vide ne tient pas debout.', 'Celui qui a le ventre creux n''a pas la force de travailler ; il faut d''abord se nourrir.', (SELECT id FROM shared.pays WHERE code_iso2 = 'GM'), 'Mandinka', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Un sac vide ne tient pas debout.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Avant de sacrifier la poule, juge d''abord ton invité.', 'Avant d''honorer quelqu''un de ta générosité, assure-toi qu''il la mérite vraiment.', (SELECT id FROM shared.pays WHERE code_iso2 = 'GM'), 'Mandinka', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Avant de sacrifier la poule, juge d''abord ton invité.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Ce n''est pas le jour du combat qu''on aiguise sa lance.', 'Il faut se préparer longtemps à l''avance, bien avant que l''épreuve n''arrive.', (SELECT id FROM shared.pays WHERE code_iso2 = 'GN'), 'Toma (loma)', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Ce n''est pas le jour du combat qu''on aiguise sa lance.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Montre ton or à un ignorant, il en fera une hache.', 'Ne confie un bien précieux qu''à quelqu''un capable d''en mesurer la valeur.', (SELECT id FROM shared.pays WHERE code_iso2 = 'GN'), 'Toma (loma)', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Montre ton or à un ignorant, il en fera une hache.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'La vache bouscule son veau, mais ne le hait pas.', 'Les parents punissent leurs enfants sans jamais cesser de les aimer.', (SELECT id FROM shared.pays WHERE code_iso2 = 'GN'), 'Peul', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La vache bouscule son veau, mais ne le hait pas.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'La fourmi va lentement, mais elle arrive.', 'Avancer sans hâte mais sans relâche mène au but plus sûrement que la précipitation.', (SELECT id FROM shared.pays WHERE code_iso2 = 'GW'), 'Kriol (créole bissau-guinéen)', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La fourmi va lentement, mais elle arrive.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le remède que tu refuses à ta plaie, ne l''applique pas à celle d''autrui.', 'N''impose pas aux autres ce que tu refuserais de subir toi-même.', (SELECT id FROM shared.pays WHERE code_iso2 = 'GW'), 'Kriol (créole bissau-guinéen)', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le remède que tu refuses à ta plaie, ne l''applique pas à celle d''autrui.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Qui a du poil aux jambes ne traverse pas le feu.', 'Évite les situations où ta propre faiblesse te met directement en danger.', (SELECT id FROM shared.pays WHERE code_iso2 = 'GW'), 'Kriol (créole bissau-guinéen)', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Qui a du poil aux jambes ne traverse pas le feu.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Quand l''arbre aura grandi, tu y attacheras ta vache.', 'On ne s''appuie sur quelqu''un qu''une fois qu''il a acquis assez d''expérience pour tenir.', (SELECT id FROM shared.pays WHERE code_iso2 = 'LR'), 'Jabo (kru)', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Quand l''arbre aura grandi, tu y attacheras ta vache.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le coq étranger chante dès son arrivée au village.', 'Celui qui a du poids se fait entendre et prend ses aises partout où il arrive.', (SELECT id FROM shared.pays WHERE code_iso2 = 'LR'), 'Jabo (kru)', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le coq étranger chante dès son arrivée au village.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Qu''on l''aime ou non, l''éléphant poursuit sa croissance.', 'Ce qui est bon finit par s''imposer, même contre l''hostilité de ceux qu''il dérange.', (SELECT id FROM shared.pays WHERE code_iso2 = 'LR'), 'Vaï', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Qu''on l''aime ou non, l''éléphant poursuit sa croissance.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Même amaigri, l''éléphant ne s''aventure pas sur un pont de lianes.', 'Même affaibli, on garde le bon sens de ne pas risquer sa vie sans nécessité.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SL'), 'Mendé', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Même amaigri, l''éléphant ne s''aventure pas sur un pont de lianes.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Qui se fait paillasson finit piétiné.', 'Celui qui se laisse toujours faire invite les autres à le traiter sans respect.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SL'), 'Krio', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Qui se fait paillasson finit piétiné.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le chien amoureux ne craint pas la pluie.', 'L''amour rend aveugle aux obstacles : on brave tout pour rejoindre l''être aimé.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SL'), 'Mendé', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le chien amoureux ne craint pas la pluie.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Aussi longue que soit la nuit, l''aube finira par poindre.', 'Les épreuves ont une fin ; il faut tenir jusqu''à ce que la situation s''éclaircisse.', NULL, 'Haoussa', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Aussi longue que soit la nuit, l''aube finira par poindre.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'L''homme est un piment : qui n''y a pas goûté ignore sa brûlure.', 'On ne juge pas la force de quelqu''un avant de l''avoir vu à l''œuvre.', (SELECT id FROM shared.pays WHERE code_iso2 = 'NE'), 'Haoussa', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'L''homme est un piment : qui n''y a pas goûté ignore sa brûlure.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Quand le propriétaire du lit veut dormir, l''invité roule sa natte.', 'Quand le maître des lieux revient, celui qui profitait de sa place doit la lui rendre.', (SELECT id FROM shared.pays WHERE code_iso2 = 'NE'), 'Haoussa', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Quand le propriétaire du lit veut dormir, l''invité roule sa natte.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Personne ne peut déraciner l''arbre que Dieu a planté.', 'Ce que la volonté divine a établi, aucune main humaine ne parvient à le défaire.', NULL, 'Yoruba', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Personne ne peut déraciner l''arbre que Dieu a planté.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Celui qui attend la chance risque d''attendre un an.', 'Compter sur le hasard fait perdre son temps : mieux vaut agir que l''espérer.', (SELECT id FROM shared.pays WHERE code_iso2 = 'NG'), 'Yoruba', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Celui qui attend la chance risque d''attendre un an.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'L''oiseau qui quitte le sol pour une fourmilière reste à terre.', 'Un petit déplacement ne change rien au fond : on demeure au même niveau qu''avant.', (SELECT id FROM shared.pays WHERE code_iso2 = 'NG'), 'Igbo', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'L''oiseau qui quitte le sol pour une fourmilière reste à terre.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Quand la bouche est pleine, la barbe ramasse les miettes.', 'La gourmandise finit toujours par salir et ridiculiser celui qui s''y abandonne.', (SELECT id FROM shared.pays WHERE code_iso2 = 'TG'), 'Ewe', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Quand la bouche est pleine, la barbe ramasse les miettes.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Qui a de l''eau dans la bouche ne souffle pas sur le feu.', 'On ne peut pas mener deux actions contraires à la fois : il faut choisir.', (SELECT id FROM shared.pays WHERE code_iso2 = 'TG'), 'Ewe', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Qui a de l''eau dans la bouche ne souffle pas sur le feu.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'L''œil a beau regarder l''arachide, il ne peut pas la manger.', 'Se dit à l''envieux : tu peux convoiter ce que j''ai, tu ne t''en empareras pas.', (SELECT id FROM shared.pays WHERE code_iso2 = 'TG'), 'Mina (gen)', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'L''œil a beau regarder l''arachide, il ne peut pas la manger.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Avant de réclamer un siège, regarde comment sont assis tes hôtes.', 'Le visiteur observe les usages de ceux qui l''accueillent avant de leur demander quoi que ce soit.', (SELECT id FROM shared.pays WHERE code_iso2 = 'BJ'), 'Fon', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Avant de réclamer un siège, regarde comment sont assis tes hôtes.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Un regard mauvais n''a jamais tué le margouillat sur son mur.', 'La haine ou l''envie des autres ne suffisent pas à abattre celui qui en est la cible.', (SELECT id FROM shared.pays WHERE code_iso2 = 'BJ'), 'Fon', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Un regard mauvais n''a jamais tué le margouillat sur son mur.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le cultivateur n''a pas semé de farine : il a labouré son champ.', 'Aucun résultat n''arrive tout prêt ; il faut d''abord accomplir le long travail de base.', (SELECT id FROM shared.pays WHERE code_iso2 = 'BJ'), 'Fon', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le cultivateur n''a pas semé de farine : il a labouré son champ.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le veau docile tète toutes les vaches du champ.', 'Avec de la douceur et de bonnes manières, on obtient ce que l''on veut de chacun.', (SELECT id FROM shared.pays WHERE code_iso2 = 'CV'), 'Cap-verdiens (kriolu)', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le veau docile tète toutes les vaches du champ.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Qui a les doigts n''a pas la bague.', 'La chance tombe souvent sur ceux qui ne savent pas en profiter, et manque à ceux qui sauraient.', (SELECT id FROM shared.pays WHERE code_iso2 = 'CV'), 'Cap-verdiens (kriolu)', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Qui a les doigts n''a pas la bague.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Les jurons ne font qu''engraisser le voleur.', 'Celui qui jure le plus fort de sa bonne foi est souvent celui qui ment le plus.', (SELECT id FROM shared.pays WHERE code_iso2 = 'CV'), 'Cap-verdiens (kriolu)', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Les jurons ne font qu''engraisser le voleur.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'La sardine est maigre, mais c''est un poisson de qualité.', 'La petite taille ou l''apparence modeste n''enlève rien à la vraie valeur d''une chose.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ST'), 'Forros (forro)', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La sardine est maigre, mais c''est un poisson de qualité.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'La chance tient dans la paume de la main.', 'À celui que le sort favorise, tout réussit comme si la fortune lui était déjà acquise.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ST'), 'Forros (forro)', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La chance tient dans la paume de la main.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'L''enfant peut mourir, le compérage ne se défait pas.', 'Les liens tissés entre deux familles survivent à la disparition de ce qui les a fait naître.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ST'), 'Forros (forro)', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'L''enfant peut mourir, le compérage ne se défait pas.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Si l''on te vante les pâturages d''ailleurs, continue de faire paître ton troupeau.', 'Ne te laisse pas séduire par l''herbe d''ailleurs ; prends soin de ce que tu possèdes.', (SELECT id FROM shared.pays WHERE code_iso2 = 'MR'), 'Maures (hassanya)', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Si l''on te vante les pâturages d''ailleurs, continue de faire paître ton troupeau.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Fuis la compagnie du menteur ; si tu ne peux le fuir, ne le crois pas.', 'Tiens-toi loin des menteurs, ou du moins ne leur accorde jamais ta confiance.', (SELECT id FROM shared.pays WHERE code_iso2 = 'MR'), 'Maures (hassanya)', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Fuis la compagnie du menteur ; si tu ne peux le fuir, ne le crois pas.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'La parole est une eau qui coule : on ne la ramasse pas avec les doigts.', 'Une parole prononcée ne se reprend pas ; il faut réfléchir avant de parler.', (SELECT id FROM shared.pays WHERE code_iso2 = 'MR'), 'Toucouleurs (pulaar)', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La parole est une eau qui coule : on ne la ramasse pas avec les doigts.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Envoie quelqu''un à ta place : tes pieds se reposeront, ton cœur non.', 'Déléguer une tâche épargne la fatigue, mais pas l''inquiétude de la voir mal accomplie.', (SELECT id FROM shared.pays WHERE code_iso2 = 'TD'), 'Kanouri', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Envoie quelqu''un à ta place : tes pieds se reposeront, ton cœur non.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Même la nuit, le lait reste blanc.', 'La nature d''une chose ne dépend pas du regard : elle demeure même quand l''ombre la cache.', (SELECT id FROM shared.pays WHERE code_iso2 = 'TD'), 'Kanouri', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Même la nuit, le lait reste blanc.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'L''âne n''a pas reçu de cornes, et c''est tant mieux.', 'Heureusement que les brutaux n''ont pas toujours les moyens de nuire à la mesure de leur humeur.', (SELECT id FROM shared.pays WHERE code_iso2 = 'TD'), 'Kanouri', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'L''âne n''a pas reçu de cornes, et c''est tant mieux.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le léopard rentre ses griffes en terre étrangère.', 'Loin de chez soi ou pour séduire, on cache volontiers ses défauts et sa vraie nature.', (SELECT id FROM shared.pays WHERE code_iso2 = 'CM'), 'Douala', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le léopard rentre ses griffes en terre étrangère.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'On lâche vite le couteau saisi par la lame.', 'Qui s''attaque à plus fort que lui comprend vite qu''il doit renoncer.', (SELECT id FROM shared.pays WHERE code_iso2 = 'CM'), 'Douala', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'On lâche vite le couteau saisi par la lame.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le vent n''arrache jamais la queue de la poule.', 'Celui qui menace peut faire du bruit et intimider, il ne peut pas vraiment te nuire.', (SELECT id FROM shared.pays WHERE code_iso2 = 'CM'), 'Bamiléké', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le vent n''arrache jamais la queue de la poule.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Une seule dent cariée finit par gâter toute la mâchoire.', 'Un mauvais compagnon finit par corrompre tout le groupe qui l''entoure.', NULL, 'Myènè (mpongwè)', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Une seule dent cariée finit par gâter toute la mâchoire.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Quand tu portes un panier d''œufs, ne danse pas.', 'Quand on a la charge de choses fragiles, il faut rester prudent et mesuré.', (SELECT id FROM shared.pays WHERE code_iso2 = 'GA'), 'Ambede', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Quand tu portes un panier d''œufs, ne danse pas.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le rat et le serpent ne font jamais bon ménage.', 'Certaines natures sont incompatibles : inutile de vouloir les faire vivre ensemble.', NULL, 'Ambede', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le rat et le serpent ne font jamais bon ménage.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'On ne montre pas le chemin au vieux gorille.', 'On n''apprend rien à celui que l''expérience a déjà formé ; il connaît sa route.', (SELECT id FROM shared.pays WHERE code_iso2 = 'GQ'), 'Fang', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'On ne montre pas le chemin au vieux gorille.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Les papillons sucent la canne à sucre et fuient le piment.', 'Chacun recherche ce qui lui est agréable et se détourne de ce qui le fait souffrir.', (SELECT id FROM shared.pays WHERE code_iso2 = 'GQ'), 'Fang', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Les papillons sucent la canne à sucre et fuient le piment.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Un piège à rat ne retient pas l''éléphant.', 'Une petite querelle n''a pas de prise sur un grand personnage.', NULL, 'Fang', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Un piège à rat ne retient pas l''éléphant.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Dire bonjour à quelqu''un n''est pas encore être son ami.', 'Une simple politesse ne suffit pas à faire naître une véritable amitié.', (SELECT id FROM shared.pays WHERE code_iso2 = 'CF'), 'Ngbandi', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Dire bonjour à quelqu''un n''est pas encore être son ami.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Pour régler une grande palabre, on ne vient pas avec des noix de cola.', 'Un conflit grave exige bien davantage que de petits gestes de bonne volonté.', NULL, 'Ngbandi', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Pour régler une grande palabre, on ne vient pas avec des noix de cola.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'L''amour et la haine sont tous deux enfants du vin.', 'L''ivresse peut aussi bien rapprocher les gens que les dresser les uns contre les autres.', NULL, 'Zandé', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'L''amour et la haine sont tous deux enfants du vin.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Il n''y a pas de cachette à la surface de l''eau.', 'Rien ne reste caché bien longtemps : ce qu''on dissimule finit toujours par se voir.', (SELECT id FROM shared.pays WHERE code_iso2 = 'CG'), 'Lari', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Il n''y a pas de cachette à la surface de l''eau.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'On lance des pierres à l''arbre qui porte des fruits.', 'Plus on réussit ou détient de pouvoir, plus on attire convoitises et critiques.', NULL, 'Kongo', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'On lance des pierres à l''arbre qui porte des fruits.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le faux pas de celui qui marche devant avertit ceux qui suivent.', 'Les erreurs de ceux qui nous précèdent nous apprennent à éviter les mêmes pièges.', NULL, 'Yombe (kongo)', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le faux pas de celui qui marche devant avertit ceux qui suivent.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Tu es encore dans l''eau et tu essores déjà tes habits.', 'Il ne faut pas crier victoire tant que l''affaire n''est pas réellement terminée.', (SELECT id FROM shared.pays WHERE code_iso2 = 'CD'), 'Mongo', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Tu es encore dans l''eau et tu essores déjà tes habits.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'La pluie ne se gêne pas : elle mouille même la belle-mère.', 'La justice doit frapper chacun de la même façon, sans égard pour son rang.', (SELECT id FROM shared.pays WHERE code_iso2 = 'CD'), 'Ntomba', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La pluie ne se gêne pas : elle mouille même la belle-mère.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'La blessure d''une parole ne guérit pas.', 'Les mots qui font mal laissent une trace que le temps n''efface pas.', (SELECT id FROM shared.pays WHERE code_iso2 = 'CD'), 'Mongo', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La blessure d''une parole ne guérit pas.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'L''éléphant naît avec ses chaussures.', 'L''enfant d''une famille aisée possède dès sa naissance ce que d''autres doivent gagner.', (SELECT id FROM shared.pays WHERE code_iso2 = 'AO'), 'Ambundu (kimbundu)', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'L''éléphant naît avec ses chaussures.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Qui a été trempé par l''orage ne craint plus la bruine.', 'Celui qui a traversé de grandes épreuves n''est plus atteint par les petites.', (SELECT id FROM shared.pays WHERE code_iso2 = 'AO'), 'Ovimbundu (umbundu)', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Qui a été trempé par l''orage ne craint plus la bruine.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'On ne reproche pas à la punaise qu''on écrase de sentir mauvais.', 'Quand on a fait du tort à quelqu''un, on doit s''attendre à ce qu''il réagisse.', (SELECT id FROM shared.pays WHERE code_iso2 = 'AO'), 'Ovimbundu (umbundu)', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'On ne reproche pas à la punaise qu''on écrase de sentir mauvais.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Maison dont rien ne sort, maison où rien n''entre.', 'Celui qui ne donne jamais rien finit par ne plus rien recevoir des autres.', (SELECT id FROM shared.pays WHERE code_iso2 = 'BI'), 'Rundi (kirundi)', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Maison dont rien ne sort, maison où rien n''entre.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le crocodile sort du fleuve pour aller lécher la rosée.', 'Se dit de l''insatiable qui, même comblé, cherche encore à prendre davantage.', (SELECT id FROM shared.pays WHERE code_iso2 = 'BI'), 'Rundi (kirundi)', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le crocodile sort du fleuve pour aller lécher la rosée.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Qui reçoit de Dieu tend les deux mains.', 'Un bienfait s''accueille avec respect et reconnaissance, jamais à la légère.', (SELECT id FROM shared.pays WHERE code_iso2 = 'BI'), 'Rundi (kirundi)', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Qui reçoit de Dieu tend les deux mains.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Les proverbes sont la crème de la langue.', 'Un proverbe bien choisi dit l''essentiel en peu de mots et donne toute sa saveur au discours.', (SELECT id FROM shared.pays WHERE code_iso2 = 'DJ'), 'Afar', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Les proverbes sont la crème de la langue.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Qui dédaigne le conseil d''un frère finit par se briser le bras.', 'Négliger l''avis de ses proches expose à des malheurs qu''on aurait pu facilement éviter.', NULL, 'Somali (Issa)', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Qui dédaigne le conseil d''un frère finit par se briser le bras.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Les dents et la langue sont voisines, et pourtant elles se mordent.', 'Même entre proches surgissent des querelles, sans que le lien qui les unit soit rompu pour autant.', NULL, 'Somali (Issa)', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Les dents et la langue sont voisines, et pourtant elles se mordent.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Quand on trie le grain, il en ressort pur.', 'Une querelle que l''on prend le temps d''examiner ensemble finit toujours par s''éclaircir.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ER'), 'Tigrinya', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Quand on trie le grain, il en ressort pur.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Qui a eu peur d''un serpent s''enfuit devant une corde.', 'Une mauvaise expérience rend méfiant, même face à ce qui ne présente aucun danger réel.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ER'), 'Tigrinya', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Qui a eu peur d''un serpent s''enfuit devant une corde.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Fuyant le lion, ils grimpent à l''arbre, où les attend un léopard.', 'En fuyant un danger, on se jette parfois dans un autre, plus redoutable encore.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ER'), 'Tigrinya', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Fuyant le lion, ils grimpent à l''arbre, où les attend un léopard.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Quand les toiles d''araignée s''unissent, elles ligotent un lion.', 'Des faibles qui s''unissent viennent à bout d''un adversaire bien plus puissant que chacun d''eux.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ET'), 'Amhara', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Quand les toiles d''araignée s''unissent, elles ligotent un lion.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Qui dédaigne la miette passe la nuit le ventre vide.', 'Mépriser les petites choses qu''on vous offre, c''est risquer de se retrouver sans rien du tout.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ET'), 'Amhara', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Qui dédaigne la miette passe la nuit le ventre vide.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Un ennemi sage vaut mieux qu''un ami insensé.', 'Mieux vaut avoir affaire à quelqu''un de réfléchi, même hostile, qu''à un proche dont la sottise vous nuit.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ET'), 'Oromo', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Un ennemi sage vaut mieux qu''un ami insensé.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le bois qui attend le feu se moque de celui qui brûle.', 'On rit du malheur des autres sans voir que le même sort nous attend bientôt.', (SELECT id FROM shared.pays WHERE code_iso2 = 'KE'), 'Kikuyu', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le bois qui attend le feu se moque de celui qui brûle.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Un tronc qui flotte dans la rivière ne deviendra jamais un crocodile.', 'On ne change pas de nature profonde, même en vivant longtemps au milieu des autres.', (SELECT id FROM shared.pays WHERE code_iso2 = 'KE'), 'Kikuyu', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Un tronc qui flotte dans la rivière ne deviendra jamais un crocodile.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Sur le chemin de l''être aimé, il n''y a pas de collines.', 'L''amour rend légers les efforts et fait oublier la fatigue de la route.', (SELECT id FROM shared.pays WHERE code_iso2 = 'KE'), 'Kikuyu', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Sur le chemin de l''être aimé, il n''y a pas de collines.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'La pierre que tu as vue en plein jour, tu ne buteras pas dessus le soir.', 'Un danger repéré à temps se laisse éviter : être averti, c''est déjà être protégé.', (SELECT id FROM shared.pays WHERE code_iso2 = 'KM'), 'Comoriens (shimaore, shindzuani)', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La pierre que tu as vue en plein jour, tu ne buteras pas dessus le soir.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'On ne court pas après la marée montante.', 'Certaines choses arrivent à leur heure ; il est vain de vouloir les presser.', (SELECT id FROM shared.pays WHERE code_iso2 = 'KM'), 'Comoriens (shimaore, shindzuani)', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'On ne court pas après la marée montante.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Un bel arbre ne reste pas longtemps dans la forêt.', 'Les êtres les meilleurs sont souvent ceux qui nous quittent les premiers.', (SELECT id FROM shared.pays WHERE code_iso2 = 'KM'), 'Comoriens', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Un bel arbre ne reste pas longtemps dans la forêt.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Vivants, sous le même toit ; morts, dans le même tombeau.', 'Les liens de la famille unissent pour toute la vie, et même au-delà de la mort.', (SELECT id FROM shared.pays WHERE code_iso2 = 'MG'), 'Malgaches', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Vivants, sous le même toit ; morts, dans le même tombeau.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Si l''arbre est devenu pirogue, c''est grâce à la terre où il a poussé.', 'Toute réussite doit beaucoup à ceux qui nous ont nourris et à la terre de nos origines.', (SELECT id FROM shared.pays WHERE code_iso2 = 'MG'), 'Malgaches', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Si l''arbre est devenu pirogue, c''est grâce à la terre où il a poussé.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'L''avis de plusieurs porte loin.', 'Une décision mûrie à plusieurs voit plus loin que le jugement d''une seule personne.', (SELECT id FROM shared.pays WHERE code_iso2 = 'MG'), 'Malgaches', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'L''avis de plusieurs porte loin.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le moustique est petit, mais quand il chante, il remplit votre oreille.', 'Une personne modeste peut se faire entendre et peser bien plus qu''on ne l''imagine.', (SELECT id FROM shared.pays WHERE code_iso2 = 'MU'), 'Créoles mauriciens', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le moustique est petit, mais quand il chante, il remplit votre oreille.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Ne remuez pas le fumier sec.', 'Il vaut mieux ne pas ressortir les vieux scandales que tout le monde avait oubliés.', (SELECT id FROM shared.pays WHERE code_iso2 = 'MU'), 'Créoles mauriciens', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Ne remuez pas le fumier sec.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Les yeux n''ont pas de frontière.', 'Chacun a le droit de regarder et d''admirer, quels que soient son rang ou sa condition.', (SELECT id FROM shared.pays WHERE code_iso2 = 'MU'), 'Créoles mauriciens', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Les yeux n''ont pas de frontière.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Qui ne parle pas à son père ne saura jamais ce qu''a dit son grand-père.', 'La sagesse des anciens ne se transmet que par le dialogue entre les générations.', (SELECT id FROM shared.pays WHERE code_iso2 = 'RW'), 'Banyarwanda', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Qui ne parle pas à son père ne saura jamais ce qu''a dit son grand-père.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Qui veut posséder des vaches doit dormir aux champs avec elles.', 'Toute richesse se gagne au prix d''efforts et de sacrifices quotidiens.', (SELECT id FROM shared.pays WHERE code_iso2 = 'RW'), 'Banyarwanda', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Qui veut posséder des vaches doit dormir aux champs avec elles.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le message est confié à tous, mais seuls ceux qu''il vise le comprennent.', 'Un propos voilé n''atteint que la personne visée ; les autres n''y entendent rien.', (SELECT id FROM shared.pays WHERE code_iso2 = 'RW'), 'Banyarwanda', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le message est confié à tous, mais seuls ceux qu''il vise le comprennent.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Garde ta langue pour manger ton riz.', 'Mieux vaut savoir se taire et garder un secret que répandre des rumeurs.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SC'), 'Créoles seychellois', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Garde ta langue pour manger ton riz.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'La sterne blanche n''abandonne jamais son badamier.', 'On finit toujours par revenir vers les siens, malgré les brouilles ou les longues absences.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SC'), 'Créoles seychellois', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La sterne blanche n''abandonne jamais son badamier.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Plus un chien est maigre, plus il a de puces.', 'Les malheurs s''acharnent souvent sur ceux qui sont déjà les plus faibles.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SC'), 'Créoles seychellois', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Plus un chien est maigre, plus il a de puces.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Être sans savoir, c''est être sans lumière.', 'L''ignorance laisse dans l''obscurité ; seule l''instruction éclaire les choix de la vie.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SO'), 'Somali', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Être sans savoir, c''est être sans lumière.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'C''est l''eau bue dans le creux de ses propres mains qui désaltère.', 'On n''est jamais si bien servi que par soi-même : il faut d''abord compter sur ses propres forces.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SO'), 'Somali', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'C''est l''eau bue dans le creux de ses propres mains qui désaltère.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Celui qui a mangé chez autrui en devient timide.', 'Accepter les faveurs de quelqu''un, c''est perdre un peu de sa liberté de parole envers lui.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SO'), 'Somali', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Celui qui a mangé chez autrui en devient timide.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Un ami est quelqu''un avec qui l''on partage le chemin.', 'L''amitié véritable se prouve en marchant ensemble, dans les bons comme dans les mauvais jours.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SS'), 'Dinka', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Un ami est quelqu''un avec qui l''on partage le chemin.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Il n''y a pas de grandes cornes : ce sont toutes des cornes.', 'Chacun mérite le même respect, quelle que soit son apparence ou sa position sociale.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SS'), 'Nuer', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Il n''y a pas de grandes cornes : ce sont toutes des cornes.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le rat a creusé la terre pour s''y cacher.', 'Quand les adversaires se multiplient, il faut savoir se ménager une issue pour leur échapper.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SS'), 'Lopit', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le rat a creusé la terre pour s''y cacher.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Une conscience pure est une couche bien douce.', 'Celui qui n''a rien à se reprocher dort en paix, sans inquiétude ni remords.', (SELECT id FROM shared.pays WHERE code_iso2 = 'TZ'), 'Swahili', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Une conscience pure est une couche bien douce.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Si la fondation penche, n''accuse pas le mur qui s''effondre.', 'Un échec a souvent sa cause dans un départ mal préparé, non dans ce qui a cédé en dernier.', (SELECT id FROM shared.pays WHERE code_iso2 = 'TZ'), 'Swahili', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Si la fondation penche, n''accuse pas le mur qui s''effondre.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'La peau du léopard est belle à voir, mais au-dedans se cache un ennemi.', 'Une belle apparence peut cacher un être dangereux ; il ne faut pas se fier aux dehors.', (SELECT id FROM shared.pays WHERE code_iso2 = 'TZ'), 'Swahili', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La peau du léopard est belle à voir, mais au-dedans se cache un ennemi.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Qui n''a jamais voyagé croit que sa mère est la seule bonne cuisinière.', 'Sans connaître le monde, on juge tout à l''aune de ce qu''on a toujours connu.', (SELECT id FROM shared.pays WHERE code_iso2 = 'UG'), 'Ganda', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Qui n''a jamais voyagé croit que sa mère est la seule bonne cuisinière.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'On redresse le fer tant qu''il est encore chaud.', 'C''est dans la jeunesse qu''on forme et corrige le plus facilement une personne.', (SELECT id FROM shared.pays WHERE code_iso2 = 'UG'), 'Ganda', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'On redresse le fer tant qu''il est encore chaud.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'L''eau renversée ne se ramasse plus.', 'Ce qui est fait ne peut être défait ; inutile de ressasser une erreur passée.', (SELECT id FROM shared.pays WHERE code_iso2 = 'UG'), 'Ganda', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'L''eau renversée ne se ramasse plus.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Traverse l''oued qui gronde, jamais l''oued silencieux.', 'Il faut se méfier davantage des gens taiseux que de ceux qui expriment ouvertement leur colère.', (SELECT id FROM shared.pays WHERE code_iso2 = 'DZ'), 'Arabes algériens', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Traverse l''oued qui gronde, jamais l''oued silencieux.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'L''amour vient de bon gré, jamais sous la menace de l''épée.', 'L''affection ne s''impose pas par la force ; elle ne peut naître que librement.', (SELECT id FROM shared.pays WHERE code_iso2 = 'DZ'), 'Arabes algériens', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'L''amour vient de bon gré, jamais sous la menace de l''épée.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Qui veut tout garder finit par tout laisser.', 'À vouloir tout obtenir sans jamais rien céder, on risque de tout perdre.', (SELECT id FROM shared.pays WHERE code_iso2 = 'DZ'), 'Arabes algériens', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Qui veut tout garder finit par tout laisser.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Celui qui cuisine le poison finit par y goûter.', 'Le mal qu''on prépare pour nuire aux autres se retourne tôt ou tard contre son auteur.', (SELECT id FROM shared.pays WHERE code_iso2 = 'EG'), 'Arabes égyptiens', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Celui qui cuisine le poison finit par y goûter.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'C''est l''eau qui dément le plongeur.', 'Les vantardises ne valent rien : c''est l''épreuve des faits qui révèle la vraie valeur de chacun.', NULL, 'Arabes égyptiens', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'C''est l''eau qui dément le plongeur.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Aux yeux de sa mère, le singe est une gazelle.', 'L''amour qu''on porte à un proche embellit tout et empêche de voir ses défauts.', (SELECT id FROM shared.pays WHERE code_iso2 = 'EG'), 'Arabes égyptiens', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Aux yeux de sa mère, le singe est une gazelle.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Mêle-toi au son, et les poules viendront te picorer.', 'Qui fréquente de mauvaises compagnies finit par en subir le même sort.', (SELECT id FROM shared.pays WHERE code_iso2 = 'LY'), 'Arabes libyens', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Mêle-toi au son, et les poules viendront te picorer.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Sois indulgent pour l''hôte : visite et repars vite.', 'Un invité avisé ne s''attarde pas, pour ne pas devenir un fardeau pour celui qui le reçoit.', (SELECT id FROM shared.pays WHERE code_iso2 = 'LY'), 'Arabes libyens', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Sois indulgent pour l''hôte : visite et repars vite.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Compte-moi comme ton frère, mais traite avec moi comme avec ton ennemi.', 'En affaires, l''amitié ne doit pas empêcher des comptes clairs et rigoureux.', (SELECT id FROM shared.pays WHERE code_iso2 = 'LY'), 'Arabes libyens', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Compte-moi comme ton frère, mais traite avec moi comme avec ton ennemi.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Un seul poisson pourri gâte toute la cargaison.', 'Un seul élément corrompu suffit à gâter tout un groupe qui était sain.', (SELECT id FROM shared.pays WHERE code_iso2 = 'MA'), 'Arabes marocains', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Un seul poisson pourri gâte toute la cargaison.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le lever matinal s''achète au prix de l''or.', 'Se lever tôt pour travailler est une richesse qui rapporte autant que l''or.', (SELECT id FROM shared.pays WHERE code_iso2 = 'MA'), 'Arabes marocains', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le lever matinal s''achète au prix de l''or.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Que savent les ânes du gingembre ?', 'Celui qui ignore la valeur d''une chose précieuse est incapable de l''apprécier.', (SELECT id FROM shared.pays WHERE code_iso2 = 'MA'), 'Arabes marocains', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Que savent les ânes du gingembre ?' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le chien aboie et le chameau passe son chemin.', 'Qui avance sûr de son droit ne s''arrête pas aux critiques ni aux jalousies.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SD'), 'Arabes soudanais', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le chien aboie et le chameau passe son chemin.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Mieux vaut la bouillie de l''homme souriant que le festin de l''homme renfrogné.', 'Un petit don offert avec chaleur vaut plus qu''un grand présent donné à contrecœur.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SD'), 'Arabes soudanais', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Mieux vaut la bouillie de l''homme souriant que le festin de l''homme renfrogné.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Les bâtonnets de khôl finissent par user la montagne de khôl.', 'Les petites dépenses répétées finissent par épuiser les plus grandes richesses.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SD'), 'Arabes soudanais', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Les bâtonnets de khôl finissent par user la montagne de khôl.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Les paroles de la nuit sont enduites de beurre : le soleil se lève et elles fondent.', 'Les promesses faites à la légère s''évanouissent dès qu''il faut les tenir.', (SELECT id FROM shared.pays WHERE code_iso2 = 'TN'), 'Arabes tunisiens', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Les paroles de la nuit sont enduites de beurre : le soleil se lève et elles fondent.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Seul celui qui marche sur la braise en sent la brûlure.', 'Personne ne mesure vraiment la souffrance d''autrui sans l''avoir vécue soi-même.', (SELECT id FROM shared.pays WHERE code_iso2 = 'TN'), 'Arabes tunisiens', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Seul celui qui marche sur la braise en sent la brûlure.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Donne-leur tes yeux, ils convoiteront tes sourcils.', 'Certains profitent de chaque concession pour réclamer toujours davantage.', (SELECT id FROM shared.pays WHERE code_iso2 = 'TN'), 'Arabes tunisiens', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Donne-leur tes yeux, ils convoiteront tes sourcils.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Celui qui porte une mauvaise nouvelle a aussi le droit de parler.', 'Au conseil, chacun doit pouvoir s''exprimer librement, même pour dire ce qui déplaît.', (SELECT id FROM shared.pays WHERE code_iso2 = 'BW'), 'Tswana', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Celui qui porte une mauvaise nouvelle a aussi le droit de parler.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'La plus grande bataille se livre avec la bouche.', 'Les différends se règlent mieux par la parole et la négociation que par la force.', (SELECT id FROM shared.pays WHERE code_iso2 = 'BW'), 'Tswana', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La plus grande bataille se livre avec la bouche.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Me voilà entre les cornes du buffle.', 'Se trouver dans une situation périlleuse où chaque issue présente un danger.', (SELECT id FROM shared.pays WHERE code_iso2 = 'BW'), 'Tswana', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Me voilà entre les cornes du buffle.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'L''enfant qui ne pleure pas meurt sur le dos de sa mère.', 'Qui n''exprime pas ses besoins ou ses difficultés risque de ne jamais recevoir d''aide.', (SELECT id FROM shared.pays WHERE code_iso2 = 'LS'), 'Basotho', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'L''enfant qui ne pleure pas meurt sur le dos de sa mère.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le chef n''est chef que par son peuple.', 'Une autorité ne tient sa force que du soutien et du respect de ceux qu''elle sert.', (SELECT id FROM shared.pays WHERE code_iso2 = 'LS'), 'Basotho', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le chef n''est chef que par son peuple.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'La mère de l''enfant saisit le couteau par la lame.', 'Une mère est prête à souffrir et à affronter tous les dangers pour protéger ses enfants.', (SELECT id FROM shared.pays WHERE code_iso2 = 'LS'), 'Basotho', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La mère de l''enfant saisit le couteau par la lame.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Quand une feuille tombe, c''est l''arbre qui porte la honte.', 'La faute d''un seul membre rejaillit sur toute sa famille ou sa communauté.', (SELECT id FROM shared.pays WHERE code_iso2 = 'MW'), 'Chewa', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Quand une feuille tombe, c''est l''arbre qui porte la honte.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Si tu n''as plus de dents, ne casse pas la marmite d''argile.', 'Ne détruis pas ce dont tu auras encore besoin, surtout quand tu es vulnérable.', (SELECT id FROM shared.pays WHERE code_iso2 = 'MW'), 'Chewa', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Si tu n''as plus de dents, ne casse pas la marmite d''argile.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Un bambou encore tendre n''est pas recherché pour bâtir.', 'On ne confie pas de lourdes responsabilités à qui manque encore de maturité.', (SELECT id FROM shared.pays WHERE code_iso2 = 'MW'), 'Chewa', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Un bambou encore tendre n''est pas recherché pour bâtir.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le fardeau pèse davantage à l''arrivée.', 'Les dernières étapes sont les plus dures : il faut tenir bon jusqu''au bout de l''effort.', (SELECT id FROM shared.pays WHERE code_iso2 = 'MZ'), 'Makhuwa', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le fardeau pèse davantage à l''arrivée.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'La honte tue.', 'Craindre le regard des autres empêche d''agir et pousse à vivre dans les apparences.', (SELECT id FROM shared.pays WHERE code_iso2 = 'MZ'), 'Makhuwa', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La honte tue.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'La force du crocodile, c''est l''eau.', 'Le puissant ne l''est que dans son milieu ; privé de ses appuis, il devient vulnérable.', (SELECT id FROM shared.pays WHERE code_iso2 = 'MZ'), 'Tsonga (Changana)', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La force du crocodile, c''est l''eau.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Ta bonne année n''est pas celle de ton voisin.', 'Chacun connaît ses bons et ses mauvais moments ; la chance ne sourit pas à tous en même temps.', (SELECT id FROM shared.pays WHERE code_iso2 = 'NA'), 'Herero', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Ta bonne année n''est pas celle de ton voisin.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Ce que tu ignores, tu finiras par le voir.', 'Ce qu''on ne sait pas encore, l''expérience de la vie se chargera de nous l''apprendre.', (SELECT id FROM shared.pays WHERE code_iso2 = 'NA'), 'Herero', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Ce que tu ignores, tu finiras par le voir.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Mets des enfants au monde, et tu porteras des soucis.', 'Avoir des enfants, c''est accepter de s''inquiéter pour eux toute sa vie.', (SELECT id FROM shared.pays WHERE code_iso2 = 'NA'), 'Ovambo (oshiwambo)', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Mets des enfants au monde, et tu porteras des soucis.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Ce sont ceux qui n''ont pas de marmite qui récoltent le plus de citrouilles.', 'La bonne fortune arrive souvent à l''improviste, chez ceux qui ne l''attendaient pas.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SZ'), 'Swazi', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Ce sont ceux qui n''ont pas de marmite qui récoltent le plus de citrouilles.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'On sonde l''eau avec son bâton de marche.', 'Avant de s''engager, il faut prudemment évaluer la situation au lieu de foncer tête baissée.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SZ'), 'Swazi', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'On sonde l''eau avec son bâton de marche.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'L''espoir n''a jamais tué personne.', 'Garder confiance ne coûte rien ; mieux vaut espérer, même quand tout semble perdu.', (SELECT id FROM shared.pays WHERE code_iso2 = 'SZ'), 'Swazi', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'L''espoir n''a jamais tué personne.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Le chemin se demande à ceux qui marchent devant.', 'Pour réussir une entreprise, il faut écouter ceux qui l''ont déjà vécue avant nous.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ZA'), 'Zoulou', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Le chemin se demande à ceux qui marchent devant.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'On ne devient pas grand en proclamant sa grandeur.', 'On est jugé sur ses actes et non sur ce qu''on prétend être.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ZA'), 'Xhosa', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'On ne devient pas grand en proclamant sa grandeur.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Les mains se lavent l''une l''autre.', 'Il faut rendre service à ceux qui nous aident : l''entraide est un échange.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ZA'), 'Zoulou', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Les mains se lavent l''une l''autre.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'L''eau lointaine n''éteint pas le feu d''ici.', 'Une aide trop éloignée ne sert à rien face à l''urgence ; il faut compter sur ce qui est à portée.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ZM'), 'Bemba', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'L''eau lointaine n''éteint pas le feu d''ici.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Les jeunes arbres qui poussent sont la forêt de demain.', 'Les enfants d''aujourd''hui formeront la société future ; il faut en prendre soin.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ZM'), 'Bemba', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Les jeunes arbres qui poussent sont la forêt de demain.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'La main qui donne reçoit en retour.', 'La générosité finit toujours par revenir vers celui qui sait donner.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ZM'), 'Bemba', '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La main qui donne reçoit en retour.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'Un seul pouce ne peut écraser un pou.', 'Certaines tâches exigent l''aide d''autrui : seul, on n''en vient jamais à bout.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ZW'), 'Shona', '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Un seul pouce ne peut écraser un pou.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'La chance ne se présente pas deux fois.', 'Une occasion favorable doit être saisie aussitôt, car elle ne revient pas.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ZW'), 'Ndebele', '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La chance ne se présente pas deux fois.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, pays_id, groupe_ethnique, couleur_fond, etat, cree_par)
SELECT 'proverbe_adage', 'La royauté n''est que rosée.', 'La richesse et le pouvoir sont passagers, comme la rosée qui s''évapore au matin.', (SELECT id FROM shared.pays WHERE code_iso2 = 'ZW'), 'Ndebele', '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La royauté n''est que rosée.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'J''ai appris que le courage n''était pas l''absence de peur, mais la victoire sur la peur.', 'Tiré de ses mémoires : 27 ans de prison lui ont appris que le courage consiste à dominer sa peur, non à l''ignorer.', 'Nelson Mandela', (SELECT id FROM shared.pays WHERE code_iso2 = 'ZA'), '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'J''ai appris que le courage n''était pas l''absence de peur, mais la victoire sur la peur.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Lorsque le peuple se met debout, l''impérialisme tremble.', 'Prononcé quelques mois avant son arrivée au pouvoir, dans un discours sur les « ennemis du peuple ».', 'Thomas Sankara', (SELECT id FROM shared.pays WHERE code_iso2 = 'BF'), '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Lorsque le peuple se met debout, l''impérialisme tremble.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Les révolutions sont faites par des hommes, par des hommes qui pensent en hommes d''action et agissent en hommes de pensée.', 'Le père de l''indépendance du Ghana y réclame une révolution qui unisse la réflexion et l''action.', 'Kwame Nkrumah', (SELECT id FROM shared.pays WHERE code_iso2 = 'GH'), '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Les révolutions sont faites par des hommes, par des hommes qui pensent en hommes d''action et agissent en hommes de pensée.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'L''indépendance du Congo marque un pas décisif vers la libération de tout le continent africain.', 'Dit le jour même de l''indépendance du Congo, devant le roi des Belges, dans un discours resté célèbre.', 'Patrice Lumumba', (SELECT id FROM shared.pays WHERE code_iso2 = 'CD'), '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'L''indépendance du Congo marque un pas décisif vers la libération de tout le continent africain.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Nous sommes les hommes de la danse, dont les pieds reprennent vigueur en frappant le sol dur.', 'Vers de « Prière aux masques » : le poète de la Négritude célèbre le rythme comme force vitale africaine.', 'Léopold Sédar Senghor', (SELECT id FROM shared.pays WHERE code_iso2 = 'SN'), '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Nous sommes les hommes de la danse, dont les pieds reprennent vigueur en frappant le sol dur.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'L''homme continue de mourir en tous ceux qui se taisent face à la tyrannie.', 'Écrit après sa détention pendant la guerre du Biafra : se taire devant l''oppression, c''est déjà y céder.', 'Wole Soyinka', (SELECT id FROM shared.pays WHERE code_iso2 = 'NG'), '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'L''homme continue de mourir en tous ceux qui se taisent face à la tyrannie.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Plus que jamais dans l''histoire humaine, nous partageons un destin commun. Nous ne pouvons le maîtriser que si nous l''affrontons ensemble.', 'Le secrétaire général de l''ONU salue l''an 2000 en rappelant pourquoi les nations ont besoin d''agir ensemble.', 'Kofi Annan', (SELECT id FROM shared.pays WHERE code_iso2 = 'GH'), '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Plus que jamais dans l''histoire humaine, nous partageons un destin commun. Nous ne pouvons le maîtriser que si nous l''affrontons ensemble.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'L''arme la plus puissante entre les mains de l''oppresseur, c''est l''esprit de l''opprimé.', 'Fondateur de la Conscience noire, il pensait que la libération politique passe d''abord par celle des esprits.', 'Steve Biko', (SELECT id FROM shared.pays WHERE code_iso2 = 'ZA'), '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'L''arme la plus puissante entre les mains de l''oppresseur, c''est l''esprit de l''opprimé.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Nous, en Afrique, n''avons pas plus besoin d''être « convertis » au socialisme que d''apprendre la démocratie. Tous deux sont enracinés dans notre passé.', 'Le premier président tanzanien fonde l''Ujamaa sur l''entraide des sociétés villageoises africaines.', 'Julius Nyerere', (SELECT id FROM shared.pays WHERE code_iso2 = 'TZ'), '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Nous, en Afrique, n''avons pas plus besoin d''être « convertis » au socialisme que d''apprendre la démocratie. Tous deux sont enracinés dans notre passé.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Une personne est une personne parce qu''elle reconnaît les autres comme des personnes.', 'Formulation de l''ubuntu, philosophie du lien qui guidera plus tard la Commission vérité et réconciliation.', 'Desmond Tutu', (SELECT id FROM shared.pays WHERE code_iso2 = 'ZA'), '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Une personne est une personne parce qu''elle reconnaît les autres comme des personnes.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Quelle différence entre un politicien qui dit que l''Afrique ne peut se passer de l''impérialisme et l''écrivain qui dit qu''elle ne peut se passer des langues européennes ?', 'Plaidoyer pour écrire en langues africaines ; l''auteur a lui-même abandonné l''anglais pour le gikuyu.', 'Ngũgĩ wa Thiong''o', (SELECT id FROM shared.pays WHERE code_iso2 = 'KE'), '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Quelle différence entre un politicien qui dit que l''Afrique ne peut se passer de l''impérialisme et l''écrivain qui dit qu''elle ne peut se passer des langues européennes ?' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Il fallait écrire les persécutions et les cruautés que l''autosatisfaction de nos dirigeants cherchait à effacer de notre mémoire.', 'Le Nobel 2021, né à Zanzibar, explique pourquoi il écrit : garder la mémoire de ce que le pouvoir voulait taire.', 'Abdulrazak Gurnah', (SELECT id FROM shared.pays WHERE code_iso2 = 'TZ'), '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Il fallait écrire les persécutions et les cruautés que l''autosatisfaction de nos dirigeants cherchait à effacer de notre mémoire.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Chez les Ibos, on tient en grande estime l''art de la conversation, et les proverbes sont l''huile de palme avec laquelle on accommode les mots.', 'Phrase célèbre du roman fondateur de la littérature africaine moderne, qui montre la place de l''oralité.', 'Chinua Achebe', (SELECT id FROM shared.pays WHERE code_iso2 = 'NG'), '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Chez les Ibos, on tient en grande estime l''art de la conversation, et les proverbes sont l''huile de palme avec laquelle on accommode les mots.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Un être humain vaut plus que tous les comptes en banque de la terre.', 'Dans ce roman du retour au pays, l''auteur de L''Enfant noir place la dignité humaine au-dessus de l''argent.', 'Camara Laye', (SELECT id FROM shared.pays WHERE code_iso2 = 'GN'), '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Un être humain vaut plus que tous les comptes en banque de la terre.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Là où il y a des humains, il y a histoire, avec ou sans écriture !', 'L''historien burkinabè défend l''histoire de l''Afrique, longtemps niée parce qu''elle était surtout orale.', 'Joseph Ki-Zerbo', (SELECT id FROM shared.pays WHERE code_iso2 = 'BF'), '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Là où il y a des humains, il y a histoire, avec ou sans écriture !' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Je pensais être exilé de mon pays. En revenant sur les traces de mon passé, j''ai compris que je l''étais de mon enfance.', 'Fin du roman inspiré de son enfance au Burundi, quittée à cause de la guerre : l''exil le plus dur est intérieur.', 'Gaël Faye', (SELECT id FROM shared.pays WHERE code_iso2 = 'BI'), '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Je pensais être exilé de mon pays. En revenant sur les traces de mon passé, j''ai compris que je l''étais de mon enfance.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Ce n''est pas en lui tenant les ailes qu''on aide un oiseau à voler. L''oiseau vole simplement parce qu''on l''a laissé être oiseau.', 'L''écrivain mozambicain parle de liberté : on aide quelqu''un à grandir en le laissant être lui-même.', 'Mia Couto', (SELECT id FROM shared.pays WHERE code_iso2 = 'MZ'), '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Ce n''est pas en lui tenant les ailes qu''on aide un oiseau à voler. L''oiseau vole simplement parce qu''on l''a laissé être oiseau.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Si la domination impérialiste a besoin de pratiquer l''oppression culturelle, la libération nationale est nécessairement un acte de culture.', 'Le leader de l''indépendance de Guinée-Bissau et du Cap-Vert voyait dans la culture le cœur de la lutte.', 'Amílcar Cabral', (SELECT id FROM shared.pays WHERE code_iso2 = 'GW'), '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Si la domination impérialiste a besoin de pratiquer l''oppression culturelle, la libération nationale est nécessairement un acte de culture.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Rien ne peut être accompli, nulle part et dans aucun domaine, sans une bonne organisation.', 'Écrit avant l''indépendance de la Zambie, dont il deviendra le premier président en 1964.', 'Kenneth Kaunda', (SELECT id FROM shared.pays WHERE code_iso2 = 'ZM'), '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Rien ne peut être accompli, nulle part et dans aucun domaine, sans une bonne organisation.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Beaucoup se demandent pourquoi un ancien footballeur brigue la présidence du pays, mais personne ne pose la question à un avocat ou à un homme d''affaires.', 'Seul Ballon d''or africain, il répond à ceux qui doutaient de lui ; il fut élu président du Liberia fin 2017.', 'George Weah', (SELECT id FROM shared.pays WHERE code_iso2 = 'LR'), '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Beaucoup se demandent pourquoi un ancien footballeur brigue la présidence du pays, mais personne ne pose la question à un avocat ou à un homme d''affaires.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Quelle musique est plus douce que les cris des enfants ?', 'Lawino, héroïne du poème, répond à son mari qui, devenu « moderne », se plaint du bruit des enfants.', 'Okot p''Bitek', (SELECT id FROM shared.pays WHERE code_iso2 = 'UG'), '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Quelle musique est plus douce que les cris des enfants ?' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Où finit la lumière de la lampe ? Où commence l''obscurité ? Et cela a-t-il de l''importance ?', 'Le romancier soudanais interroge la frontière, souvent floue, entre ce que l''on voit et ce qui reste caché.', 'Tayeb Salih', (SELECT id FROM shared.pays WHERE code_iso2 = 'SD'), '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Où finit la lumière de la lampe ? Où commence l''obscurité ? Et cela a-t-il de l''importance ?' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Si vous pensez petit, vous ne grandissez pas. Si vous pensez grand, vous grandissez. Mieux vaut essayer et échouer que ne jamais essayer.', 'L''industriel nigérian, première fortune d''Afrique, encourage les patrons africains à viser haut.', 'Aliko Dangote', (SELECT id FROM shared.pays WHERE code_iso2 = 'NG'), '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Si vous pensez petit, vous ne grandissez pas. Si vous pensez grand, vous grandissez. Mieux vaut essayer et échouer que ne jamais essayer.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Nous partageons tous une seule et même planète et nous formons une seule et même humanité.', 'La biologiste kényane, prix Nobel de la paix 2004, relie l''avenir de l''Afrique à celui de toute la Terre.', 'Wangari Maathai', (SELECT id FROM shared.pays WHERE code_iso2 = 'KE'), '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Nous partageons tous une seule et même planète et nous formons une seule et même humanité.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Je regarde une fourmi et je me vois : une Sud-Africaine de naissance, dotée d''une force bien plus grande que sa taille, pour supporter le poids du racisme.', '« Mama Africa », exilée trente ans pour avoir dénoncé l''apartheid, puise sa force dans une image modeste.', 'Miriam Makeba', (SELECT id FROM shared.pays WHERE code_iso2 = 'ZA'), '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Je regarde une fourmi et je me vois : une Sud-Africaine de naissance, dotée d''une force bien plus grande que sa taille, pour supporter le poids du racisme.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Aux filles et aux femmes du monde entier, je lancerais cette simple invitation : mes sœurs, mes filles, mes amies, trouvez votre voix !', 'Première femme élue à la tête d''un État africain, elle reçoit le Nobel de la paix 2011 pour les droits des femmes.', 'Ellen Johnson Sirleaf', (SELECT id FROM shared.pays WHERE code_iso2 = 'LR'), '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Aux filles et aux femmes du monde entier, je lancerais cette simple invitation : mes sœurs, mes filles, mes amies, trouvez votre voix !' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Les femmes sont celles qui portent le plus lourd fardeau. Nous sommes aussi celles qui prennent soin des sociétés.', 'Elle mena les femmes libériennes dont la mobilisation pacifique aida à mettre fin à la guerre civile en 2003.', 'Leymah Gbowee', (SELECT id FROM shared.pays WHERE code_iso2 = 'LR'), '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Les femmes sont celles qui portent le plus lourd fardeau. Nous sommes aussi celles qui prennent soin des sociétés.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'La vérité n''est pas toujours la beauté, mais la faim de vérité, elle, l''est.', 'La romancière sud-africaine, Nobel 1991, a consacré son œuvre à dire la vérité de l''apartheid.', 'Nadine Gordimer', (SELECT id FROM shared.pays WHERE code_iso2 = 'ZA'), '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La vérité n''est pas toujours la beauté, mais la faim de vérité, elle, l''est.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'L''amour est si puissant, c''est comme des fleurs invisibles sous vos pieds quand vous marchez.', 'Née en Afrique du Sud, réfugiée au Botswana, elle signe un roman sur la folie et la guérison.', 'Bessie Head', (SELECT id FROM shared.pays WHERE code_iso2 = 'BW'), '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'L''amour est si puissant, c''est comme des fleurs invisibles sous vos pieds quand vous marchez.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Dieu, quand créeras-tu une femme qui s''accomplisse en elle-même, un être humain à part entière, l''appendice de personne ?', 'Prière de Nnu Ego, héroïne qui a tout sacrifié à ses enfants : une critique du sort fait aux mères.', 'Buchi Emecheta', (SELECT id FROM shared.pays WHERE code_iso2 = 'NG'), '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Dieu, quand créeras-tu une femme qui s''accomplisse en elle-même, un être humain à part entière, l''appendice de personne ?' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'La meilleure façon d''aiguiser un couteau n''est pas d''en affûter un seul côté. Et l''on ne résout pas une devinette en n''en regardant qu''un bout.', 'Proverbe de sa première pièce : pour comprendre une situation, il faut en considérer toutes les faces.', 'Ama Ata Aidoo', (SELECT id FROM shared.pays WHERE code_iso2 = 'GH'), '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La meilleure façon d''aiguiser un couteau n''est pas d''en affûter un seul côté. Et l''on ne résout pas une devinette en n''en regardant qu''un bout.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Les femmes ont fait beaucoup de chemin en cinquante ans. Elles l''ont fait en grande partie malgré l''attitude des hommes de pouvoir, et non grâce à elle.', 'Ancienne ministre de l''Éducation du Mozambique, militante des droits des femmes et des enfants.', 'Graça Machel', (SELECT id FROM shared.pays WHERE code_iso2 = 'MZ'), '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Les femmes ont fait beaucoup de chemin en cinquante ans. Elles l''ont fait en grande partie malgré l''attitude des hommes de pouvoir, et non grâce à elle.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Quand ta situation est sans espoir, tout ce que tu peux faire, c''est renverser le monde, le transformer selon tes désirs et le recréer.', 'Souvenirs d''une enfance dans un harem de Fès : l''imagination comme première forme de liberté.', 'Fatima Mernissi', (SELECT id FROM shared.pays WHERE code_iso2 = 'MA'), '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Quand ta situation est sans espoir, tout ce que tu peux faire, c''est renverser le monde, le transformer selon tes désirs et le recréer.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Il fallait connaître les faits si l''on voulait un jour trouver les solutions.', 'Parole de Nyasha, jeune fille révoltée d''un roman majeur sur l''éducation des filles au Zimbabwe colonial.', 'Tsitsi Dangarembga', (SELECT id FROM shared.pays WHERE code_iso2 = 'ZW'), '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Il fallait connaître les faits si l''on voulait un jour trouver les solutions.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'L''histoire unique crée des stéréotypes, et le problème des stéréotypes n''est pas qu''ils sont inexacts, c''est qu''ils sont incomplets.', 'Conférence très vue où elle montre qu''un seul récit sur un peuple ou un continent finit par le réduire.', 'Chimamanda Ngozi Adichie', (SELECT id FROM shared.pays WHERE code_iso2 = 'NG'), '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'L''histoire unique crée des stéréotypes, et le problème des stéréotypes n''est pas qu''ils sont inexacts, c''est qu''ils sont incomplets.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'La culture ne crée pas les gens. Les gens créent la culture.', 'Tiré de son essai sur le féminisme : une culture peut changer, car ce sont les gens qui la font.', 'Chimamanda Ngozi Adichie', (SELECT id FROM shared.pays WHERE code_iso2 = 'NG'), '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La culture ne crée pas les gens. Les gens créent la culture.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'La vie est très dure. Les seuls qui vivent vraiment sont ceux qui sont plus durs que la vie elle-même.', 'Roman inspiré d''une détenue rencontrée par la psychiatre et féministe égyptienne, en prison au Caire.', 'Nawal El Saadawi', (SELECT id FROM shared.pays WHERE code_iso2 = 'EG'), '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La vie est très dure. Les seuls qui vivent vraiment sont ceux qui sont plus durs que la vie elle-même.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'La femme est la racine première, fondamentale de la nation, où se greffe tout apport, d''où part aussi toute floraison.', 'Dans ce roman épistolaire, la narratrice défend le rôle central des femmes dans le Sénégal indépendant.', 'Mariama Bâ', (SELECT id FROM shared.pays WHERE code_iso2 = 'SN'), '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'La femme est la racine première, fondamentale de la nation, où se greffe tout apport, d''où part aussi toute floraison.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Il n''y a pas de fatalité de la pauvreté là où sont des hommes et des femmes déterminés.', 'Roman du retour au pays : l''héroïne choisit de bâtir son avenir en cultivant la terre sénégalaise.', 'Aminata Sow Fall', (SELECT id FROM shared.pays WHERE code_iso2 = 'SN'), '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Il n''y a pas de fatalité de la pauvreté là où sont des hommes et des femmes déterminés.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'N''oublie jamais ! Mets-toi toujours à la place de l''autre ! Renverse toujours la situation, avant de juger, de décider !', 'Première écrivaine du Maghreb élue à l''Académie française, elle prône ici l''empathie avant le jugement.', 'Assia Djebar', (SELECT id FROM shared.pays WHERE code_iso2 = 'DZ'), '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'N''oublie jamais ! Mets-toi toujours à la place de l''autre ! Renverse toujours la situation, avant de juger, de décider !' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Chaque fois qu''on se fait juge, on est aussi l''accusé.', 'La romancière camerounaise rappelle que juger les autres revient aussi à révéler ce que l''on est.', 'Calixthe Beyala', (SELECT id FROM shared.pays WHERE code_iso2 = 'CM'), '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Chaque fois qu''on se fait juge, on est aussi l''accusé.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Révéler son nom à quelqu''un, c''est lui confier une part précieuse de soi-même, se dénuder devant lui.', 'Roman sur la traite vue depuis l''Afrique, où le nom porte l''identité et la mémoire d''une personne.', 'Léonora Miano', (SELECT id FROM shared.pays WHERE code_iso2 = 'CM'), '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Révéler son nom à quelqu''un, c''est lui confier une part précieuse de soi-même, se dénuder devant lui.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Il faut semer la graine du savoir partout où elle est susceptible de pousser.', 'Roman entre la France et l''île sénégalaise de Niodior, où l''école ouvre à la narratrice un autre destin.', 'Fatou Diome', (SELECT id FROM shared.pays WHERE code_iso2 = 'SN'), '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Il faut semer la graine du savoir partout où elle est susceptible de pousser.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Se souvenir. Témoigner. C''est ce qui nous reste pour combattre le passé et restaurer notre humanité.', 'Écrit après des voyages au Rwanda, quelques années après le génocide des Tutsi de 1994.', 'Véronique Tadjo', (SELECT id FROM shared.pays WHERE code_iso2 = 'CI'), '#2D5A27', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Se souvenir. Témoigner. C''est ce qui nous reste pour combattre le passé et restaurer notre humanité.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Si, comme le soulignent les rescapés, les Rwandais ne veulent être otages de leur passé, il n''est pas non plus question de l''oublier.', 'Rescapée dont la famille fut tuée en 1994, elle écrit pour que la mémoire des victimes ne s''efface pas.', 'Scholastique Mukasonga', (SELECT id FROM shared.pays WHERE code_iso2 = 'RW'), '#1E3A5F', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Si, comme le soulignent les rescapés, les Rwandais ne veulent être otages de leur passé, il n''est pas non plus question de l''oublier.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'Quand on est engagé, le silence n''est pas une option : lorsqu''on se tait, les injustices continuent.', 'La chanteuse béninoise, ambassadrice de l''UNICEF, explique pourquoi musique et engagement sont liés.', 'Angélique Kidjo', (SELECT id FROM shared.pays WHERE code_iso2 = 'BJ'), '#6B2C5B', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'Quand on est engagé, le silence n''est pas une option : lorsqu''on se tait, les injustices continuent.' AND c.deleted_at IS NULL);

INSERT INTO culture.codimoi (type, contenu, explication, nom_auteur_originel, pays_id, couleur_fond, etat, cree_par)
SELECT 'citation', 'De livre en livre, j''ai l''impression de n''écrire que le même roman, celui de la condition féminine.', 'La romancière mauricienne résume le fil de son œuvre, consacrée au corps et à la voix des femmes.', 'Ananda Devi', (SELECT id FROM shared.pays WHERE code_iso2 = 'MU'), '#8B4513', 'publie', auteur.id
  FROM auteur WHERE NOT EXISTS (SELECT 1 FROM culture.codimoi c WHERE c.contenu = 'De livre en livre, j''ai l''impression de n''écrire que le même roman, celui de la condition féminine.' AND c.deleted_at IS NULL);

COMMIT;
