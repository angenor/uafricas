-- ════════════════════════════════════════════════════════════════════════════
-- Seed 040 — AfroZmarket v2 : organisations, opérateurs, routes signalées
-- ════════════════════════════════════════════════════════════════════════════
-- GÉNÉRÉ par seeds/outils/generer_040_afrozmarket.mjs : ne pas modifier à la main.
-- 15 fiches publiques, 10 opérateurs (aucun n'est validé : l'équipe valide pays par pays),
-- 4 frontières signalées par la presse le 2026-12-28, montrées « à confirmer ».
-- Suppose la migration 120 et les seeds 022, 024 et 027. Idempotent : rien de présent n'est réécrit.

BEGIN;

DO $$
BEGIN
    IF NOT EXISTS (SELECT 1 FROM iam.utilisateur u JOIN iam.utilisateur_role ur ON ur.utilisateur_id = u.id JOIN iam.role r ON r.id = ur.role_id
                    WHERE r.nom IN ('Super Administrateur', 'Administrateur') AND u.deleted_at IS NULL) THEN
        RAISE EXCEPTION 'Seed 040 : aucun compte administrateur pour tenir les fiches publiques';
    END IF;
END $$;

INSERT INTO marketplace.acteur_zlecaf
    (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web, etat, origine, source_url, cree_par)
SELECT v.type_acteur, v.nom, v.description, 'national', p.id, v.ville, v.telephone, v.email, v.site, 'publie', 'publique', v.source,
       (SELECT u.id FROM iam.utilisateur u JOIN iam.utilisateur_role ur ON ur.utilisateur_id = u.id JOIN iam.role r ON r.id = ur.role_id
         WHERE r.nom IN ('Super Administrateur', 'Administrateur') AND u.deleted_at IS NULL ORDER BY u.created_at LIMIT 1)
  FROM (VALUES
    ('CI', 'autorite_commerce', 'Comité national de la ZLECAf (CN-ZLECAf)', 'Il informe, coordonne et suit la mise en œuvre de la ZLECAf en Côte d’Ivoire.', 'Abidjan', NULL, NULL, 'https://www.cnzlecaf.gouv.ci/', 'https://www.cnzlecaf.gouv.ci/'),
    ('CI', 'port_chargeur', 'Office Ivoirien des Chargeurs (OIC)', 'Il défend et forme ceux qui expédient ou reçoivent des marchandises.', 'Abidjan', '+225 27 21 59 87 77', 'ctbsc@oic.ci', NULL, 'https://bsci.sgs.com/'),
    ('CI', 'promotion_export', 'Agence Côte d’Ivoire Export', 'Elle accompagne les entreprises ivoiriennes vers les marchés extérieurs.', 'Abidjan', NULL, NULL, NULL, 'https://www.economie-ivoirienne.ci/node/241'),
    ('CI', 'sante_vegetale', 'Direction de la Protection des Végétaux, du Contrôle et de la Qualité', 'Elle contrôle la santé des plantes et des produits végétaux.', 'Abidjan', NULL, NULL, NULL, 'https://www.ippc.int/static/media/files/reportingobligation/2019/05/29/Charte_DPVCQ.pdf'),
    ('SN', 'port_chargeur', 'Conseil Sénégalais des Chargeurs (COSEC)', 'Établissement public qui défend les importateurs et les exportateurs.', 'Dakar', '+221 33 849 07 07', NULL, NULL, 'https://www.goafricaonline.com/sn/385691-cosec-transport-maritime-shipping-dakar-senegal'),
    ('SN', 'promotion_export', 'Agence Sénégalaise de Promotion des Exportations (ASEPEX)', 'Elle met en œuvre la politique nationale d’exportation.', 'Dakar', NULL, NULL, NULL, 'https://au-senegal.com/agence-senegalaise-de-promotion-des-exportations-asepex,2602.html'),
    ('GN', 'autorite_commerce', 'Ministère de l’Industrie et du Commerce', 'Ministère guinéen chargé du commerce et de l’industrie.', 'Conakry', '+224 625 677 107', 'info@mic.gov.gn', 'https://mic.gov.gn/', 'https://mic.gov.gn/'),
    ('GW', 'autorite_commerce', 'Ministério do Comércio, Indústria, Turismo e Artesanato', 'Ministère bissau-guinéen chargé du commerce et des petites entreprises.', 'Bissau', NULL, NULL, NULL, 'https://bissaugov.com/ministerios/comercio-turismo'),
    ('ST', 'chambre_commerce', 'Câmara do Comércio, Indústria, Agricultura e Serviços (CCIAS)', 'Association d’utilité publique qui défend les entreprises de Sao Tomé-et-Principe.', 'São Tomé', '+239 9920826', 'geral@ccias.st', 'https://ccias.st/', 'https://ccias.st/'),
    ('CF', 'autorite_commerce', 'Commission nationale pour le suivi de l’accord sur la ZLECAf', 'Point focal officiel de la ZLECAf pour les obstacles au commerce.', 'Bangui', NULL, NULL, NULL, 'https://www.tradebarriers.africa/fr/contacts'),
    ('KM', 'autorite_commerce', 'Ministère du Commerce', 'Point focal officiel de la ZLECAf pour les obstacles au commerce.', 'Moroni', NULL, NULL, NULL, 'https://www.tradebarriers.africa/fr/contacts'),
    ('GQ', 'autorite_commerce', 'Ministerio de Comercio', 'Point focal officiel de la ZLECAf pour les obstacles au commerce.', 'Malabo', NULL, NULL, NULL, 'https://www.tradebarriers.africa/fr/contacts'),
    ('TD', 'autorite_commerce', 'Ministère du Commerce, de l’Industrie et de la Promotion du secteur privé', 'Point focal officiel de la ZLECAf pour les obstacles au commerce.', 'N’Djamena', NULL, NULL, NULL, 'https://www.tradebarriers.africa/fr/contacts'),
    ('CV', 'autorite_commerce', 'Ministério da Indústria, Comércio e Energia', 'Point focal officiel de la ZLECAf pour les obstacles au commerce.', 'Praia', NULL, NULL, NULL, 'https://www.tradebarriers.africa/fr/contacts'),
    ('ML', 'autorite_commerce', 'Ministère de l’Industrie et du Commerce', 'Point focal officiel de la ZLECAf pour les obstacles au commerce.', 'Bamako', NULL, NULL, NULL, 'https://www.tradebarriers.africa/fr/contacts')
  ) AS v (iso, type_acteur, nom, description, ville, telephone, email, site, source)
  JOIN shared.pays p ON p.code_iso2 = v.iso
ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

INSERT INTO marketplace.operateur (nom, genre, pays, nb_pays, source_url) VALUES
    ('M-PESA', 'mob', ARRAY['ke', 'tz', 'cd', 'mz', 'ls', 'eg', 'et', 'gh']::TEXT[], NULL, 'https://africa-hr.com/blog/mobile-money-in-africa-2026/'),
    ('MTN MoMo', 'mob', ARRAY['bj', 'cm', 'cg', 'gh', 'ci', 'lr', 'ng', 'rw', 'za', 'sz', 'ug', 'zm']::TEXT[], NULL, 'https://africa-hr.com/blog/mobile-money-in-africa-2026/'),
    ('Orange Money', 'mob', ARRAY['bf', 'cm', 'ci', 'gn', 'lr', 'ml', 'cd', 'sn']::TEXT[], NULL, 'https://www.nyongesasande.com/list-of-mobile-money-services-in-africa/'),
    ('Airtel Money', 'mob', ARRAY['cg', 'cd', 'ga', 'ke', 'ne', 'ug', 'rw', 'tz', 'td', 'zm']::TEXT[], NULL, 'https://www.nyongesasande.com/list-of-mobile-money-services-in-africa/'),
    ('Wave', 'mob', ARRAY['sn', 'ci', 'ml', 'bf', 'gm', 'ug', 'ne', 'sl', 'cm']::TEXT[], NULL, 'https://www.nilos.io/blog/payment-providers-in-africa'),
    ('Moov Money', 'mob', ARRAY['bj', 'bf', 'ci', 'ga', 'ml', 'ne', 'td']::TEXT[], NULL, 'https://www.nyongesasande.com/list-of-mobile-money-services-in-africa/'),
    ('PAPSS', 'ban', ARRAY['dj', 'gm', 'gh', 'gn', 'ke', 'lr', 'mw', 'ng', 'rw', 'sl', 'tz', 'ug', 'zm', 'zw']::TEXT[], NULL, 'https://papss.com/'),
    ('Ecobank', 'ban', ARRAY[]::TEXT[], 34, 'https://gfmag.com/award/award-winners/worlds-best-banks-2026-africa/'),
    ('Flutterwave', 'lig', ARRAY[]::TEXT[], 34, 'https://thepaypers.com/payments/news/flutterwave-secures-digital-payment-licence-in-cameroon'),
    ('Onafriq', 'lig', ARRAY[]::TEXT[], 40, 'https://onafriq.com/about')
ON CONFLICT (nom) DO NOTHING;

INSERT INTO marketplace.route_presse (cle, etat, texte, source_url, releve_le) VALUES
    ('dz-ma', 'fermee', 'Frontière terrestre fermée depuis 1994, d’après la presse.', 'https://en.wikipedia.org/wiki/Algeria%E2%80%93Morocco_border', '2026-12-28'),
    ('bi-rw', 'fermee', 'Fermée par le Burundi depuis janvier 2024, d’après la presse.', 'https://www.riotimesonline.com/burundi-in-east-africa-explained-2026/', '2026-12-28'),
    ('bj-ne', 'fermee', 'Fermée depuis juillet 2023, d’après la presse. Les deux pays en discutent depuis juin 2026.', 'https://www.riotimesonline.com/benin-port-of-cotonou-burkina-faso-2026/', '2026-12-28'),
    ('er-et', 'fermee', 'Relations rompues en octobre 2026, d’après la presse.', 'https://www.aljazeera.com/news/2026/10/1/eritrea-severs-diplomatic-ties-with-ethiopia-in-tit-for-tat-move', '2026-12-28')
ON CONFLICT (cle) DO NOTHING;

COMMIT;
