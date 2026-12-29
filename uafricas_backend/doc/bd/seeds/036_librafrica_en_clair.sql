-- 036 : Librafrica, « En mots simples » (GÉNÉRÉ par outils/generer_036_librafrica_en_clair.mjs)
-- Rejouable : une phrase déjà là, ou un titre signé par son auteur, n'est pas réécrit.
-- Suppose la migration 110 et le seed 035.
UPDATE media_content.livre l SET en_clair = x.jeu::JSONB
  FROM (VALUES
    ('ravins-kinshasa', '{"phrase":"Le ravinement urbain résulte principalement de la concentration du ruissellement induite par les aménagements anthropiques.","juste":"Les rues et les caniveaux envoient l’eau au même endroit, et elle creuse.","fort":"Toutes les rues de Kinshasa finiront en ravin.","cote":"Il pleut plus qu’avant à Kinshasa."}'),
    ('gandiol', '{"phrase":"Les transferts monétaires des migrants soutiennent la capacité d’adaptation des ménages.","juste":"L’argent envoyé par ceux qui partent aide la famille à tenir.","fort":"Il faut partir pour s’en sortir.","cote":"Les banques prêtent davantage aux familles."}'),
    ('arbres-maradi', '{"phrase":"En l’absence de structure de surveillance, la densité ligneuse peut régresser fortement.","juste":"Si personne ne veille sur les arbres, on peut en perdre beaucoup.","fort":"Sans comité, aucun arbre ne pousse.","cote":"Il faut planter plus d’arbres."}'),
    ('cordons-pierreux', '{"phrase":"L’apport de matière organique conditionne l’efficacité des ouvrages antiérosifs.","juste":"Les pierres retiennent l’eau, mais il faut aussi nourrir le sol.","fort":"Le compost remplace les pierres.","cote":"Les pierres sont trop lourdes."}'),
    ('gratuite-sahel', '{"phrase":"La gratuité accroît durablement le recours aux soins, sans effet significatif sur l’état nutritionnel.","juste":"Les enfants vont plus souvent au centre de santé, mais ils ne sont pas mieux nourris pour autant.","fort":"La gratuité ne sert à rien.","cote":"Les centres de santé sont trop petits."}')
  ) x(cle, jeu)
 WHERE l.cle_import = x.cle AND l.en_clair IS NULL AND l.auteur_accord_le IS NULL;
