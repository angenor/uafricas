-- ════════════════════════════════════════════════════════════════════
-- 74_i18n_renommages_menu.sql — nouveaux noms du menu (cahier des charges
-- du 12/12/2026) dans les textes d'interface déjà semés.
-- ════════════════════════════════════════════════════════════════════
--
--  Données seules, rejouable. Suppose 39_i18n, 39b_i18n_seed, 61 et 72.
--
--    AfroZMarket                    → AfroZmarket
--    Goodhabits                     → Goodways
--    Africa-culture (et variantes)  → Afroculture
--    Africantives (l'application)   → Africans International
--    page Télé, page Radio          → Africans Télé (en : Africans TV),
--                                     Africans Radio
--
--  Le bundle (app/i18n/locales/**) porte déjà ces noms. Mais
--  39b_i18n_seed.sql est en ON CONFLICT DO NOTHING : une base où il a déjà
--  été joué garde l'ancien texte, et l'API /api/i18n/messages le sert
--  par-dessus le bundle. Même correction que 61, dans le texte source
--  (français) et dans toutes les traductions, surcharges du back-office
--  comprises.
--
--  Les trois premiers noms ne désignent rien d'autre : remplacement partout.
--  « Africantives », « Télé » et « Radio » sont corrigés clé par clé (« la
--  télé » reste un nom commun ailleurs). Les CLÉS et les valeurs d'API
--  (goodhabits, africantives, afromarket…) ne changent pas.
-- ════════════════════════════════════════════════════════════════════

BEGIN;

-- ── 1. Noms sans ambiguïté ──────────────────────────────────────────
UPDATE shared.cle_traduction
   SET valeur_source = replace(valeur_source, 'AfroZMarket', 'AfroZmarket'),
       updated_at    = NOW()
 WHERE valeur_source LIKE '%AfroZMarket%';

UPDATE shared.traduction
   SET valeur     = replace(valeur, 'AfroZMarket', 'AfroZmarket'),
       updated_at = NOW()
 WHERE valeur LIKE '%AfroZMarket%';

UPDATE shared.cle_traduction
   SET valeur_source = replace(valeur_source, 'Goodhabits', 'Goodways'),
       updated_at    = NOW()
 WHERE valeur_source LIKE '%Goodhabits%';

UPDATE shared.traduction
   SET valeur     = replace(valeur, 'Goodhabits', 'Goodways'),
       updated_at = NOW()
 WHERE valeur LIKE '%Goodhabits%';

UPDATE shared.cle_traduction
   SET valeur_source = regexp_replace(valeur_source, '(Africa[- ][Cc]ulture|AfricaCulture)', 'Afroculture', 'g'),
       updated_at    = NOW()
 WHERE valeur_source ~ '(Africa[- ][Cc]ulture|AfricaCulture)';

UPDATE shared.traduction
   SET valeur     = regexp_replace(valeur, '(Africa[- ][Cc]ulture|AfricaCulture)', 'Afroculture', 'g'),
       updated_at = NOW()
 WHERE valeur ~ '(Africa[- ][Cc]ulture|AfricaCulture)';

-- ── 2. Africantives : toutes ces clés parlent de l'application ──────
UPDATE shared.cle_traduction
   SET valeur_source = replace(valeur_source, 'Africantives', 'Africans International'),
       updated_at    = NOW()
 WHERE valeur_source LIKE '%Africantives%'
   AND (cle LIKE 'africantives.%'
        OR cle IN ('coquille.recherche.categories.africantives',
                   'coquille.lateral.attout.liens.africantives.label'));

UPDATE shared.traduction
   SET valeur     = replace(valeur, 'Africantives', 'Africans International'),
       updated_at = NOW()
 WHERE valeur LIKE '%Africantives%'
   AND (cle LIKE 'africantives.%'
        OR cle IN ('coquille.recherche.categories.africantives',
                   'coquille.lateral.attout.liens.africantives.label'));

-- ── 3. La page Télé ─────────────────────────────────────────────────
UPDATE shared.cle_traduction
   SET valeur_source = 'Africans Télé', updated_at = NOW()
 WHERE valeur_source <> 'Africans Télé'
   AND cle IN ('media.nav.tele', 'media.nav.television', 'media.page_tele.titre',
               'media.page_medias.cartes.tele.titre', 'media.autres_medias.tele',
               'coquille.fil_ariane.tele');

UPDATE shared.traduction
   SET valeur     = CASE langue_code WHEN 'en' THEN 'Africans TV' ELSE 'Africans Télé' END,
       updated_at = NOW()
 WHERE valeur <> CASE langue_code WHEN 'en' THEN 'Africans TV' ELSE 'Africans Télé' END
   AND cle IN ('media.nav.tele', 'media.nav.television', 'media.page_tele.titre',
               'media.page_medias.cartes.tele.titre', 'media.autres_medias.tele',
               'coquille.fil_ariane.tele');

-- Titre de l'onglet : la marque devant le titre en place.
UPDATE shared.cle_traduction
   SET valeur_source = 'Africans Télé : ' || valeur_source, updated_at = NOW()
 WHERE cle = 'media.page_tele.meta_titre'
   AND valeur_source NOT LIKE 'Africans T%';

UPDATE shared.traduction
   SET valeur = CASE langue_code WHEN 'en' THEN 'Africans TV' ELSE 'Africans Télé' END
                || CASE WHEN langue_code IN ('ff', 'fr', 'ln', 'wo', 'yo') THEN ' : ' ELSE ': ' END
                || valeur,
       updated_at = NOW()
 WHERE cle = 'media.page_tele.meta_titre'
   AND valeur NOT LIKE 'Africans T%';

-- L'anglais disait encore « Africans Télé » à deux endroits.
UPDATE shared.traduction
   SET valeur = replace(valeur, 'Africans Télé', 'Africans TV'), updated_at = NOW()
 WHERE langue_code = 'en'
   AND valeur LIKE '%Africans Télé%'
   AND cle IN ('media.page_tele.c_est_quoi', 'media.page_tele_direct.meta_titre');

-- ── 4. La page Radio ────────────────────────────────────────────────
UPDATE shared.cle_traduction
   SET valeur_source = 'Africans Radio', updated_at = NOW()
 WHERE valeur_source <> 'Africans Radio'
   AND cle IN ('media.nav.radio', 'media.nav.radios', 'media.page_medias.cartes.radio.titre',
               'coquille.fil_ariane.radio', 'coquille.fil_ariane.radios');

UPDATE shared.traduction
   SET valeur = 'Africans Radio', updated_at = NOW()
 WHERE valeur <> 'Africans Radio'
   AND cle IN ('media.nav.radio', 'media.nav.radios', 'media.page_medias.cartes.radio.titre',
               'coquille.fil_ariane.radio', 'coquille.fil_ariane.radios');

-- ── 5. La phrase qui nomme les deux pages ───────────────────────────
CREATE TEMP TABLE renommage_pages_medias (langue_code VARCHAR(10), valeur TEXT) ON COMMIT DROP;
INSERT INTO renommage_pages_medias VALUES
    ('am', '«ይዘት አቅርብ» የሚለው አዝራር በAfricans Radio እና በAfricans Télé ገጾች ላይ ይገኛል።'),
    ('ar', 'يوجد زر « اقتراح محتوى » في صفحتي Africans Radio و Africans Télé.'),
    ('en', 'The “Submit content” button is on the Africans Radio and Africans TV pages.'),
    ('es', 'El botón «Proponer un contenido» aparece en las páginas Africans Radio y Africans Télé.'),
    ('ff', 'Butoŋ « Hollu ko nder » ina woni e hello Africans Radio e Africans Télé.'),
    ('fr', 'Le bouton « Proposer un contenu » figure sur les pages Africans Radio et Africans Télé.'),
    ('ha', 'Maɓallin "Gabatar da abun ciki" yana a shafukan Africans Radio da Africans Télé.'),
    ('ig', 'Bọtịnụ “Tụọ aro ọdịnaya” dị na peeji Africans Radio na Africans Télé.'),
    ('ln', 'Butɔ « Kopendekisa likambo » ezali na nkasa ya Africans Radio mpe Africans Télé.'),
    ('mg', 'Ao amin''ny pejy Africans Radio sy Africans Télé no misy ny bokotra «Hanolotra votoaty».'),
    ('pt', 'O botão «Propor um conteúdo» encontra-se nas páginas Africans Radio e Africans Télé.'),
    ('wo', 'Butoŋ « Digalal ab kontenu » mi ngi ci xëti Africans Radio ak Africans Télé.'),
    ('yo', 'Bọ́tìnnì « Dábàá àkóónú kan » wà lórí ojú-ìwé Africans Radio àti Africans Télé.'),
    ('zu', 'Inkinobho ethi « Phakamisa okuqukethwe » itholakala emakhasini i-Africans Radio ne-Africans Télé.');

UPDATE shared.cle_traduction c
   SET valeur_source = r.valeur, updated_at = NOW()
  FROM renommage_pages_medias r
 WHERE r.langue_code = 'fr'
   AND c.cle = 'media.page_propositions.vide_conseil'
   AND c.valeur_source <> r.valeur;

UPDATE shared.traduction t
   SET valeur = r.valeur, updated_at = NOW()
  FROM renommage_pages_medias r
 WHERE t.langue_code = r.langue_code
   AND t.cle = 'media.page_propositions.vide_conseil'
   AND t.valeur <> r.valeur;

-- ── 6. Clés retirées du bundle (l'ancien menu ; traductions en cascade)
DELETE FROM shared.cle_traduction
 WHERE cle LIKE 'coquille.univers.%'
    OR cle IN ('coquille.nav.activites', 'coquille.nav.communaute',
               'coquille.nav.application', 'coquille.nav.route_non_rattachee',
               'coquille.nav.replier', 'coquille.nav.deplier',
               'opportunite.detail.ariane_opportunites');

-- ── 7. Nom de la permission, montré dans les rôles du back-office ───
UPDATE iam.permission SET nom = 'Modérer les Goodways' WHERE slug = 'bad_habit.moderer';

-- ── Correction du fulfulde ─────────────────────────────────────────────────
-- « afro-descendants » y était rendu par « jiyaaɓe Afirik », qui signifie
-- « esclaves d'Afrique ». Remplacé par « enfants d'Afrique de la diaspora ».
UPDATE shared.traduction t
   SET valeur     = replace(replace(t.valeur, 'jiyaaɓe Afirik e diaspora', 'ɓiɓɓe Afirik e diaspora'),
                            'jiyaaɓe Afirik', 'ɓiɓɓe Afirik diaspora'),
       updated_at = NOW()
 WHERE t.valeur LIKE '%jiyaaɓe Afirik%';

-- ── 8. « Publier une initiative » → « Publier mon initiative » ──────
-- Seul l'ancien texte livré est remplacé : une valeur corrigée au
-- back-office reste en place.
CREATE TEMP TABLE renommage_initiative (langue_code VARCHAR(10), ancien TEXT, nouveau TEXT) ON COMMIT DROP;
INSERT INTO renommage_initiative VALUES
    ('fr', 'Publier une initiative', 'Publier mon initiative'),
    ('en', 'Publish an initiative', 'Publish my initiative'),
    ('es', 'Publicar una iniciativa', 'Publicar mi iniciativa'),
    ('pt', 'Publicar uma iniciativa', 'Publicar a minha iniciativa'),
    ('ar', 'نشر مبادرة', 'نشر مبادرتي'),
    ('ha', 'Wallafa shiri', 'Wallafa shirina'),
    ('am', 'ተነሳሽነት ለጥፍ', 'ተነሳሽነቴን ለጥፍ'),
    ('am', 'ተነሳሽነት ይለጥፉ', 'ተነሳሽነቴን ለጥፍ'),
    ('zu', 'Shicilela umzamo', 'Shicilela umzamo wami'),
    ('yo', 'Tẹ ìgbésẹ̀ kan jáde', 'Tẹ ìgbésẹ̀ mi jáde'),
    ('mg', 'Hamoaka hetsika', 'Hamoaka ny hetsiko'),
    ('ig', 'Bipụta atụmatụ', 'Bipụta atụmatụ m'),
    ('wo', 'Siiwal benn ndefar', 'Siiwalal sama ndefar'),
    ('wo', 'Siiwalal benn ndefar', 'Siiwalal sama ndefar'),
    ('ln', 'Kopanza libongisi', 'Kopanza libongisi na ngai'),
    ('ff', 'Bayyin fuɗɗoode', 'Bayyin fuɗɗoode am');

UPDATE shared.cle_traduction c
   SET valeur_source = r.nouveau, updated_at = NOW()
  FROM renommage_initiative r
 WHERE r.langue_code = 'fr'
   AND c.valeur_source = r.ancien
   AND c.cle IN ('africantives.liste.publier', 'africantives.publier.titre',
                 'africantives.presentation.fonctionnalites.publier_titre');

UPDATE shared.traduction t
   SET valeur = r.nouveau, updated_at = NOW()
  FROM renommage_initiative r
 WHERE t.langue_code = r.langue_code
   AND t.valeur = r.ancien
   AND t.cle IN ('africantives.liste.publier', 'africantives.publier.titre',
                 'africantives.presentation.fonctionnalites.publier_titre');

COMMIT;
