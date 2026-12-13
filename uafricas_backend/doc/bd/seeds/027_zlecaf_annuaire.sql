-- ════════════════════════════════════════════════════════════════════════════
-- Seed 027 — AfroZMarket : normalisation, points focaux ZLECAf, institutions manquantes
-- ════════════════════════════════════════════════════════════════════════════
-- GÉNÉRÉ par seeds/outils/generer_027_zlecaf_annuaire.py depuis
-- zlecaf_annuaire_complement.json : ne pas modifier à la main.
-- 59 fiches (6 autorite_commerce, 5 chambre_commerce, 48 normes_controle) sur 48 pays,
-- relevées le 2026-12-13 ; contacts lus sur la page officielle citée en source.
-- Ce qui reste introuvable est listé dans le JSON (`manquants`).
--
-- Suppose les migrations 56 et 62 et les seeds 022 et 024. Idempotent : une
-- fiche publique déjà présente (pays, type, nom) n'est pas réécrite.
--
-- Application :
--   docker exec -i uafricas_postgres psql -U uafricas -d africans_db < 027_zlecaf_annuaire.sql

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
        RAISE EXCEPTION 'Seed 027 : aucun compte administrateur pour tenir les fiches publiques';
    END IF;

    -- AO · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Instituto Nacional de Infraestruturas da Qualidade (INIQ)',
           'Institut public angolais qui pilote le système national de qualité : normes techniques, métrologie, certification et accréditation des organismes d''évaluation de la conformité, autorisations d''importation de certains produits.',
           'national', p.id, 'Luanda', '+244 932 604 119', 'geral@iniq.gov.ao', 'http://www.iniq.gov.ao',
           'publie', 'publique', 'https://www.iso.org/member/316519.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'AO'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- BF · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Agence Burkinabé de Normalisation, de Métrologie et de la Qualité (ABNORM)',
           'Seul organisme national chargé d''élaborer les normes burkinabè, d''assurer la métrologie et de promouvoir la qualité ; c''est l''interlocuteur des entreprises pour la conformité et la certification de leurs produits.',
           'national', p.id, 'Ouagadougou', '+226 50 32 40 42', NULL, NULL,
           'publie', 'publique', 'https://committee.iso.org/member/269997.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'BF'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- BI · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Bureau Burundais de Normalisation et Contrôle de la Qualité (BBN)',
           'Organisme public chargé d''adopter les normes burundaises, de contrôler la qualité des produits locaux et importés et de délivrer les certificats de conformité utiles à l''exportation.',
           'national', p.id, 'Bujumbura', '+257 22 22 15 77', 'info@bbnburundi.org', 'https://bbnburundi.org',
           'publie', 'publique', 'https://bbnburundi.org/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'BI'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- BJ · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Agence Nationale de Normalisation, de Métrologie et du Contrôle Qualité (ANM)',
           'Organisme public béninois chargé de la normalisation, de la métrologie légale, de la certification et du contrôle de la qualité des produits ; il élabore et vend les normes nationales et vérifie les instruments de mesure utilisés dans le commerce.',
           'national', p.id, 'Cotonou', '+229 69 37 45 46', 'info@anm.bj', 'https://www.anm.bj/fr',
           'publie', 'publique', 'https://www.anm.bj/fr', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'BJ'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- BW · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Botswana Bureau of Standards (BOBS)',
           'Organisme national de normalisation du Botswana : normes, certification des produits et des systèmes, essais et métrologie pour les biens locaux comme importés.',
           'national', p.id, 'Gaborone', '+267 390 3200', 'infoc@hq.bobstandards.bw', 'http://www.bobstandards.bw',
           'publie', 'publique', 'https://www.iso.org/member/1753.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'BW'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- CD · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Office Congolais de Contrôle (OCC)',
           'Organisme public de la RDC chargé du contrôle de la qualité et de la quantité des marchandises à l''import et à l''export, de la normalisation et de la métrologie ; il représente le pays à l''ISO.',
           'national', p.id, 'Kinshasa', '+243 81 811 5737', NULL, 'https://www.occ.cd',
           'publie', 'publique', 'https://committee.iso.org/member/308894.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'CD'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- CG · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Agence Congolaise de Normalisation et de la Qualité (ACONOQ)',
           'Organisme national de normalisation du Congo, placé sous la tutelle du ministère de l''Industrie, qui élabore les normes, promeut la qualité et évalue la conformité des produits.',
           'national', p.id, 'Brazzaville', NULL, 'contact@aconoq.cg', NULL,
           'publie', 'publique', 'https://committee.iso.org/es/sites/isoorg/contents/data/member/11/49/11493926.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'CG'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- CI · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Côte d''Ivoire Normalisation (CODINORM)',
           'Organisme national de normalisation ivoirien, créé conjointement par l''État et le secteur privé ; il élabore les normes, certifie les produits et systèmes de management et représente le pays à l''ISO.',
           'national', p.id, 'Abidjan', NULL, NULL, 'https://www.codinorm.ci',
           'publie', 'publique', 'https://committee.iso.org/member/1674.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'CI'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- CM · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Agence des Normes et de la Qualité (ANOR)',
           'Organisme national de normalisation du Cameroun : elle élabore les normes camerounaises, certifie les produits et contrôle la conformité des marchandises importées et exportées.',
           'national', p.id, 'Yaoundé', '+237 692 25 77 77', 'contact@anor.cm', 'https://anor.cm',
           'publie', 'publique', 'https://anor.cm/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'CM'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- CV · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Instituto de Gestão da Qualidade e da Propriedade Intelectual (IGQPI)',
           'Institut public cap-verdien qui pilote le système national de la qualité (normalisation, métrologie, évaluation de la conformité) et la protection de la propriété intellectuelle, utile aux exportateurs pour la certification et les marques.',
           'national', p.id, 'Praia', '+238 260 43 40', 'geraligqpi@igqpi.gov.cv', 'https://igqpi.cv',
           'publie', 'publique', 'https://igqpi.cv', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'CV'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- DJ · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministère du Commerce et du Tourisme',
           'Ministère djiboutien chargé du commerce : il encadre l''activité commerciale, l''approvisionnement du marché et la protection des consommateurs.',
           'national', p.id, 'Djibouti', '+253 21 32 54 41', 'contact@commerce.gouv.dj', NULL,
           'publie', 'publique', 'https://www.presidence.dj/composition', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'DJ'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- DJ · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Chambre de Commerce de Djibouti (CCD)',
           'Chambre consulaire de Djibouti : elle représente les entreprises, les accompagne à l''international et organise forums et missions d''affaires.',
           'national', p.id, 'Djibouti', '+253 21 35 10 70', 'ccd@ccd.dj', NULL,
           'publie', 'publique', 'https://ccd.dj/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'DJ'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- DJ · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Agence Djiboutienne de Normalisation et de la Qualité (ADN)',
           'Agence nationale de normalisation de Djibouti : elle élabore et fait appliquer les normes, et assure métrologie légale, inspection et certification des produits.',
           'national', p.id, 'Djibouti', '+253 21 35 60 71', NULL, NULL,
           'publie', 'publique', 'https://committee.iso.org/member/10466380.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'DJ'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- DZ · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministère du Commerce Extérieur et de la Promotion des Exportations',
           'Ministère algérien chargé des échanges extérieurs : accords commerciaux dont la ZLECAf, règles d''origine, encadrement des importations et soutien aux exportateurs.',
           'national', p.id, 'Alger', NULL, NULL, 'https://www.mcepe.gov.dz',
           'publie', 'publique', 'https://www.mcepe.gov.dz/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'DZ'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- DZ · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Institut Algérien de Normalisation (IANOR)',
           'Organisme national de normalisation : il élabore les normes algériennes, gère la marque de conformité et tient le point d''information OMC sur les obstacles techniques au commerce.',
           'national', p.id, 'Alger', '+213 21 78 21 35', 'dg@ianor.dz', 'http://www.ianor.dz',
           'publie', 'publique', 'https://www.iso.org/member/1499.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'DZ'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- EG · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministry of Investment and Foreign Trade',
           'Ministère égyptien qui réunit depuis 2024 l''investissement et le commerce extérieur : accords commerciaux, affaires OMC, défense commerciale et facilitation des échanges.',
           'national', p.id, 'Nouvelle Capitale administrative', NULL, 'info@mift.gov.eg', 'https://www.mift.gov.eg',
           'publie', 'publique', 'https://www.mift.gov.eg/contact/index?page=Index', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'EG'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- EG · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Egyptian Organization for Standardization and Quality (EOS)',
           'Seule autorité égyptienne chargée des normes, du contrôle de qualité et de la métrologie ; elle délivre les marques de conformité et de qualité exigées pour de nombreux produits.',
           'national', p.id, 'Le Caire', '+20 2 2284 5528', 'eos@eos.org.eg', 'http://www.eos.org.eg',
           'publie', 'publique', 'https://www.iso.org/member/1700.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'EG'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- ER · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Eritrean Standards Institution (ESI)',
           'Institut érythréen de normalisation : il publie les normes nationales, délivre la marque de conformité et assure la métrologie légale des instruments de commerce.',
           'national', p.id, 'Asmara', '+291 1 122005', 'eristand@tse.com.er', NULL,
           'publie', 'publique', 'https://committee.iso.org/member/318778.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'ER'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- ET · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Institute of Ethiopian Standards (IES)',
           'Institut éthiopien de normalisation : il élabore les normes nationales et gère la marque de conformité qui facilite l''accès des produits éthiopiens aux marchés.',
           'national', p.id, 'Addis-Abeba', '+251 11 646 0111', NULL, 'https://ies.gov.et',
           'publie', 'publique', 'https://ies.gov.et/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'ET'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- GA · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Agence Gabonaise de Normalisation (AGANOR)',
           'Établissement public gabonais chargé de la normalisation, de l''évaluation de la conformité et de la métrologie ; il fixe notamment les normes obligatoires que doivent respecter les produits mis sur le marché.',
           'national', p.id, 'Libreville', '+241 01 45 05 78', 'aganor.gabon@gmail.com', NULL,
           'publie', 'publique', 'https://committee.iso.org/member/548909.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'GA'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- GH · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Ghana Standards Authority (GSA)',
           'Autorité publique ghanéenne de la normalisation, de la métrologie, des essais, de l''inspection et de la certification ; elle délivre les certifications de produits exigées à l''importation comme à l''exportation.',
           'national', p.id, 'Accra', '+233 30 250 0065', 'gsadir@gsa.gov.gh', 'https://gsa.gov.gh',
           'publie', 'publique', 'https://gsa.gov.gh/contact/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'GH'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- GM · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'The Gambia Standards Bureau (TGSB)',
           'Bureau national gambien de normalisation, créé par une loi de 2010, qui élabore les normes, assure la métrologie et l''évaluation de la conformité des produits échangés.',
           'national', p.id, 'Serrekunda', '+220 446 4210', 'info@tgsb.gm', 'https://tgsb.gm',
           'publie', 'publique', 'https://gambia.gov.gm/?p=7095', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'GM'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- KE · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Kenya Bureau of Standards (KEBS)',
           'Organisme national de normalisation du Kenya : il élabore les normes kényanes, certifie les produits et contrôle la conformité des importations et des exportations.',
           'national', p.id, 'Nairobi', '+254 20 6948000', 'info@kebs.go.ke', 'https://kebs.go.ke',
           'publie', 'publique', 'https://kebs.go.ke/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'KE'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- LR · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Liberia Standards Authority (LiSA)',
           'Organisme national de normalisation du Libéria, qui élabore les normes nationales et accompagne les entreprises dans la mise en conformité de leurs produits. Membre correspondant de l''ISO.',
           'national', p.id, 'Monrovia', '+231 773 985 919', 'info@lisa.gov.lr', 'https://www.lisa.gov.lr',
           'publie', 'publique', 'https://committee.iso.org/member/11464839.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'LR'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- LS · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Lesotho Standards Institution (LSI)',
           'Organisme national de normalisation du Lesotho, rattaché au ministère du Commerce ; il représente le pays auprès de l''ISO et accompagne la mise en conformité des produits.',
           'national', p.id, 'Maseru', '+266 5660 1626', 'admin.lsi@gov.ls', NULL,
           'publie', 'publique', 'https://www.iso.org/member/308886.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'LS'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- LY · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Libyan National Centre for Standardization and Metrology (LNCSM)',
           'Organisme public libyen de normalisation et de métrologie : il adopte les normes applicables aux biens et services et attribue la marque de qualité libyenne.',
           'national', p.id, 'Tripoli', NULL, 'info@lncsm.org.ly', 'http://www.lncsm.org.ly',
           'publie', 'publique', 'https://www.iso.org/member/1890.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'LY'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- MA · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Institut Marocain de Normalisation (IMANOR)',
           'Organisme national de normalisation du Maroc : il produit et diffuse les normes marocaines et certifie la conformité des produits et des entreprises.',
           'national', p.id, 'Rabat', '+212 5 37 57 19 48', 'imanor@imanor.gov.ma', 'https://www.imanor.gov.ma/',
           'publie', 'publique', 'https://www.iso.org/member/1931.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'MA'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- MG · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Bureau de Normes de Madagascar (BNM)',
           'Organisme national de normalisation de Madagascar : il élabore les normes malgaches et accompagne la certification des produits, y compris à l''export.',
           'national', p.id, 'Antananarivo', '+261 20 22 279 70', NULL, 'https://www.bnm.mg',
           'publie', 'publique', 'https://committee.iso.org/member/1971.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'MG'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- ML · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Chambre de Commerce et d''Industrie du Mali (CCIM)',
           'Chambre consulaire qui représente les commerçants et industriels maliens, informe sur les opportunités d''affaires et organise des foires commerciales, dont la Foire Exposition Internationale de Bamako.',
           'national', p.id, 'Bamako', '+223 20 22 50 36', 'info@cci.ml', 'https://www.cci.ml',
           'publie', 'publique', 'https://www.cci.ml', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'ML'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- ML · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Agence Malienne de Normalisation et de Promotion de la Qualité (AMANORM)',
           'Agence publique chargée d''élaborer les normes maliennes et de promouvoir la qualité des produits, un appui pour les exportateurs qui doivent prouver la conformité de leurs marchandises.',
           'national', p.id, 'Bamako', '+223 20 21 06 37', 'amanormmali@yahoo.fr', NULL,
           'publie', 'publique', 'https://committee.iso.org/member/1915.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'ML'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- MR · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Chambre de Commerce, d''Industrie et d''Agriculture de Mauritanie (CCIAM)',
           'Chambre consulaire mauritanienne qui représente les entreprises du commerce, de l''industrie et de l''agriculture et les met en relation avec des partenaires étrangers.',
           'national', p.id, 'Nouakchott', '+222 45 25 22 14', 'info@cciam.mr', 'https://www.cciam.mr',
           'publie', 'publique', 'https://www.cciam.mr/fr/accueil/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'MR'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- MR · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Office National de la Normalisation et de la Métrologie (ONANOR)',
           'Office public mauritanien chargé de la normalisation, de la métrologie et de la certification ; il publie les normes nationales et vérifie la conformité des produits mis sur le marché.',
           'national', p.id, 'Nouakchott', '+222 45 25 45 00', 'contact@onanor.ep.gov.mr', 'https://onanor.mr',
           'publie', 'publique', 'https://committee.iso.org/member/576513.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'MR'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- MU · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Mauritius Standards Bureau (MSB)',
           'Bureau mauricien des normes : il élabore les normes nationales et propose essais, étalonnage et certification aux entreprises exportatrices et importatrices.',
           'national', p.id, 'Moka', '+230 433 3648', 'msb@intnet.mu', 'https://msb.intnet.mu',
           'publie', 'publique', 'https://committee.iso.org/member/1944.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'MU'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- MW · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Malawi Bureau of Standards (MBS)',
           'Organisme national de normalisation du Malawi : il prépare les normes, contrôle la conformité des produits et gère le système national de métrologie.',
           'national', p.id, 'Blantyre', '+265 1 870 488', 'mbs@mbsmw.org', 'http://www.mbsmw.org',
           'publie', 'publique', 'https://www.iso.org/member/1921.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'MW'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- MZ · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Instituto Nacional de Normalização e Qualidade (INNOQ)',
           'Institut national mozambicain de normalisation et de qualité : normes, métrologie et certification des produits destinés au marché intérieur et à l''export.',
           'national', p.id, 'Maputo', '+258 21 303 822', NULL, 'http://www.innoq.gov.mz',
           'publie', 'publique', 'https://www.iso.org/organization/1978.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'MZ'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- NA · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Namibian Standards Institution (NSI)',
           'Organisme national de normalisation de la Namibie : il promeut les normes et l''assurance qualité dans l''industrie et le commerce pour faciliter l''accès aux marchés.',
           'national', p.id, 'Windhoek', '+264 61 386 400', NULL, 'http://www.nsi.com.na',
           'publie', 'publique', 'https://www.iso.org/member/1569.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'NA'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- NE · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Agence Nigérienne de Normalisation, de Métrologie et de Certification (ANMC)',
           'Agence nationale du Niger qui adopte les normes, assure la métrologie légale et certifie les produits, ce qui permet aux entreprises de faire attester la qualité de leurs marchandises.',
           'national', p.id, 'Niamey', '+227 20 32 42 54', 'anmcniger2019@gmail.com', NULL,
           'publie', 'publique', 'https://committee.iso.org/member/326615.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'NE'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- NG · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Nigeria AfCFTA Coordination Office (ex-National Action Committee on AfCFTA, NAC-AfCFTA)',
           'Bureau rattaché au ministère fédéral de l''Industrie, du Commerce et de l''Investissement qui coordonne la mise en œuvre de la ZLECAf au Nigeria et informe les entreprises sur les règles et avantages de l''accord.',
           'national', p.id, 'Abuja', '+234 704 776 3651', 'info@ngrafcfta.gov.ng', 'https://ngrafcfta.gov.ng',
           'publie', 'publique', 'https://ngrafcfta.gov.ng/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'NG'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- NG · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Standards Organisation of Nigeria (SON)',
           'Organisme fédéral nigérian qui fixe les normes de qualité, certifie les produits locaux et contrôle la conformité des marchandises importées.',
           'national', p.id, 'Abuja', '+234 1 270 8247', 'info@son.gov.ng', 'https://son.gov.ng',
           'publie', 'publique', 'https://committee.iso.org/member/1982.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'NG'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- RW · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Rwanda Standards Board (RSB)',
           'Établissement public qui publie les normes rwandaises, certifie les produits et services et assure la métrologie, afin de faciliter l''accès des produits rwandais aux marchés régionaux.',
           'national', p.id, 'Kigali', '+250 788 303 492', 'info@rsb.gov.rw', 'https://www.rsb.gov.rw',
           'publie', 'publique', 'https://www.rsb.gov.rw/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'RW'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- SC · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Seychelles Bureau of Standards (SBS)',
           'Bureau seychellois des normes : il élabore les normes, certifie produits et systèmes et vérifie les instruments de pesage utilisés dans le commerce.',
           'national', p.id, 'Victoria', '+248 438 0400', 'sbsorg@seychelles.net', 'https://sbs.sc',
           'publie', 'publique', 'https://sbs.sc/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'SC'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- SD · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Sudanese Standards and Metrology Organization (SSMO)',
           'Organisme soudanais de normalisation et de métrologie : il fixe les normes, contrôle les produits aux frontières et dans les ports et vérifie les mesures commerciales.',
           'national', p.id, 'Khartoum', '+249 183 796 956', 'media@ssmo.gov.sd', 'https://www.ssmo.gov.sd',
           'publie', 'publique', 'https://www.ssmo.gov.sd/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'SD'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- SL · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Sierra Leone Chamber of Commerce, Industry and Agriculture (SLCCIA)',
           'Chambre de commerce nationale de la Sierra Leone, qui fédère les entreprises membres et défend leurs intérêts dans l''investissement, la promotion commerciale et le développement des affaires.',
           'national', p.id, 'Freetown', '+232 80 102 030', 'info@slccia.sl', 'https://slccia.sl',
           'publie', 'publique', 'https://slccia.sl/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'SL'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- SL · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Sierra Leone Standards Bureau (SLSB)',
           'Bureau national de normalisation de la Sierra Leone, chargé des normes, des essais et du contrôle de la qualité des produits fabriqués ou importés.',
           'national', p.id, 'Freetown', '+232 78 334 134', 'slsb2009@yahoo.com', 'https://slsb.gov.sl/',
           'publie', 'publique', 'https://committee.iso.org/member/576517.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'SL'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- SN · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Association Sénégalaise de Normalisation (ASN)',
           'Organisme national de normalisation du Sénégal : il élabore et diffuse les normes sénégalaises et délivre des certifications de conformité aux produits.',
           'national', p.id, 'Dakar', '+221 33 829 58 25', 'asn@asn.sn', 'https://www.asn.sn',
           'publie', 'publique', 'https://committee.iso.org/member/2068.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'SN'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- SO · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Somali Bureau of Standards (SoBS)',
           'Bureau somalien des normes : il établit les normes nationales, délivre les certificats et marques de qualité et contrôle la conformité des produits.',
           'national', p.id, 'Mogadiscio', '+252 61 0742473', 'info@sobs.gov.so', 'https://sobs.gov.so',
           'publie', 'publique', 'https://committee.iso.org/member/8867946.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'SO'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- SS · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Ministry of Trade and Industry',
           'Ministère du Commerce et de l''Industrie du Soudan du Sud : il définit la politique commerciale, délivre licences et enregistrements d''entreprises et facilite le commerce transfrontalier.',
           'national', p.id, 'Djouba', NULL, 'info@mti.gov.ss', 'https://www.mti.gov.ss',
           'publie', 'publique', 'https://www.mti.gov.ss/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'SS'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- SS · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'South Sudan National Bureau of Standards (SSNBS)',
           'Bureau national des normes du Soudan du Sud : il définit les normes et contrôle la qualité des marchandises, notamment importées, avant leur vente.',
           'national', p.id, 'Djouba', '+211 927 961 994', 'info@ssnbs.gov.ss', 'https://ssnbs.gov.ss',
           'publie', 'publique', 'https://ssnbs.gov.ss/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'SS'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- SZ · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Eswatini Standards Authority (ESWASA)',
           'Autorité nationale de normalisation de l''Eswatini : elle déclare les normes nationales et propose information, essais et appui aux entreprises qui veulent s''y conformer.',
           'national', p.id, 'Matsapha', '+268 2518 4610', 'info@swasa.co.sz', 'http://www.swasa.co.sz',
           'publie', 'publique', 'https://www.iso.org/member/304927.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'SZ'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- TD · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Agence Tchadienne de Normalisation (ATNOR)',
           'Organisme national de normalisation et d''évaluation de la conformité du Tchad, qui adopte les normes nationales et accompagne les entreprises vers la certification.',
           'national', p.id, 'N''Djamena', '+235 61 18 75 45', 'contact@atnor.td', 'https://www.atnor.td',
           'publie', 'publique', 'https://committee.iso.org/member/8042280.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'TD'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- TG · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Agence Togolaise de Normalisation (ATN)',
           'Agence chargée d''élaborer et d''adopter les normes togolaises, rattachée à la Haute Autorité de la Qualité et de l''Environnement (HAUQE) ; elle accompagne les entreprises vers la conformité aux normes régionales et internationales.',
           'national', p.id, 'Lomé', '+228 22 50 00 26', 'atntogo2020@gmail.com', 'https://hauqe.tg',
           'publie', 'publique', 'https://committee.iso.org/member/2143.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'TG'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- TN · autorite_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'autorite_commerce', 'Point focal ZLECAf (Département Afrique, ministère du Commerce et du Développement des Exportations)',
           'Plateforme du département Afrique du ministère tunisien du Commerce, point focal et président du Comité national de mise en œuvre de la ZLECAf : elle informe les entreprises sur la ZLECAf et le COMESA.',
           'national', p.id, 'Tunis', '+216 71 240 467', 'contact@africatradeagreements.tn', 'https://africatradeagreements.tn',
           'publie', 'publique', 'https://africatradeagreements.tn/fr/contact/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'TN'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- TN · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Institut National de la Normalisation et de la Propriété Industrielle (INNORPI)',
           'Établissement public tunisien chargé de la normalisation, de la certification des produits et des systèmes qualité, ainsi que de la protection de la propriété industrielle.',
           'national', p.id, 'Tunis', '+216 71 806 758', 'contact@innorpi.tn', 'http://www.innorpi.tn',
           'publie', 'publique', 'https://www.iso.org/member/2158.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'TN'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- TZ · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Tanzania Bureau of Standards (TBS) – Shirika la Viwango Tanzania',
           'Bureau tanzanien des normes : il fixe les normes nationales, certifie les produits et inspecte les marchandises importées avant leur mise sur le marché.',
           'national', p.id, 'Dar es Salaam', '+255 22 245 0206', 'info@tbs.go.tz', 'https://www.tbs.go.tz',
           'publie', 'publique', 'https://www.tbs.go.tz/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'TZ'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- UG · chambre_commerce
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'chambre_commerce', 'Uganda National Chamber of Commerce and Industry (UNCCI)',
           'Chambre nationale de commerce de l''Ouganda : elle représente les entreprises auprès de l''État et les aide à commercer dans la région et au-delà.',
           'national', p.id, 'Kampala', '+256 753 503035', 'info@chamberuganda.go.ug', 'https://chamberuganda.go.ug',
           'publie', 'publique', 'https://chamberuganda.go.ug/', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'UG'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- UG · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Uganda National Bureau of Standards (UNBS)',
           'Bureau ougandais des normes : il rédige les normes, inspecte les importations et les exportations et vérifie les instruments de mesure utilisés dans le commerce.',
           'national', p.id, 'Kampala', '+256 417 333 250', 'info@unbs.go.ug', 'https://www.unbs.go.ug',
           'publie', 'publique', 'https://committee.iso.org/member/308866.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'UG'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- ZA · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'South African Bureau of Standards (SABS)',
           'Organisme national sud-africain de normalisation : élaboration des normes, essais et certification ; il héberge aussi la coordination régionale des normes de la SADC.',
           'national', p.id, 'Pretoria', '+27 12 428 7911', 'wto@sabs.co.za', 'https://www.sabs.co.za/',
           'publie', 'publique', 'https://www.iso.org/member/1485.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'ZA'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- ZM · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Zambia Bureau of Standards (ZABS)',
           'Organisme national de normalisation de la Zambie : normes, essais, métrologie et programmes d''assurance qualité pour améliorer le commerce des produits zambiens.',
           'national', p.id, 'Lusaka', '+260 211 231 385', NULL, 'http://www.zabs.org.zm',
           'publie', 'publique', 'https://www.iso.org/member/2215.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'ZM'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

    -- ZW · normes_controle
    INSERT INTO marketplace.acteur_zlecaf
        (type_acteur, nom, description, portee, pays_id, ville, telephone, email, site_web,
         etat, origine, source_url, cree_par)
    SELECT 'normes_controle', 'Standards Association of Zimbabwe (SAZ)',
           'Organisme national de normalisation du Zimbabwe : il publie les normes nationales, certifie les produits, réalise essais et étalonnages et tient le point d''information OMC sur les obstacles techniques.',
           'national', p.id, 'Harare', '+263 4 882 017', 'marketing@saz.org.zw', 'http://www.saz.org.zw',
           'publie', 'publique', 'https://www.iso.org/member/308829.html', v_admin
      FROM shared.pays p WHERE p.code_iso2 = 'ZW'
    ON CONFLICT (pays_id, type_acteur, nom) WHERE origine = 'publique' AND deleted_at IS NULL DO NOTHING;

END $$;

COMMIT;
