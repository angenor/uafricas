-- ============================================================================
--  LOCAL SEULEMENT — visite d'essai (feature 023, tâche T010)
-- ============================================================================
--  Jetable : sert à développer le parcours membre avant le contenu définitif
--  (seed 015). À supprimer avec T031. Idempotent, aucun UUID en dur.
--
--  Suppose : migration 47, seed 014 appliqué et copié (medias-libres), site
--  « Île de Gorée » présent, et le panorama copié à la main :
--    cp uafricas_frontend/public/medias-jeu/panoramas/sn-plage-ouakam.jpg \
--       uafricas_backend/uploads/jeu/visites/essai-ouakam.jpg
-- ============================================================================
BEGIN;

INSERT INTO jeu.visite (site_touristique_id, slug, titre, accroche, introduction, duree_minutes, difficulte, etat, publie_at, vignette_url)
SELECT s.id, 'essai-presqu-ile-du-cap-vert', 'Essai : la presqu''île du Cap-Vert',
       'Gorée, le lac Rose et la corniche de Ouakam, en trois arrêts.',
       'Bienvenue ! Je suis ton griot. Aujourd''hui, nous partons de Dakar : une île chargée de mémoire, un lac couleur de corail, puis la corniche. Ouvre l''œil : à chaque arrêt, je te demanderai de retrouver des détails.',
       6, 1, 'publiee', NOW(), '/uploads/jeu/medias-libres/a143f021-be37-5e02-b1c1-177af2b1bff6.jpg'
  FROM country_profile.site_touristique s
 WHERE s.nom = 'Île de Gorée'
   AND NOT EXISTS (SELECT 1 FROM jeu.visite v WHERE v.slug = 'essai-presqu-ile-du-cap-vert');

WITH v AS (SELECT id FROM jeu.visite WHERE slug = 'essai-presqu-ile-du-cap-vert')
INSERT INTO jeu.arret_visite (visite_id, ordre, titre, narration, nature, media_url, largeur, hauteur,
                              texte_alternatif, vue_u, vue_v, credit_auteur, licence, licence_libelle,
                              credit_source_url, epreuve_id)
SELECT v.id, a.ordre, a.titre, a.narration, a.nature, a.media_url, a.largeur, a.hauteur, a.alt,
       a.vue_u, a.vue_v, a.auteur, a.licence, a.libelle, a.source,
       (SELECT e.id FROM jeu.epreuve e WHERE e.media_url = a.media_quiz AND e.type_reponse = 'choix' LIMIT 1)
  FROM v, (VALUES
    (1, 'L''île au large', 'Voici l''île vue de la mer, à vingt minutes de chaloupe de Dakar. Avant d''accoster, repère ce qui se dessine sur l''horizon.',
     'photo', '/uploads/jeu/medias-libres/a143f021-be37-5e02-b1c1-177af2b1bff6.jpg', 1600, 1200,
     'Une petite île vue depuis la mer, ses maisons colorées et un fort sombre à gauche, sous un grand ciel bleu.',
     NULL::real, NULL::real, 'Fawaz.tairou', 'cc_by_sa', 'CC BY-SA 4.0',
     'https://commons.wikimedia.org/wiki/File:Ile_de_Gor%C3%A9e.jpg',
     '/uploads/jeu/medias-libres/a143f021-be37-5e02-b1c1-177af2b1bff6.jpg'),
    (2, 'Le lac Rose', 'Nous voici au-dessus du lac Retba. Sa couleur vient d''une micro-algue ; les hommes y récoltent le sel à la main.',
     'photo', '/uploads/jeu/medias-libres/02a0be0c-d7c5-55c5-846f-a0bd1b6cc8a0.jpg', 1600, 1198,
     'Vue aérienne d''un lac aux eaux brun-rose, bordé de maisons, de cocotiers et de barques.',
     NULL, NULL, 'Issiaga0', 'cc_by_sa', 'CC BY-SA 4.0',
     'https://commons.wikimedia.org/wiki/File:Lac_Rose_Retba.jpg',
     '/uploads/jeu/medias-libres/02a0be0c-d7c5-55c5-846f-a0bd1b6cc8a0.jpg'),
    (3, 'La corniche de Ouakam', 'Tourne-toi : la baie, les falaises, et une mosquée blanche posée au bord de l''océan.',
     'panorama', '/uploads/jeu/visites/essai-ouakam.jpg', 3840, 1920,
     'Panorama à 360 degrés d''une plage de Dakar : pirogues blanches sur la grève, falaises, immeubles et une mosquée blanche.',
     0.45, 0.5, 'Tbo47', 'cc_by', 'CC BY 4.0',
     'https://commons.wikimedia.org/wiki/Category:Ouakam',
     NULL)
  ) AS a(ordre, titre, narration, nature, media_url, largeur, hauteur, alt, vue_u, vue_v, auteur, licence, libelle, source, media_quiz)
 WHERE NOT EXISTS (SELECT 1 FROM jeu.arret_visite x WHERE x.visite_id = v.id AND x.ordre = a.ordre AND x.deleted_at IS NULL);

WITH a AS (
  SELECT x.id, x.ordre FROM jeu.arret_visite x
    JOIN jeu.visite v ON v.id = x.visite_id
   WHERE v.slug = 'essai-presqu-ile-du-cap-vert' AND x.deleted_at IS NULL
)
INSERT INTO jeu.point_interet (arret_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance, obligatoire)
SELECT a.id, p.ordre, p.libelle, p.indice, p.renforce, p.explication, p.u, p.v, p.tolerance, p.obligatoire
  FROM a JOIN (VALUES
    (1, 1, 'Le fort d''Estrées', 'Trouvez le fort, à la pointe gauche de l''île.', 'Regardez le bloc sombre et massif, juste au-dessus de l''eau.',
     'Le fort d''Estrées, bâti au XIXᵉ siècle, abrite aujourd''hui le musée historique de Gorée.', 0.375, 0.717, 5.0, TRUE),
    (1, 2, 'Un cargo au large', 'Un navire attend au loin : trouvez-le.', 'Suivez la ligne d''horizon, vers la gauche de l''île.',
     'Les cargos mouillent au large du port autonome de Dakar, l''un des plus actifs d''Afrique de l''Ouest.', 0.203, 0.720, 4.0, FALSE),
    (2, 1, 'Une pirogue des saliniers', 'Repérez la pirogue seule au milieu du lac.', 'Elle est à droite, loin du rivage.',
     'Les saliniers plongent pour détacher le sel du fond, puis le chargent dans ces pirogues.', 0.849, 0.686, 5.0, TRUE),
    (2, 2, 'Les barques à quai', 'Trouvez les barques colorées tirées sur la rive.', 'Le long du rivage, au centre-droit de l''image.',
     'Sur la rive, le sel est déchargé puis séché en grands tas blancs avant d''être vendu.', 0.690, 0.540, 6.0, TRUE),
    (3, 1, 'La mosquée de la Divinité', 'Trouvez la mosquée blanche au bord de l''océan.', 'Elle se dresse au pied des immeubles, à droite de la baie.',
     'La mosquée de la Divinité, inaugurée en 1997, se dresse sur la corniche de Ouakam, face à l''Atlantique.', 0.720, 0.497, 8.0, TRUE),
    (3, 2, 'Les pirogues sur la grève', 'Des pirogues blanches attendent la marée : trouvez-les.', 'Baissez un peu les yeux, vers la plage.',
     'Les pirogues de pêche artisanale sont l''emblème du littoral sénégalais.', 0.578, 0.648, 8.0, FALSE)
  ) AS p(ordre_arret, ordre, libelle, indice, renforce, explication, u, v, tolerance, obligatoire)
    ON p.ordre_arret = a.ordre
 WHERE NOT EXISTS (SELECT 1 FROM jeu.point_interet y WHERE y.arret_id = a.id AND y.ordre = p.ordre AND y.deleted_at IS NULL);

COMMIT;
