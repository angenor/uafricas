-- ════════════════════════════════════════════════════════════════════════════
-- Seed 022 — AfroZMarket : filières de départ des pays d'Afrique
-- ════════════════════════════════════════════════════════════════════════════
-- Suppose la migration 56. Idempotent : rejouable sans doublon ; une filière
-- déjà posée pour un pays n'est pas modifiée (le back-office a le dernier mot).
--
-- Source : principales exportations de chaque pays, d'après l'Observatoire de
-- la complexité économique (OEC) et les profils pays de la CNUCED, arrondies en
-- grandes filières. C'est un POINT DE DÉPART à relire pays par pays dans le
-- back-office (/admin/marche/filieres) : une filière émergente (gaz ivoirien,
-- pétrole sénégalais, lithium malien) peut y être ajoutée ou déplacée.
--
-- Le Sahara occidental n'a pas de filières semées : son statut est disputé,
-- et le site suit la position des Nations Unies (territoire non autonome).
--
-- Application :
--   docker exec -i uafricas_postgres psql -U uafricas -d africans_db < 022_zlecaf_filieres.sql

BEGIN;

INSERT INTO marketplace.filiere (slug, nom, famille) VALUES
    -- Agriculture et forêt
    ('cacao',              'Cacao',                                   'agriculture'),
    ('cafe',               'Café',                                    'agriculture'),
    ('the',                'Thé',                                     'agriculture'),
    ('anacarde',           'Anacarde (noix de cajou)',                'agriculture'),
    ('coton',              'Coton',                                   'agriculture'),
    ('caoutchouc',         'Caoutchouc naturel',                      'agriculture'),
    ('huile-de-palme',     'Huile de palme',                          'agriculture'),
    ('banane',             'Banane',                                  'agriculture'),
    ('ananas',             'Ananas',                                  'agriculture'),
    ('arachide',           'Arachide',                                'agriculture'),
    ('sesame',             'Sésame',                                  'agriculture'),
    ('karite',             'Karité',                                  'agriculture'),
    ('vanille',            'Vanille',                                 'agriculture'),
    ('girofle',            'Girofle',                                 'agriculture'),
    ('tabac',              'Tabac',                                   'agriculture'),
    ('sucre',              'Sucre de canne',                          'agriculture'),
    ('fleurs-coupees',     'Fleurs coupées',                          'agriculture'),
    ('agrumes',            'Agrumes',                                 'agriculture'),
    ('huile-d-olive',      'Huile d''olive',                          'agriculture'),
    ('dattes',             'Dattes',                                  'agriculture'),
    ('fruits-legumes',     'Fruits et légumes',                       'agriculture'),
    ('soja',               'Soja',                                    'agriculture'),
    ('gommes-resines',     'Gommes et résines (gomme arabique, encens)', 'agriculture'),
    ('bois',               'Bois et produits forestiers',             'agriculture'),
    -- Pêche et élevage
    ('peche',              'Pêche et produits de la mer',             'peche_elevage'),
    ('betail',             'Bétail et viande',                        'peche_elevage'),
    ('cuir',               'Cuirs et peaux',                          'peche_elevage'),
    ('laine',              'Laine et mohair',                         'peche_elevage'),
    -- Mines
    ('or',                 'Or',                                      'mines'),
    ('diamant',            'Diamant',                                 'mines'),
    ('pierres-precieuses', 'Pierres précieuses (émeraude, rubis…)',   'mines'),
    ('cuivre',             'Cuivre',                                  'mines'),
    ('cobalt',             'Cobalt',                                  'mines'),
    ('fer',                'Minerai de fer',                          'mines'),
    ('bauxite',            'Bauxite',                                 'mines'),
    ('manganese',          'Manganèse',                               'mines'),
    ('uranium',            'Uranium',                                 'mines'),
    ('phosphate',          'Phosphate',                               'mines'),
    ('platine',            'Platine et métaux du groupe',             'mines'),
    ('chrome',             'Chrome',                                  'mines'),
    ('zinc',               'Zinc',                                    'mines'),
    ('nickel',             'Nickel',                                  'mines'),
    ('etain',              'Étain',                                   'mines'),
    ('coltan',             'Coltan (tantale)',                        'mines'),
    ('lithium',            'Lithium',                                 'mines'),
    ('graphite',           'Graphite',                                'mines'),
    ('charbon',            'Charbon',                                 'mines'),
    ('titane',             'Sables minéraux (titane, zircon)',        'mines'),
    ('sel',                'Sel',                                     'mines'),
    -- Énergie
    ('petrole',            'Pétrole',                                 'energie'),
    ('gaz-naturel',        'Gaz naturel',                             'energie'),
    -- Industrie
    ('engrais',            'Engrais',                                 'industrie'),
    ('ciment',             'Ciment',                                  'industrie'),
    ('textile-habillement','Textile et habillement',                  'industrie'),
    ('automobile',         'Automobile',                              'industrie'),
    ('aluminium',          'Aluminium',                               'industrie'),
    ('materiel-electrique','Matériel électrique (câbles, faisceaux)', 'industrie'),
    -- Services
    ('tourisme',           'Tourisme',                                'services'),
    ('transport-logistique','Transport et logistique portuaire',      'services')
ON CONFLICT (slug) DO NOTHING;

-- Filières par pays, dans l'ordre d'importance (rang = position dans la liste).
CREATE TEMP TABLE donnees_filieres ON COMMIT DROP AS
SELECT d.iso2, f.slug, f.rang::smallint AS rang
FROM (VALUES
    ('AO', ARRAY['petrole','diamant','gaz-naturel','peche','cafe']),
    ('BF', ARRAY['or','coton','anacarde','sesame','betail','karite']),
    ('BI', ARRAY['cafe','the','or','etain']),
    ('BJ', ARRAY['coton','anacarde','soja','karite','ananas']),
    ('BW', ARRAY['diamant','cuivre','nickel','betail','tourisme']),
    ('CD', ARRAY['cobalt','cuivre','or','diamant','coltan','petrole','cafe']),
    ('CF', ARRAY['bois','diamant','or','coton','cafe']),
    ('CG', ARRAY['petrole','bois','cuivre','gaz-naturel']),
    ('CI', ARRAY['cacao','or','petrole','anacarde','caoutchouc','huile-de-palme','cafe','gaz-naturel','banane']),
    ('CM', ARRAY['petrole','cacao','bois','gaz-naturel','banane','cafe','coton','caoutchouc']),
    ('CV', ARRAY['peche','tourisme','textile-habillement']),
    ('DJ', ARRAY['transport-logistique','betail','sel']),
    ('DZ', ARRAY['petrole','gaz-naturel','engrais','phosphate','dattes']),
    ('EG', ARRAY['petrole','gaz-naturel','engrais','agrumes','coton','tourisme','transport-logistique']),
    ('ER', ARRAY['or','cuivre','zinc','peche']),
    ('ET', ARRAY['cafe','sesame','fleurs-coupees','or','betail','cuir']),
    ('GA', ARRAY['petrole','manganese','bois','huile-de-palme']),
    ('GH', ARRAY['or','cacao','petrole','anacarde','manganese','bauxite']),
    ('GM', ARRAY['arachide','anacarde','bois','peche','tourisme']),
    ('GN', ARRAY['bauxite','or','fer','anacarde','cafe']),
    ('GQ', ARRAY['petrole','gaz-naturel','bois','cacao']),
    ('GW', ARRAY['anacarde','peche','bois']),
    ('KE', ARRAY['the','fleurs-coupees','cafe','fruits-legumes','textile-habillement','tourisme']),
    ('KM', ARRAY['vanille','girofle','peche','tourisme']),
    ('LR', ARRAY['or','fer','caoutchouc','bois','huile-de-palme']),
    ('LS', ARRAY['diamant','textile-habillement','laine']),
    ('LY', ARRAY['petrole','gaz-naturel','dattes']),
    ('MA', ARRAY['phosphate','engrais','automobile','textile-habillement','agrumes','peche','huile-d-olive','tourisme']),
    ('MG', ARRAY['vanille','nickel','cobalt','girofle','textile-habillement','graphite','peche']),
    ('ML', ARRAY['or','coton','betail','anacarde','sesame','lithium']),
    ('MR', ARRAY['fer','or','peche','cuivre']),
    ('MU', ARRAY['sucre','textile-habillement','peche','tourisme']),
    ('MW', ARRAY['tabac','the','sucre','arachide']),
    ('MZ', ARRAY['charbon','aluminium','gaz-naturel','titane','tabac','sucre']),
    ('NA', ARRAY['diamant','uranium','cuivre','or','zinc','peche','betail']),
    ('NE', ARRAY['uranium','petrole','or','betail','fruits-legumes']),
    ('NG', ARRAY['petrole','gaz-naturel','cacao','sesame','anacarde','engrais']),
    ('RW', ARRAY['cafe','the','etain','coltan','or','tourisme']),
    ('SC', ARRAY['peche','tourisme']),
    ('SD', ARRAY['or','betail','sesame','gommes-resines','arachide','petrole']),
    ('SL', ARRAY['diamant','fer','titane','bauxite','cacao']),
    ('SN', ARRAY['or','phosphate','peche','arachide','petrole','gaz-naturel','titane','ciment']),
    ('SO', ARRAY['betail','sesame','peche','banane','gommes-resines']),
    ('SS', ARRAY['petrole','betail','gommes-resines','bois']),
    ('ST', ARRAY['cacao','huile-de-palme','cafe','tourisme']),
    ('SZ', ARRAY['sucre','agrumes','bois','textile-habillement']),
    ('TD', ARRAY['petrole','coton','betail','gommes-resines','or','sesame']),
    ('TG', ARRAY['phosphate','coton','soja','cafe','cacao','ciment']),
    ('TN', ARRAY['huile-d-olive','dattes','textile-habillement','materiel-electrique','phosphate','engrais','tourisme']),
    ('TZ', ARRAY['or','anacarde','tabac','cafe','sesame','gaz-naturel','tourisme']),
    ('UG', ARRAY['cafe','or','peche','the','tabac','cacao']),
    ('ZA', ARRAY['platine','or','charbon','fer','automobile','diamant','chrome','manganese','agrumes']),
    ('ZM', ARRAY['cuivre','cobalt','pierres-precieuses','tabac','sucre']),
    ('ZW', ARRAY['or','tabac','platine','diamant','lithium','nickel','chrome'])
) AS d(iso2, filieres), unnest(d.filieres) WITH ORDINALITY AS f(slug, rang);

-- Garde : une faute de frappe dans un slug ou un code pays serait perdue en
-- silence par la jointure ; on refuse le seed à la place.
DO $$
DECLARE manquants TEXT;
BEGIN
    SELECT string_agg(DISTINCT d.slug, ', ') INTO manquants
    FROM donnees_filieres d
    WHERE NOT EXISTS (SELECT 1 FROM marketplace.filiere f WHERE f.slug = d.slug);
    IF manquants IS NOT NULL THEN
        RAISE EXCEPTION 'Filières inconnues : %', manquants;
    END IF;
    SELECT string_agg(DISTINCT d.iso2, ', ') INTO manquants
    FROM donnees_filieres d
    WHERE NOT EXISTS (SELECT 1 FROM shared.pays p WHERE upper(p.code_iso2) = d.iso2);
    IF manquants IS NOT NULL THEN
        RAISE EXCEPTION 'Codes pays inconnus : %', manquants;
    END IF;
END $$;

INSERT INTO marketplace.filiere_pays (pays_id, filiere_id, rang)
SELECT p.id, fi.id, d.rang
FROM donnees_filieres d
JOIN shared.pays p ON upper(p.code_iso2) = d.iso2
JOIN marketplace.filiere fi ON fi.slug = d.slug
ON CONFLICT (pays_id, filiere_id) DO NOTHING;

COMMIT;
