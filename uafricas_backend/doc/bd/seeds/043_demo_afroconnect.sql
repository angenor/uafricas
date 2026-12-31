-- ════════════════════════════════════════════════════════════════════
-- 043_demo_afroconnect.sql — Les vingt avis de la maquette d'Afroconnect
-- ════════════════════════════════════════════════════════════════════
--  Accord du 2026-12-31. Personnes INVENTÉES (Bouillons/afroconnect-v1).
--  Tout est noté dans demo_fil.ligne : 043_demo_afroconnect_retirer.sql les
--  enlève seuls, 030_demo_fil_retirer.sql les enlève avec le reste.
--
--  Un vrai membre ne doit jamais recevoir une fausse piste : le lieu et la
--  ville vont dans ecole_rencontre et ville_rencontre, que la page affiche et
--  cherche mais que le rapprochement ne note pas (50 points au plus pour un
--  seuil de 60 ; une rencontre ne se compare pas). Ne pas les déplacer dans
--  ecole, ville ou localite_rencontre, ni ajouter de seconde année.
--
--  Auteurs sans mot de passe connu et 'suspendu' : absents de l'annuaire.
--  Aucune question secrète. Rejouable. Suppose 121 et le seed 030.
-- ════════════════════════════════════════════════════════════════════
BEGIN;
CREATE TEMP TABLE d (n INT, cle TEXT, nom TEXT, lien TEXT, lieu TEXT, ville TEXT, iso TEXT, an INT, par TEXT, mots TEXT, comment TEXT, detail TEXT, portrait JSONB, decor TEXT) ON COMMIT DROP;
INSERT INTO d VALUES
(1,'joseph','Joseph','collegues','Port de Douala','Douala','CM',2003,'Samuel','Tes blagues avant la prise de service me manquent.','La même équipe de nuit.',NULL,'{"s":0,"h":9,"t":2,"f":3,"c":3,"m":1,"b":1}',NULL),
(2,'tante-rose','Tante Rose','voisins','Quartier Ouakam','Dakar','SN',1987,'Ibrahima','Le thiakry du vendredi, c’était vous.','Elle nourrissait toute la rue.','Un rire qu’on entendait de loin.','{"s":1,"h":4,"t":4,"f":1,"c":2,"n":1,"d":2,"m":1,"e":1}',NULL),
(3,'dandara','Dandara','coequipiers','Cercle de capoeira du Pelourinho','Salvador','BR',2004,'Luana','Tu m’as appris à tomber sans avoir peur.',NULL,NULL,'{"s":2,"h":1,"t":4,"f":1,"c":2,"m":1,"e":1,"n":1}',NULL),
(4,'amina','Amina','amis','Vieille ville','Mombasa','KE',1999,'Zawadi','On regardait les bateaux jusqu’au soir.',NULL,NULL,'{"s":3,"h":8,"t":1,"f":2,"c":1,"d":9,"m":0}',NULL),
(5,'thermos','La dame au thermos','bienfaiteurs','Gare routière de Bamako','Bamako','ML',2012,'Adama','J’avais faim, j’avais peur. Vous avez partagé votre thé et votre pain. Merci.',NULL,NULL,'{"s":1,"h":8,"t":0,"f":0,"c":1,"m":1}',NULL),
(6,'kwame','Kwame','camarades','Université de Kumasi','Kumasi','GH',2008,'Esi','Tu m’as prêté ton livre. Je l’ai toujours.',NULL,NULL,'{"s":0,"h":5,"t":4,"f":4,"c":0,"m":1,"l":1}',NULL),
(7,'livre-jaune','Vous, au livre jaune','rencontres','Gare de Casablanca','Casablanca','MA',2018,'Un voyageur','Nous lisions le même roman, chacun d’un côté du quai. Votre train est parti avant que je parle.','Un soir de juin, vers 18 h.',NULL,NULL,'rails'),
(8,'lucie','Lucie','famille','Bourg de Jacmel','Jacmel','HT',1991,'Marc','Petite sœur, je n’ai jamais cessé de chercher.',NULL,NULL,'{"s":2,"h":2,"t":3,"f":0,"c":2,"m":0,"e":1}',NULL),
(9,'papa-sow','Vieux Sow','bienfaiteurs','Marché de Kaolack','Kaolack','SN',1979,'Moussa','Votre atelier m’a appris mon métier.',NULL,NULL,'{"s":0,"h":6,"t":3,"f":5,"c":1,"d":8,"m":0,"b":1,"w":1}',NULL),
(10,'marcus','Marcus','camarades','Université de La Nouvelle-Orléans','La Nouvelle-Orléans','US',1999,'Aïcha','Tu voulais voir Dakar. Je t’y attends toujours.',NULL,NULL,'{"s":0,"h":9,"t":1,"f":4,"c":3,"m":1,"b":1}',NULL),
(11,'nadege','Nadège','collegues','Hôpital de Lubumbashi','Lubumbashi','CD',2011,'Grâce','Nos gardes de nuit, notre thé trop sucré.',NULL,NULL,'{"s":1,"h":7,"t":1,"f":3,"c":1,"n":1,"m":1,"e":1}',NULL),
(12,'tiago','Tiago','amis','Quartier de Ribeira','Praia','CV',2001,'Nelson','Le plus beau but de ma vie, c’est ta passe.',NULL,NULL,'{"s":3,"h":10,"t":5,"f":1,"c":2,"d":6,"m":1}',NULL),
(13,'mama-ines','Maman Inès','famille','Rue du marché','Pointe-à-Pitre','GP',1984,'Solange','Ta berceuse, je la chante à mes enfants.',NULL,NULL,'{"s":2,"h":11,"t":0,"f":2,"c":0,"d":0,"m":1,"w":1,"l":1}',NULL),
(14,'tsion','Tsion','camarades','Lycée d’Addis-Abeba','Addis-Abeba','ET',1996,'Hana','Tu dessinais des oiseaux dans tous mes cahiers.',NULL,NULL,'{"s":3,"h":1,"t":5,"f":0,"c":1,"n":1,"m":0,"e":1}',NULL),
(15,'parapluie','Vous, sous le même auvent','rencontres','Marché de Kimironko','Kigali','RW',2022,'Une passante','Il pleuvait. Nous avons ri de la même chose, puis la pluie a cessé.','Un samedi matin de pluie.',NULL,NULL,'marche'),
(16,'rado','Rado','collegues','Gare de Toamasina','Toamasina','MG',2005,'Hery','On attendait toujours le même train en retard.',NULL,NULL,'{"s":4,"h":0,"t":2,"f":5,"c":3,"d":7,"m":1,"l":1}',NULL),
(17,'benedicte','Bénédicte','coequipiers','Chorale Saint-Michel','Cotonou','BJ',1998,'Rodrigue','Votre voix portait toute la chorale.',NULL,NULL,'{"s":0,"h":4,"t":2,"f":0,"c":2,"d":11,"m":1,"e":1,"n":1}',NULL),
(18,'sipho','Sipho','voyageurs','Train de nuit pour Durban','Durban','ZA',1995,'Lerato','Une nuit entière à refaire le monde, et pas une adresse.',NULL,NULL,'{"s":0,"h":10,"t":5,"f":3,"c":3,"d":7,"m":1}',NULL),
(19,'zabeth','La lignée de Man Zabeth','racines','Basse-Terre','Basse-Terre','GP',1930,'Solène','Dans ma famille, on se transmet une berceuse et un prénom, Kossi. D’où venons-nous ?',NULL,NULL,'{"s":1,"h":4,"t":0,"f":5,"c":0,"d":13,"m":0,"e":1}',NULL);

INSERT INTO iam.utilisateur (id, nom, prenom, email, mot_de_passe_hash, etat, email_verifie, est_trouvable, langue_preferee)
SELECT demo_fil.id('membre:afc-' || cle), 'Démonstration', par, 'afc-' || cle || '@demo.africans-world.org',
       '$2b$12$Qm8rT1vXy3ZpL0aKcN5eJ.w7HdUfGsBiRo4Vt6Ye9Ex2Mn1Pq8Lk.', 'suspendu', FALSE, FALSE, 'fr' FROM d
ON CONFLICT (id) DO NOTHING;
INSERT INTO demo_fil.ligne SELECT 'iam.utilisateur', demo_fil.id('membre:afc-' || cle) FROM d ON CONFLICT DO NOTHING;

INSERT INTO retrouve_amis.avis_recherche (id, auteur_id, nature, titre, nom_recherche, prenom_recherche, lien, portrait, decor, ecole_rencontre, ville_rencontre,
       pays_id, periode_debut, description, comment_connu, description_physique, etat, est_public, slug, created_at, date_publication_publique, nouvelles_at)
SELECT demo_fil.id('avis:afc-' || cle), demo_fil.id('membre:afc-' || cle), x.nature, CASE WHEN x.nature <> 'recherche' THEN nom END, nom,
       CASE WHEN x.nature = 'recherche' THEN nom END, lien, portrait, decor, lieu, ville, demo_fil.pays(iso), an, mots, comment, detail,
       'actif', TRUE, 'avis-' || cle, NOW() - make_interval(days => n * 3, hours => n * 5), NOW() - make_interval(days => n * 3, hours => n * 5), NOW()
  FROM d, LATERAL (SELECT CASE WHEN cle = 'thermos' THEN 'merci' WHEN lien = 'rencontres' THEN 'rencontre' ELSE 'recherche' END AS nature) x
ON CONFLICT (id) DO UPDATE SET nouvelles_at = NOW(), relance_at = NULL;
INSERT INTO demo_fil.ligne SELECT 'retrouve_amis.avis_recherche', demo_fil.id('avis:afc-' || cle) FROM d ON CONFLICT DO NOTHING;

-- Le vingtième : Mariama (seed 030) reçoit le portrait de la maquette.
UPDATE retrouve_amis.avis_recherche SET portrait = '{"s":1,"h":3,"t":0,"f":0,"c":0,"n":1,"d":1,"m":1,"e":1}', lien = 'camarades'
 WHERE id = demo_fil.id('avis:f1') AND portrait IS NULL;
COMMIT;
