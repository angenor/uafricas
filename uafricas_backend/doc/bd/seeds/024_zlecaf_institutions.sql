-- ════════════════════════════════════════════════════════════════════════════
-- Seed 024 — AfroZMarket : institutions publiques du commerce, par pays
-- ════════════════════════════════════════════════════════════════════════════
-- GÉNÉRÉ par seeds/outils/generer_024_zlecaf_institutions.py depuis
-- zlecaf_institutions.json : ne pas modifier à la main.
-- 68 fiches (ministère ou direction du commerce, chambre de commerce)
-- sur 41 pays, relevées le 2026-12-13 sur les sites officiels.
-- Les pays ou institutions sans contact officiel vérifiable sont listés dans le
-- JSON (`manquants`) : rien n'y est écrit de mémoire.
--
-- Suppose les migrations 56 et 62 et le seed 022. Idempotent : une fiche
-- publique déjà présente (pays, type, nom) n'est pas réécrite ; le back-office
-- et l'organisation qui la reprend ont le dernier mot.
--
-- Application :
--   docker exec -i uafricas_postgres psql -U uafricas -d africans_db < 024_zlecaf_institutions.sql

BEGIN;

DO $$
DECLARE
    v_admin UUID;
BEGIN
    SELECT u.id INTO v_admin
      FROM iam.utilisateur u
      JOIN iam.utilisateur_role ur ON ur.utilisateur_id = u.id
      JOIN iam.role r ON r.id = ur.role_id
     WHERE r.nom IN ('Super Administrateur', 'Administrateur') AND u.deleted_at IS NULL
     ORDER BY u.created_at
     LIMIT 1;
    IF v_admin IS NULL THEN
        RAISE EXCEPTION 'Seed 024 : aucun compte administrateur pour tenir les fiches publiques';
    END IF;

    -- AO · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministério da Indústria e Comércio (MINDCOM)',
           'Ministère angolais chargé de la politique industrielle et commerciale, qui encadre l''activité commerciale intérieure et les échanges extérieurs. C''est l''interlocuteur public pour les licences commerciales et les règles d''importation et d''exportation.',
           'national', p.id, 'Luanda', NULL, 'geral@mindcom.gov.ao', 'https://mindcom.gov.ao',
           'publie', 'publique', 'https://mindcom.gov.ao/web/contactos', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'AO'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- BF · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministère de l''Industrie, du Commerce et de l''Artisanat',
           'Ministère chargé de la politique commerciale, de l''industrie et de l''artisanat au Burkina Faso ; il encadre les opérations d''importation et d''exportation et la création d''entreprises.',
           'national', p.id, 'Ouagadougou', NULL, NULL, 'https://www.commerce.gov.bf',
           'publie', 'publique', 'https://www.commerce.gov.bf/fileadmin/user_upload/storage/fichiers/PPM_BP_MICA_GESTION_2025.03.14__3_.pdf', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'BF'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- BF · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Chambre de Commerce et d''Industrie du Burkina Faso',
           'Chambre consulaire nationale des entreprises burkinabè ; elle informe et forme les opérateurs, délivre des documents utiles au commerce et facilite les relations d''affaires avec l''étranger.',
           'national', p.id, 'Ouagadougou', '+226 25 30 61 14', 'info@cci.bf', 'https://www.cci.bf',
           'publie', 'publique', 'https://www.cci.bf', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'BF'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- BI · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministère des Ressources Minières, Énergétiques, de l''Industrie, du Commerce et du Tourisme',
           'Ministère qui regroupe depuis 2025 le commerce, l''industrie, les mines, l''énergie et le tourisme au Burundi ; il fixe la politique commerciale et suit les engagements régionaux du pays.',
           'national', p.id, NULL, NULL, NULL, 'https://mctit.gov.bi',
           'publie', 'publique', 'https://mctit.gov.bi', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'BI'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- BJ · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministère du Commerce intérieur, en charge de la Formalisation de l''économie',
           'Ministère chargé du commerce intérieur et de la formalisation des entreprises au Bénin ; il encadre l''exercice des activités commerciales sur le territoire. Le commerce extérieur relève depuis mai 2026 du ministère du Tourisme et du Commerce extérieur.',
           'national', p.id, 'Cotonou', '+229 01 21 30 76 45', 'commerce@gouv.bj', 'https://industrie.gouv.bj',
           'publie', 'publique', 'https://industrie.gouv.bj/contact', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'BJ'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- BJ · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Chambre de Commerce et d''Industrie du Bénin',
           'Organe consulaire des entreprises béninoises ; il accompagne les opérateurs économiques dans leurs démarches, les informe sur les marchés et représente le secteur privé auprès des pouvoirs publics.',
           'national', p.id, 'Cotonou', '+229 21 31 20 81', 'info@ccib.bj', 'https://www.cci.bj',
           'publie', 'publique', 'https://www.cci.bj/contact', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'BJ'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- BW · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministry of Trade and Entrepreneurship',
           'Ministère botswanais chargé du commerce et de l''entrepreneuriat, qui délivre les licences commerciales et conduit la politique commerciale du pays. Il est le point d''entrée public pour les questions d''importation, d''exportation et d''accords commerciaux.',
           'national', p.id, 'Gaborone', '+267 360 1202', 'mtepru@gov.bw', 'https://www.gov.bw/ministries/ministry-trade-and-entrepreneurship',
           'publie', 'publique', 'https://gov.bw/ministries/ministry-trade-and-entrepreneurship', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'BW'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- BW · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Business Botswana',
           'Principale organisation du secteur privé botswanais, issue de l''ancienne BOCCIM, qui joue le rôle de chambre de commerce et d''organisation patronale. Elle représente les entreprises auprès des pouvoirs publics et propose adhésion, formations et mises en relation.',
           'national', p.id, 'Gaborone', '+267 395 3459', NULL, 'https://www.bb.org.bw',
           'publie', 'publique', 'https://www.bb.org.bw/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'BW'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- CD · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministère du Commerce Extérieur',
           'Chargé des échanges commerciaux de la RDC avec l''étranger : réglementation des importations et exportations, négociations et accords commerciaux régionaux, dont la ZLECAf.',
           'national', p.id, 'Kinshasa', '+243 821 419 414', NULL, 'https://www.commerce.gouv.cd',
           'publie', 'publique', 'https://www.commerce.gouv.cd', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'CD'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- CD · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Fédération des Entreprises du Congo (FEC)',
           'Principale organisation patronale de la RDC, qui fait aussi office de chambre de commerce et d''industrie ; elle représente les entreprises auprès de l''État et les oriente dans leurs démarches commerciales.',
           'national', p.id, 'Kinshasa', '+243 812 488 909', NULL, 'https://fec-rdc.com',
           'publie', 'publique', 'https://fec-rdc.com', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'CD'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- CG · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministère du Commerce, des Approvisionnements et de la Consommation, chargé de la ZLECAf',
           'Définit la politique commerciale du Congo, veille à l''approvisionnement du marché et à la protection des consommateurs, et pilote la mise en œuvre nationale de la ZLECAf.',
           'national', p.id, 'Brazzaville', NULL, NULL, 'https://www.commerce.gouv.cg',
           'publie', 'publique', 'https://www.commerce.gouv.cg', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'CG'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- CI · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministère du Commerce, de l''Industrie et de l''Artisanat',
           'Ministère chargé du commerce intérieur et extérieur, de l''industrie et de l''artisanat en Côte d''Ivoire ; il régule les marchés et accompagne les opérateurs vers l''exportation.',
           'national', p.id, 'Abidjan', NULL, 'info@commerce.gouv.ci', 'https://www.commerce.gouv.ci',
           'publie', 'publique', 'https://www.gouv.ci/uploads/publications/1696200698ajustement-des-prix-a-la-pompe-du-Gasoil-et-du-Super.pdf', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'CI'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- CI · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Chambre de Commerce et d''Industrie de Côte d''Ivoire',
           'Chambre consulaire des entreprises ivoiriennes ; elle représente le secteur privé, forme les opérateurs et les informe sur les débouchés commerciaux.',
           'national', p.id, 'Abidjan', NULL, NULL, 'https://www.cci.ci',
           'publie', 'publique', 'https://kss.unglobalcompact.org/what-is-gc/participants/155349-CHAMBRE-DE-COMMERCE-ET-D-INDUSTRIE-DE-COTE-D-IVOIRE', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'CI'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- CM · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministère du Commerce',
           'Conçoit et applique la politique commerciale du Cameroun, encadre le commerce intérieur et extérieur et suit les accords commerciaux, dont la ZLECAf. C''est l''interlocuteur public des importateurs et exportateurs pour la réglementation et le contrôle des marchés.',
           'national', p.id, 'Yaoundé', '+237 222 23 36 06', 'contact@mincommerce.gov.cm', 'https://www.mincommerce.gov.cm',
           'publie', 'publique', 'https://www.mincommerce.gov.cm/fr/contact', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'CM'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- CM · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Chambre de Commerce, d''Industrie, des Mines et de l''Artisanat du Cameroun (CCIMA)',
           'Chambre consulaire nationale qui représente les entreprises auprès des pouvoirs publics, délivre des certificats d''origine et accompagne les opérateurs dans leurs démarches d''exportation et d''importation.',
           'national', p.id, 'Douala', '+237 233 42 67 87', 'siege@ccima.cm', 'https://ccima.cm',
           'publie', 'publique', 'https://ccima.cm', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'CM'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- DZ · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Chambre Algérienne de Commerce et d''Industrie (CACI)',
           'Chambre consulaire nationale qui représente les entreprises algériennes, délivre des documents d''exportation comme les certificats d''origine et organise des missions et rencontres d''affaires.',
           'national', p.id, 'Alger', NULL, NULL, 'https://www.caci.dz',
           'publie', 'publique', 'https://www.caci.dz', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'DZ'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- EG · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Federation of Egyptian Chambers of Commerce (FEDCOC)',
           'Fédération qui coordonne les chambres de commerce égyptiennes et défend leurs intérêts communs ; elle oriente les entreprises vers la chambre compétente et appuie les échanges commerciaux.',
           'national', p.id, 'Le Caire', NULL, NULL, 'http://www.fedcoc.org.eg',
           'publie', 'publique', 'https://www.eoicairo.gov.in/page/doing-business-in-egypt/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'EG'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- ET · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministry of Trade and Regional Integration',
           'Ministère fédéral chargé de l''enregistrement et des licences commerciales, du contrôle de la qualité des importations et des négociations commerciales régionales de l''Éthiopie.',
           'national', p.id, 'Addis-Abeba', '+251 11 553 9177', NULL, 'https://motri.gov.et',
           'publie', 'publique', 'https://motri.gov.et/en/directorates', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'ET'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- ET · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Ethiopian Chamber of Commerce and Sectoral Associations (ECCSA)',
           'Organisation faîtière du secteur privé éthiopien. Elle propose de l''information commerciale, de l''arbitrage, des foires et un appui à l''import-export.',
           'national', p.id, 'Addis-Abeba', '+251 115 514 005', 'info@ethiopianchamber.com', 'https://ethiopianchamber.com',
           'publie', 'publique', 'https://ethiopianchamber.com/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'ET'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- GH · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministry of Trade, Agribusiness and Industry',
           'Ministère ghanéen chargé du commerce, de l''agro-industrie et de l''industrie ; il conduit la politique commerciale et la mise en œuvre de la ZLECAf au Ghana.',
           'national', p.id, 'Accra', '+233 302 686 528', 'motichief@moti.gov.gh', 'https://moti.gov.gh',
           'publie', 'publique', 'https://moti.gov.gh', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'GH'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- GM · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministry of Trade, Industry, Regional Integration and Employment',
           'Ministère gambien chargé des politiques de commerce, d''investissement et d''industrie, ainsi que de l''intégration régionale ; il abrite le bureau national de la CEDEAO.',
           'national', p.id, 'Banjul', NULL, 'info@motie.gov.gm', 'https://motie.gov.gm',
           'publie', 'publique', 'https://gambia.gov.gm/ministry-of-trade-industry-regional-integration-and-employment', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'GM'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- GM · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Gambia Chamber of Commerce and Industry',
           'Chambre de commerce nationale de Gambie ; elle représente les entreprises, organise la foire commerciale internationale et met en relation les opérateurs.',
           'national', p.id, 'Bijilo', '+220 379 5505', 'info@gcci.gm', 'https://gcci.gm',
           'publie', 'publique', 'https://gambia.gov.gm/?p=7188', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'GM'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- KE · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'State Department for Trade (Ministry of Investments, Trade and Industry)',
           'Département d''État chargé de la politique commerciale, de la promotion des exportations et des négociations commerciales du Kenya. Il coordonne le comité national de facilitation des échanges.',
           'national', p.id, 'Nairobi', NULL, NULL, 'https://www.trade.go.ke',
           'publie', 'publique', 'https://tfadatabase.org/en/members/kenya/contact-points', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'KE'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- KE · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Kenya National Chamber of Commerce and Industry (KNCCI)',
           'Chambre consulaire nationale qui représente les entreprises kényanes auprès des pouvoirs publics. Elle accompagne ses membres dans leurs démarches commerciales et à l''export.',
           'national', p.id, 'Nairobi', '+254 20 392 7000', 'info@kenyachamber.or.ke', 'https://www.kenyachamber.or.ke',
           'publie', 'publique', 'https://www.kenyachamber.or.ke/about-kncci/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'KE'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- LR · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministry of Commerce & Industry',
           'Ministère libérien chargé du commerce et de l''industrie ; il délivre les autorisations d''importation et d''exportation et encadre les activités commerciales.',
           'national', p.id, 'Monrovia', NULL, 'info@moci.gov.lr', 'https://www.moci.gov.lr',
           'publie', 'publique', 'https://www.moci.gov.lr/contact', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'LR'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- LS · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministry of Trade, Industry, Business Development and Tourism',
           'Ministère lésothien chargé du commerce, de l''industrie, du développement des entreprises et du tourisme. Il enregistre les entreprises, délivre les licences et les visas d''importation et d''exportation et traite les mesures de défense commerciale.',
           'national', p.id, 'Maseru', '+266 2231 2802', NULL, 'https://www.gov.ls/government-ministries/trade-industry-business-development-and-tourism/',
           'publie', 'publique', 'https://www.gov.ls/government-ministries/trade-industry-business-development-and-tourism/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'LS'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- LS · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Lesotho Chamber of Commerce and Industry (LCCI)',
           'Association d''entreprises fondée en 1976, qui défend les intérêts de ses membres auprès du gouvernement du Lesotho. Elle informe et accompagne les entreprises qui commercent dans le pays et au-delà.',
           'national', p.id, 'Maseru', '+266 2231 1066', 'info@lcci.org.ls', 'https://www.lcci.org.ls',
           'publie', 'publique', 'https://www.lcci.org.ls/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'LS'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- LY · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministry of Economy and Trade (Wizarat al-Iqtisad wa at-Tijara)',
           'Ministère libyen chargé de la politique économique et commerciale, notamment de l''encadrement des importations et des exportations.',
           'national', p.id, 'Tripoli', '+218 21 483 1731', NULL, 'https://economy.gov.ly',
           'publie', 'publique', 'https://economy.gov.ly/contact', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'LY'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- LY · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'General Union of Chambers of Commerce, Industry and Agriculture (al-Ittihad al-Aam li-Ghuraf at-Tijara wa as-Sinaa wa az-Ziraa)',
           'Union qui fédère les chambres de commerce, d''industrie et d''agriculture de Libye et représente les employeurs auprès des pouvoirs publics et des partenaires étrangers.',
           'national', p.id, 'Tripoli', '+218 91 208 7492', NULL, 'https://glucc.ly',
           'publie', 'publique', 'https://glucc.ly/contact.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'LY'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- MA · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministère de l''Industrie, du Commerce, de l''Investissement et de l''Inclusion Économique',
           'Ministère marocain chargé de la politique industrielle et commerciale, du commerce extérieur et des accords de libre-échange, dont la ZLECAf.',
           'national', p.id, 'Rabat', '+212 537 76 52 27', NULL, 'https://www.mcinet.gov.ma',
           'publie', 'publique', 'https://www.mcinet.gov.ma', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'MA'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- MA · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Fédération des Chambres Marocaines de Commerce, d''Industrie et de Services (FCMCIS)',
           'Fédération qui regroupe les chambres régionales de commerce, d''industrie et de services du Maroc ; elle oriente les entreprises vers la chambre de leur région pour les formalités et l''appui à l''export.',
           'national', p.id, 'Rabat', '+212 528 84 71 24', NULL, 'http://www.fcmcis.ma',
           'publie', 'publique', 'https://mcinet.gov.ma/en/content/chambers-commerce-industry-and-services-ccis', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'MA'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- MG · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Chambre de Commerce et d''Industrie d''Antananarivo (CCIA)',
           'Établissement public géré par le secteur privé, placé sous la tutelle technique du ministère chargé du Commerce. Il accompagne les entreprises dans l''accès aux marchés et la formation.',
           'national', p.id, 'Antananarivo', '+261 20 22 202 11', NULL, 'https://www.cci.mg',
           'publie', 'publique', 'https://www.cci.mg/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'MG'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- MR · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministère du Commerce et du Tourisme',
           'Ministère mauritanien chargé du commerce et du tourisme ; il encadre les échanges commerciaux et l''approvisionnement des marchés.',
           'national', p.id, 'Nouakchott', NULL, 'mail@commerce.gov.mr', 'https://www.commerce.gov.mr',
           'publie', 'publique', 'https://www.commerce.gov.mr', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'MR'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- MU · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministry of Foreign Affairs, Regional Integration and International Trade – International Trade Division',
           'Division du ministère mauricien chargée de la politique commerciale et des accords bilatéraux, régionaux et multilatéraux. Elle est le point d''entrée pour les questions d''accès aux marchés.',
           'national', p.id, 'Port-Louis', '+230 260 2909', 'regitd@govmu.org', 'https://foreign.govmu.org',
           'publie', 'publique', 'https://foreign.govmu.org/Pages/Contact-Us.aspx', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'MU'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- MU · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Mauritius Chamber of Commerce and Industry (MCCI)',
           'Chambre consulaire qui représente le secteur privé mauricien. Elle délivre des services aux entreprises engagées dans le commerce extérieur.',
           'national', p.id, 'Port-Louis', '+230 203 4830', NULL, 'https://www.mcci.org',
           'publie', 'publique', 'https://www.mcci.org/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'MU'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- MW · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministry of Industrialisation, Business, Trade and Tourism',
           'Ministère malawite chargé de l''industrialisation, des entreprises, du commerce et du tourisme. Il définit la politique commerciale et le cadre réglementaire dans lequel opèrent importateurs et exportateurs.',
           'national', p.id, 'Lilongwe', '+265 1 774 000', 'trademin@trade.gov.mw', 'https://www.trade.gov.mw',
           'publie', 'publique', 'https://www.trade.gov.mw/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'MW'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- MW · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Malawi Confederation of Chambers of Commerce and Industry (MCCCI)',
           'Confédération nationale des chambres de commerce et d''industrie du Malawi, qui représente le secteur privé auprès des pouvoirs publics. Elle organise notamment la foire commerciale internationale de Blantyre et oriente les entreprises vers les marchés.',
           'national', p.id, 'Blantyre', '+265 999 970 950', 'mccci@mccci.org', 'https://www.mccci.org',
           'publie', 'publique', 'https://www.mccci.org/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'MW'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- MZ · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministério da Economia',
           'Ministère mozambicain qui a repris en 2025 les attributions de l''ancien ministère de l''Industrie et du Commerce. Sa direction nationale du commerce extérieur tient un portail d''information sur les règles d''exportation et les accords commerciaux, dont la ZLECAf.',
           'national', p.id, 'Maputo', NULL, NULL, 'https://www.economia.gov.mz',
           'publie', 'publique', 'https://portalcomercioexterno.gov.mz/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'MZ'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- MZ · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Confederação das Associações Económicas de Moçambique (CTA)',
           'Confédération qui fédère les associations économiques du Mozambique et porte la voix du secteur privé dans le dialogue avec le gouvernement. Elle offre un service d''appui aux entreprises et un médiateur pour les entrepreneurs.',
           'national', p.id, 'Maputo', NULL, NULL, 'https://cta.org.mz',
           'publie', 'publique', 'https://cta.org.mz/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'MZ'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- NA · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministry of International Relations and Trade (MIRT)',
           'Ministère namibien des relations internationales qui a intégré en 2025 le département du commerce de l''ancien ministère de l''Industrialisation et du Commerce. Il conduit la politique commerciale et la diplomatie économique, dont l''accès des PME aux marchés extérieurs.',
           'national', p.id, 'Windhoek', NULL, NULL, 'https://mirt.gov.na',
           'publie', 'publique', 'https://namembassy.fi/index.php/the-ministry-of-international-relations-and-trade-mirt', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'NA'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- NA · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Namibia Chamber of Commerce and Industry (NCCI)',
           'Chambre nationale de commerce et d''industrie de la Namibie, qui représente les entreprises et les accompagne dans leurs démarches commerciales. Elle relaie les opportunités d''échanges avec les marchés régionaux.',
           'national', p.id, 'Windhoek', '+264 61 228 809', 'ncciinfo@ncci.org.na', 'https://www.ncci.org.na',
           'publie', 'publique', 'https://www.ncci.org.na/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'NA'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- NE · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministère du Commerce et de l''Industrie',
           'Ministère nigérien chargé du commerce et de l''industrie ; il encadre les importations, les exportations et l''approvisionnement du marché intérieur.',
           'national', p.id, 'Niamey', NULL, NULL, 'https://www.commerce.gouv.ne',
           'publie', 'publique', 'https://www.commerce.gouv.ne', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'NE'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- NE · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Chambre de Commerce et d''Industrie du Niger',
           'Chambre consulaire des entreprises nigériennes ; elle représente le secteur privé et appuie les opérateurs dans leurs démarches commerciales.',
           'national', p.id, 'Niamey', NULL, NULL, 'https://www.ccian.ne',
           'publie', 'publique', 'https://www.tresor.economie.gouv.fr/PagesInternationales/Pages/9a03c693-6101-4c06-9d0c-993c4d8b82d2/files/d0310910-c977-4691-9ca0-0ccd90fc20f3', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'NE'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- NG · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Federal Ministry of Industry, Trade & Investment',
           'Ministère fédéral nigérian chargé de l''industrie, du commerce et de l''investissement ; il pilote la politique commerciale et la mise en œuvre de la ZLECAf au Nigeria.',
           'national', p.id, 'Abuja', NULL, NULL, 'https://fmiti.gov.ng',
           'publie', 'publique', 'https://fmiti.gov.ng', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'NG'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- NG · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Nigerian Association of Chambers of Commerce, Industry, Mines and Agriculture',
           'Fédération nationale des chambres de commerce du Nigeria ; elle représente le secteur privé et oriente les entreprises vers les chambres et les partenaires commerciaux.',
           'national', p.id, 'Lagos', '+234 811 887 7562', 'info@naccima.com', 'https://www.naccima.com',
           'publie', 'publique', 'https://www.naccima.com/contact-us/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'NG'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- RW · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministry of Trade and Industry (MINICOM)',
           'Ministère rwandais chargé de la politique commerciale et industrielle, de la promotion du « Made in Rwanda » et de la mise en œuvre des accords régionaux, dont la ZLECAf.',
           'national', p.id, 'Kigali', '3739', 'info@minicom.gov.rw', 'https://www.minicom.gov.rw',
           'publie', 'publique', 'https://www.minicom.gov.rw', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'RW'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- RW · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Private Sector Federation (PSF)',
           'Organisation faîtière du secteur privé rwandais, qui a remplacé l''ancienne chambre de commerce et d''industrie ; elle regroupe les chambres professionnelles et représente les entreprises auprès des pouvoirs publics.',
           'national', p.id, 'Kigali', '+250 788 123 300', 'secretariat@psf.org.rw', 'https://psf.org.rw',
           'publie', 'publique', 'https://psf.org.rw', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'RW'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- SC · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Trade & Investment Department – Ministry of Finance, Economic Planning, Trade and Investment',
           'Département chargé de la politique commerciale des Seychelles et de la facilitation des échanges. Son unité des permis instruit les demandes d''autorisation d''importation et d''exportation.',
           'national', p.id, 'Victoria', '+248 438 2000', NULL, 'https://www.finance.gov.sc',
           'publie', 'publique', 'https://www.finance.gov.sc/?p=912', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'SC'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- SC · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Seychelles Chamber of Commerce and Industry (SCCI)',
           'Chambre qui représente les entreprises seychelloises et les accompagne dans leur développement, notamment à travers un centre d''affaires.',
           'national', p.id, 'Providence (Mahé)', '+248 432 3812', 'info@scci.sc', 'https://scci.sc',
           'publie', 'publique', 'https://scci.sc/contact/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'SC'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- SD · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Sudanese Businessmen and Employers Federation (Ittihad Aam Ashab al-Amal al-Sudani)',
           'Fédération du secteur privé soudanais qui regroupe les organisations d''entreprises de l''industrie, de l''agriculture, du transport et des services. Elle tient lieu de principal interlocuteur des milieux d''affaires.',
           'national', p.id, 'Khartoum', NULL, 'info@sudabiz.org', 'https://www.sudabiz.org',
           'publie', 'publique', 'https://www.sudabiz.org/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'SD'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- SL · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministry of Trade and Industry',
           'Ministère sierra-léonais chargé du commerce intérieur et international et du développement industriel ; il tutelle le bureau des normes du pays.',
           'national', p.id, 'Freetown', '+232 22 226 868', 'info@moti.gov.sl', 'https://moti.gov.sl',
           'publie', 'publique', 'https://moti.gov.sl', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'SL'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- SN · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministère de l''Industrie et du Commerce',
           'Ministère sénégalais chargé de l''industrie et du commerce intérieur et extérieur ; il encadre les importations, les exportations et la régulation des marchés.',
           'national', p.id, 'Diamniadio', '+221 33 869 21 20', NULL, 'https://industriecommerce.gouv.sn',
           'publie', 'publique', 'https://www.primature.sn/le-gouvernement/monsieur-serigne-gueye-diop-0', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'SN'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- SN · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Chambre de Commerce, d''Industrie et d''Agriculture de Dakar',
           'Principale chambre consulaire du Sénégal ; elle délivre des documents commerciaux, informe et forme les entreprises et organise la Foire internationale de Dakar.',
           'national', p.id, 'Dakar', '+221 33 889 76 80', 'cciad@orange.sn', 'https://www.cciad.sn',
           'publie', 'publique', 'https://www.cciad.sn', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'SN'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- SO · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministry of Commerce and Industry',
           'Ministère fédéral somalien chargé des licences et de l''enregistrement des entreprises, du commerce transfrontalier et du développement industriel.',
           'national', p.id, 'Mogadiscio', NULL, 'info@moci.gov.so', 'https://moci.gov.so',
           'publie', 'publique', 'https://moci.gov.so/about-ministry/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'SO'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- SO · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Somali Chamber of Commerce and Industry (SCCI)',
           'Organisation qui représente les entreprises somaliennes auprès des pouvoirs publics et des partenaires étrangers.',
           'national', p.id, 'Mogadiscio', '+252 61 147 8881', 'info@somalichamber.so', 'https://somalichamber.so',
           'publie', 'publique', 'https://somalichamber.so/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'SO'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- SZ · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministry of Commerce, Industry and Trade',
           'Ministère eswatinien chargé du commerce, de l''industrie et des échanges extérieurs. Il délivre les licences commerciales et suit les accords commerciaux auxquels le pays est partie.',
           'national', p.id, 'Mbabane', NULL, NULL, 'https://www.gov.sz',
           'publie', 'publique', 'https://www.gov.sz', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'SZ'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- SZ · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Business Eswatini',
           'Principale organisation du secteur privé d''Eswatini, issue de la fusion de la chambre de commerce et de la fédération des employeurs. Elle représente ses membres auprès des pouvoirs publics et tient un annuaire d''entreprises.',
           'national', p.id, 'Mbabane', '+268 2404 0768', 'info@business-eswatini.co.sz', 'https://business-eswatini.co.sz',
           'publie', 'publique', 'https://business-eswatini.co.sz/who-we-are/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'SZ'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- TG · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministère délégué chargé du Commerce et du Contrôle de Qualité',
           'Ministère togolais délégué auprès du ministre de l''Économie, chargé du commerce et du contrôle de la qualité des produits ; il encadre les échanges et la conformité des marchandises.',
           'national', p.id, 'Lomé', '+228 22 21 05 52', NULL, 'https://commerce.gouv.tg',
           'publie', 'publique', 'https://commerce.gouv.tg/contact/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'TG'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- TG · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Chambre de commerce et d''industrie du Togo',
           'Chambre consulaire des entreprises togolaises ; elle informe les opérateurs, délivre des documents commerciaux et représente le secteur privé.',
           'national', p.id, 'Lomé', '+228 22 21 70 65', 'ccit@ccit.tg', 'http://www.ccit.tg',
           'publie', 'publique', 'https://www.diplomatie.gouv.fr/fr/information-par-pays/togo/conseils-aux-voyageurs-voyages-d-affaires', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'TG'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- TN · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministère du Commerce et du Développement des Exportations',
           'Ministère tunisien chargé de la régulation du marché intérieur, du commerce extérieur et de la promotion des exportations.',
           'national', p.id, 'Tunis', '+216 71 242 628', 'mincom.brc@tunisia.gov.tn', 'https://www.commerce.gov.tn',
           'publie', 'publique', 'https://www.commerce.gov.tn', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'TN'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- TN · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Chambre de Commerce et d''Industrie de Tunis (CCITunis)',
           'Principale chambre de commerce tunisienne, qui délivre des documents commerciaux tels que les certificats d''origine et accompagne les entreprises dans leurs projets d''exportation.',
           'national', p.id, 'Tunis', '+216 71 247 322', 'ccitunis@planet.tn', 'https://www.ccitunis.org.tn',
           'publie', 'publique', 'https://www.ccitunis.org.tn', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'TN'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- TZ · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministry of Industry and Trade (Wizara ya Viwanda na Biashara)',
           'Ministère qui élabore et suit les politiques industrielles et commerciales de la Tanzanie continentale, y compris l''intégration commerciale régionale. Il héberge le secrétariat du comité national de facilitation des échanges.',
           'national', p.id, 'Dodoma', NULL, 'ps@mit.go.tz', 'https://www.mit.go.tz',
           'publie', 'publique', 'https://www.tbs.go.tz/uploads/speeches/docs/en-1779705393-HOTUBA%20YA%20BAJETI%20%20YA%20WIZARA%20FINAL%20KWA%20MWAKA%202026-27%20TO%20BUNGE_compressed.pdf', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'TZ'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- UG · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministry of Trade, Industry and Cooperatives',
           'Ministère chargé de la politique commerciale, industrielle et coopérative de l''Ouganda. Il suit les accords commerciaux régionaux et accompagne les opérateurs sur les questions d''échanges extérieurs.',
           'national', p.id, 'Kampala', '+256 312 324 000', NULL, 'https://www.mtic.go.ug',
           'publie', 'publique', 'https://www.mtic.go.ug/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'UG'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- ZA · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Department of Trade, Industry and Competition (the dtic)',
           'Département sud-africain chargé du commerce, de l''industrie et de la concurrence, qui conduit la politique commerciale et les négociations, dont la ZLECAf. Il gère aussi des dispositifs d''aide à l''exportation et à l''investissement.',
           'national', p.id, 'Pretoria', '0861 843 384', 'contactus@thedtic.gov.za', 'https://www.thedtic.gov.za',
           'publie', 'publique', 'https://www.gov.za/about-government/contact-directory/departments/trade-industry-and-competition-department', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'ZA'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- ZA · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'South African Chamber of Commerce and Industry (SACCI)',
           'Organisation nationale qui fédère les chambres de commerce sud-africaines et représente les entreprises auprès du gouvernement. Elle oriente les exportateurs et importateurs vers le réseau des chambres locales.',
           'national', p.id, 'Johannesburg', '+27 11 446 3800', 'info@sacci.org.za', 'https://sacci.org.za',
           'publie', 'publique', 'https://sacci.org.za/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'ZA'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- ZM · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Zambia Chamber of Commerce and Industry (ZACCI)',
           'Chambre nationale de commerce et d''industrie de la Zambie, qui représente le secteur privé et accompagne les entreprises dans leurs échanges. Elle est installée sur le site de la foire de Lusaka.',
           'national', p.id, 'Lusaka', '+260 211 253 007', 'secretariat@zacci.co.zm', 'https://www.zacci.co.zm',
           'publie', 'publique', 'https://www.zacci.co.zm/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'ZM'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- ZW · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministry of Industry and Commerce',
           'Ministère zimbabwéen chargé de l''industrialisation et du commerce. Il fixe les règles de l''activité commerciale et soutient le développement des filières industrielles tournées vers l''export.',
           'national', p.id, 'Harare', '+263 242 791823', 'info@mic.gov.zw', 'https://www.mic.gov.zw',
           'publie', 'publique', 'https://www.mic.gov.zw/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'ZW'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- ZW · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Zimbabwe National Chamber of Commerce (ZNCC)',
           'Chambre nationale de commerce du Zimbabwe, qui représente les entreprises auprès du gouvernement et leur propose informations et services commerciaux.',
           'national', p.id, 'Harare', '+263 24 277 0551', 'info@zncc.co.zw', 'https://www.zncc.co.zw',
           'publie', 'publique', 'https://www.zncc.co.zw/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'ZW'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

END $$;

COMMIT;
