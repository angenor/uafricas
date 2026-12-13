-- ============================================================================
--  CONTENU — Contes du terroir : cases illustrées (format webtoon)
-- ============================================================================
--
--  GÉNÉRÉ par seeds/outils/generer_026_contes_cases.py (dessins dans
--  contes_cases_dessin.py) : ne pas éditer à la main.
--
--  41 cases, une par fragment de narration des 3 contes de départ
--  (seed 020). Dessins réalisés pour UAfricas, CC BY-SA 4.0, sans aucun mot :
--  le texte reste celui des fragments relus. Les SVG sont servis par le
--  frontend sous /medias-contes/<conte>/cases/ : redéployer le frontend.
--
--  Suppose la migration 66 et le seed 020. Rejouable : les cases de ces
--  contes sont remplacées.
-- ============================================================================

BEGIN;

CREATE TEMP TABLE cases_026 (slug TEXT, scene INT, fragment INT, url TEXT, largeur INT, hauteur INT, alt TEXT) ON COMMIT DROP;
INSERT INTO cases_026 VALUES
  ('anansi-et-les-histoires-du-dieu-du-ciel', 1, 1, '/medias-contes/anansi-et-les-histoires-du-dieu-du-ciel/cases/s1-f1.svg', 800, 500, 'Le soir sur un village akan : des villageois assis en silence devant leurs cases. Tout là-haut, sur un nuage, le dieu du ciel garde près de lui un coffre d''or qui rayonne.'),
  ('anansi-et-les-histoires-du-dieu-du-ciel', 1, 2, '/medias-contes/anansi-et-les-histoires-du-dieu-du-ciel/cases/s1-f2.svg', 800, 1143, 'Contre-plongée : Anansi, petite araignée à l''écharpe de kente, grimpe le long de son fil vers le dieu du ciel, penché au bord d''un nuage, qui le regarde, étonné.'),
  ('anansi-et-les-histoires-du-dieu-du-ciel', 2, 1, '/medias-contes/anansi-et-les-histoires-du-dieu-du-ciel/cases/s2-f1.svg', 800, 554, 'Le dieu du ciel, drapé de kente et un bandeau d''or au front, montre de la main trois anciens repartis tête basse : les grandes villes n''ont pas pu payer.'),
  ('anansi-et-les-histoires-du-dieu-du-ciel', 2, 2, '/medias-contes/anansi-et-les-histoires-du-dieu-du-ciel/cases/s2-f2.svg', 800, 514, 'Le dieu du ciel lève la main et fixe son prix. Au-dessus d''Anansi, qui transpire, une bulle montre ce qu''il faut rapporter : un python, un léopard, une petite fée et des frelons.'),
  ('anansi-et-les-histoires-du-dieu-du-ciel', 2, 3, '/medias-contes/anansi-et-les-histoires-du-dieu-du-ciel/cases/s2-f3.svg', 800, 500, 'Anansi se dresse, une patte levée, sûr de lui ; derrière lui des traits de lumière. Le dieu du ciel sourit.'),
  ('anansi-et-les-histoires-du-dieu-du-ciel', 3, 1, '/medias-contes/anansi-et-les-histoires-du-dieu-du-ciel/cases/s3-f1.svg', 800, 545, 'Devant la case, Aso, foulard orange et pagne indigo à pois, lève le doigt pour donner son conseil ; à ses pieds, une branche de palmier et une liane. Anansi l''écoute.'),
  ('anansi-et-les-histoires-du-dieu-du-ciel', 3, 2, '/medias-contes/anansi-et-les-histoires-du-dieu-du-ciel/cases/s3-f2.svg', 800, 500, 'Anansi marche en portant la longue branche de palmier et se dispute tout seul, la bouche grande ouverte. Dans l''arbre, le python sort la tête, intrigué.'),
  ('anansi-et-les-histoires-du-dieu-du-ciel', 3, 3, '/medias-contes/anansi-et-les-histoires-du-dieu-du-ciel/cases/s3-f3.svg', 800, 284, 'Le python s''est étendu de tout son long contre la branche pour prouver sa taille ; Anansi, riant, l''y ficelle avec la liane d''un bout à l''autre.'),
  ('anansi-et-les-histoires-du-dieu-du-ciel', 4, 1, '/medias-contes/anansi-et-les-histoires-du-dieu-du-ciel/cases/s4-f1.svg', 800, 509, 'Sous une feuille de bananier posée sur sa tête, Anansi tout mouillé asperge d''eau le nid des frelons accroché à l''arbre : on dirait qu''il pleut.'),
  ('anansi-et-les-histoires-du-dieu-du-ciel', 4, 2, '/medias-contes/anansi-et-les-histoires-du-dieu-du-ciel/cases/s4-f2.svg', 800, 545, 'Une file de frelons quitte le nid et plonge dans la calebasse ouverte, au pied d''Anansi qui rit en tenant le couvercle de feuilles prêt à la refermer.'),
  ('anansi-et-les-histoires-du-dieu-du-ciel', 5, 1, '/medias-contes/anansi-et-les-histoires-du-dieu-du-ciel/cases/s5-f1.svg', 800, 509, 'La nuit, au clair de lune : Anansi a creusé une fosse profonde sur le chemin du léopard et l''a recouverte de branchages.'),
  ('anansi-et-les-histoires-du-dieu-du-ciel', 5, 2, '/medias-contes/anansi-et-les-histoires-du-dieu-du-ciel/cases/s5-f2.svg', 800, 509, 'Au matin, le léopard furieux sort la tête de la fosse ; au bord, Anansi lui tend deux bâtons pour l''aider à remonter.'),
  ('anansi-et-les-histoires-du-dieu-du-ciel', 6, 1, '/medias-contes/anansi-et-les-histoires-du-dieu-du-ciel/cases/s6-f1.svg', 800, 467, 'Sous le grand arbre odum, Anansi pose une poupée de bois luisante de sève, un bol d''igname écrasée à la main. Plus loin, une petite fée de la forêt, jupe de feuilles, observe.'),
  ('anansi-et-les-histoires-du-dieu-du-ciel', 6, 2, '/medias-contes/anansi-et-les-histoires-du-dieu-du-ciel/cases/s6-f2.svg', 800, 500, 'La fée a frappé la poupée : ses mains restent collées à la sève. Caché derrière un bananier, Anansi rit.'),
  ('anansi-et-les-histoires-du-dieu-du-ciel', 6, 3, '/medias-contes/anansi-et-les-histoires-du-dieu-du-ciel/cases/s6-f3.svg', 800, 500, 'L''assemblée du ciel : entouré des anciens, le dieu du ciel ouvre les bras. Devant lui, Anansi a apporté le python ficelé, le léopard, la calebasse des frelons et la fée. Le coffre des histoires rayonne au-dessus d''eux.'),
  ('le-singe-et-le-requin', 1, 1, '/medias-contes/le-singe-et-le-requin/cases/s1-f1.svg', 800, 501, 'Un figuier penche au-dessus de la mer ; le singe est assis sur sa branche. Dessous, la tête d''un requin sort de l''eau.'),
  ('le-singe-et-le-requin', 1, 2, '/medias-contes/le-singe-et-le-requin/cases/s1-f2.svg', 800, 711, 'Le singe lance des figues mûres au requin, qui les attrape en souriant : deux amis.'),
  ('le-singe-et-le-requin', 2, 1, '/medias-contes/le-singe-et-le-requin/cases/s2-f1.svg', 800, 618, 'Le requin, la gueule ouverte, invite le singe à monter sur son dos ; le singe, qui ne sait pas nager, sursaute.'),
  ('le-singe-et-le-requin', 2, 2, '/medias-contes/le-singe-et-le-requin/cases/s2-f2.svg', 800, 350, 'En pleine mer, le singe est assis sur le dos du requin qui file vers le large ; la côte et le figuier ne sont plus qu''un point.'),
  ('le-singe-et-le-requin', 3, 1, '/medias-contes/le-singe-et-le-requin/cases/s3-f1.svg', 800, 500, 'Au large, le requin se retourne avec un sourire plein de dents. Dans sa bulle : un cœur et une couronne, le remède du sultan. Le singe écarquille les yeux.'),
  ('le-singe-et-le-requin', 3, 2, '/medias-contes/le-singe-et-le-requin/cases/s3-f2.svg', 800, 756, 'Gros plan sur le singe, calme et malin, qui désigne la côte : dans sa bulle, un cœur suspendu dans les branches de son figuier.'),
  ('le-singe-et-le-requin', 4, 1, '/medias-contes/le-singe-et-le-requin/cases/s4-f1.svg', 800, 889, 'Le soir : tout en haut du figuier, le singe s''est agrippé à la plus haute branche. Le requin, tout petit dans l''eau, attend.'),
  ('le-singe-et-le-requin', 4, 2, '/medias-contes/le-singe-et-le-requin/cases/s4-f2.svg', 800, 560, 'Le requin, impatient, appelle vers la cime en ouvrant grand la gueule.'),
  ('le-singe-et-le-requin', 4, 3, '/medias-contes/le-singe-et-le-requin/cases/s4-f3.svg', 800, 711, 'Le singe, accroché à sa branche, rit en regardant en bas. Dans sa bulle, un âne.'),
  ('le-singe-et-le-requin', 5, 1, '/medias-contes/le-singe-et-le-requin/cases/s5-f1.svg', 800, 500, 'Dans la forêt, un lion amaigri est couché, malade. Le lièvre lui parle en montrant un âne bien gras qui broute plus loin.'),
  ('le-singe-et-le-requin', 5, 2, '/medias-contes/le-singe-et-le-requin/cases/s5-f2.svg', 800, 492, 'Le lion réclame en grondant ; le lièvre, l''air innocent, hausse les épaules. Dans sa bulle, un âne barré : il n''avait ni cœur ni oreilles.'),
  ('le-singe-et-le-requin', 6, 1, '/medias-contes/le-singe-et-le-requin/cases/s6-f1.svg', 800, 600, 'La nuit, sous la lune : le singe, sur sa branche, lève la main pour dire adieu au requin.'),
  ('le-singe-et-le-requin', 6, 2, '/medias-contes/le-singe-et-le-requin/cases/s6-f2.svg', 800, 350, 'Le requin s''éloigne seul vers le large, sous la lune, sans cœur de singe pour son sultan.'),
  ('unanana-et-l-elephant', 1, 1, '/medias-contes/unanana-et-l-elephant/cases/s1-f1.svg', 800, 502, 'Devant sa case au bord d''un chemin, Unanana, coiffée du large chapeau rouge des femmes mariées zouloues, part chercher du bois. Une petite fille garde ses deux enfants.'),
  ('unanana-et-l-elephant', 1, 2, '/medias-contes/unanana-et-l-elephant/cases/s1-f2.svg', 800, 499, 'Les bêtes passent sur le chemin, une chèvre puis un lièvre, et s''arrêtent devant les enfants ; la petite fille les leur montre.'),
  ('unanana-et-l-elephant', 2, 1, '/medias-contes/unanana-et-l-elephant/cases/s2-f1.svg', 800, 727, 'Contre-plongée : un éléphant immense, à une seule défense, se dresse au-dessus de la petite fille terrifiée ; les enfants ont disparu.'),
  ('unanana-et-l-elephant', 2, 2, '/medias-contes/unanana-et-l-elephant/cases/s2-f2.svg', 800, 640, 'Unanana revient, un fagot de bois sur la tête ; la petite fille, en larmes, lui raconte tout. Unanana reste saisie.'),
  ('unanana-et-l-elephant', 3, 1, '/medias-contes/unanana-et-l-elephant/cases/s3-f1.svg', 800, 500, 'Unanana marche à grands pas sur le chemin, un grand couteau à la main ; elle interroge une chèvre qui la regarde, surprise.'),
  ('unanana-et-l-elephant', 3, 2, '/medias-contes/unanana-et-l-elephant/cases/s3-f2.svg', 800, 350, 'Plan large : sous de grands arbres, un lieu semé de pierres blanches. Unanana arrive, toute petite.'),
  ('unanana-et-l-elephant', 4, 1, '/medias-contes/unanana-et-l-elephant/cases/s4-f1.svg', 800, 615, 'L''éléphant à une défense se penche, la trompe tendue, et avale Unanana qui tient encore son couteau.'),
  ('unanana-et-l-elephant', 4, 2, '/medias-contes/unanana-et-l-elephant/cases/s4-f2.svg', 800, 465, 'Dans le ventre de l''éléphant, sous une voûte de chair, s''étend tout un pays : des collines, une rivière, des cases, du bétail. Unanana y retrouve ses deux enfants, affamés.'),
  ('unanana-et-l-elephant', 4, 3, '/medias-contes/unanana-et-l-elephant/cases/s4-f3.svg', 800, 467, 'Unanana a allumé un feu dans le ventre de l''éléphant et y fait griller des morceaux de viande ; les enfants et les autres prisonniers mangent enfin.'),
  ('unanana-et-l-elephant', 5, 1, '/medias-contes/unanana-et-l-elephant/cases/s5-f1.svg', 800, 500, 'Au crépuscule, l''éléphant malade s''est couché ; les autres bêtes, un lion et un lièvre, le regardent sans pouvoir l''aider.'),
  ('unanana-et-l-elephant', 5, 2, '/medias-contes/unanana-et-l-elephant/cases/s5-f2.svg', 800, 427, 'Unanana est sortie de l''éléphant par le passage ouvert au couteau, ses enfants avec elle ; derrière eux sortent une vache, une chèvre et un chien, dans un éclat de lumière.'),
  ('unanana-et-l-elephant', 6, 1, '/medias-contes/unanana-et-l-elephant/cases/s6-f1.svg', 800, 492, 'Les gens délivrés remercient Unanana et lui donnent des vaches, des chèvres et des moutons.'),
  ('unanana-et-l-elephant', 6, 2, '/medias-contes/unanana-et-l-elephant/cases/s6-f2.svg', 800, 533, 'Le soir, devant sa case, Unanana serre ses deux enfants contre elle ; la petite fille accourt, les bras ouverts, folle de joie.');

DO $$
DECLARE n INT;
BEGIN
  SELECT count(*) INTO n FROM cases_026 v
   WHERE NOT EXISTS (
     SELECT 1 FROM jeu.conte c
       JOIN jeu.scene_conte s ON s.conte_id = c.id AND s.ordre = v.scene AND s.deleted_at IS NULL
       JOIN jeu.fragment_conte f ON f.scene_id = s.id AND f.ordre = v.fragment
      WHERE c.slug = v.slug AND c.deleted_at IS NULL);
  IF n > 0 THEN
    RAISE EXCEPTION '% case(s) sans fragment : appliquer d''abord le seed 020', n;
  END IF;
END $$;

DELETE FROM jeu.case_conte cc
 USING jeu.scene_conte s, jeu.conte c
 WHERE cc.scene_id = s.id AND s.conte_id = c.id AND c.slug IN ('anansi-et-les-histoires-du-dieu-du-ciel', 'le-singe-et-le-requin', 'unanana-et-l-elephant');

INSERT INTO jeu.case_conte (scene_id, fragment_ordre, ordre, image_url, largeur, hauteur, texte_alternatif, credit_auteur, licence)
SELECT s.id, v.fragment, 1, v.url, v.largeur, v.hauteur, v.alt, 'UAfricas (dessins réalisés pour la plateforme)', 'cc_by_sa'
  FROM cases_026 v
  JOIN jeu.conte c ON c.slug = v.slug AND c.deleted_at IS NULL
  JOIN jeu.scene_conte s ON s.conte_id = c.id AND s.ordre = v.scene AND s.deleted_at IS NULL;

DO $$
DECLARE n INT;
BEGIN
  SELECT count(*) INTO n FROM jeu.case_conte;
  RAISE NOTICE '% case(s) illustrée(s) en base', n;
END $$;

COMMIT;
