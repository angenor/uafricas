-- 038 : Librafrica, projets et chiffres (GÉNÉRÉ par outils/generer_038_librafrica_projets.mjs)
-- Rejouable : un titre signé par son auteur, ou déjà rempli, n'est pas touché.
-- Suppose la migration 115 et le seed 035.
BEGIN;
UPDATE media_content.livre l SET chiffres = x.chiffres::JSONB
  FROM (VALUES
    ('bus-dakar', '[{"nom":"Longueur","valeur":"18,4 km"},{"nom":"Stations","valeur":"23"},{"nom":"Personnes touchées","valeur":"7 013"},{"nom":"Ménages à indemniser","valeur":"1 138"},{"nom":"Personnes consultées","valeur":"797"}]'),
    ('bus-abidjan', '[{"nom":"Longueur","valeur":"20 km"},{"nom":"Stations","valeur":"21"},{"nom":"Personnes consultées","valeur":"266"}]'),
    ('pluie-cotonou', '[{"nom":"Taille","valeur":"2 bassins sur 36"},{"nom":"Population de la zone","valeur":"785 278"}]'),
    ('pluie-natitingou', '[{"nom":"Taille","valeur":"34,2 km de rues et de canaux"},{"nom":"Personnes gênées","valeur":"394"}]'),
    ('plan-dakar', '[{"nom":"Surface","valeur":"820 km²"},{"nom":"Habitants en 2013","valeur":"3,2 millions"},{"nom":"Habitants prévus en 2035","valeur":"6,1 millions"},{"nom":"Durée de l’étude","valeur":"16 mois"}]')
  ) x(cle, chiffres)
 WHERE l.cle_import = x.cle AND l.chiffres = '[]' AND l.auteur_accord_le IS NULL;
UPDATE media_content.livre l SET projet = x.projet
  FROM (VALUES
    ('ravins-kinshasa', 'pluie'),
    ('ravins-satellite', 'pluie'),
    ('nappe-saloum', 'eau'),
    ('dechets-yaounde', 'dechets'),
    ('precollecte-yaounde', 'dechets'),
    ('kibera-toilettes', 'dechets'),
    ('arbres-maradi', 'agri'),
    ('cordons-pierreux', 'agri'),
    ('zai-bam', 'agri')
  ) x(cle, projet)
 WHERE l.cle_import = x.cle AND l.projet IS NULL AND l.auteur_accord_le IS NULL;
COMMIT;
