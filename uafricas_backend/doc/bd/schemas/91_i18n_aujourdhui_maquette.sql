-- ════════════════════════════════════════════════════════════════════
-- 91_i18n_aujourdhui_maquette.sql — « Aujourd'hui pour vous » : textes de la maquette
-- ════════════════════════════════════════════════════════════════════
--
--  Données seules, rejouable. Suppose 39_i18n et 39b_i18n_seed.
--
--  Les encarts de la colonne de droite reprennent les textes de la maquette du
--  fil v2 (épingler, masquer, messages qui suivent). 39b_i18n_seed.sql est en
--  ON CONFLICT DO NOTHING : une base où il a déjà été joué garderait l'ancien
--  texte, servi par /api/i18n/messages par-dessus le bundle. Même correction
--  que 61, 74 et 90, dans le texte source et dans chaque langue.
-- ════════════════════════════════════════════════════════════════════

BEGIN;

UPDATE shared.cle_traduction
   SET valeur_source = 'Épingler', updated_at = NOW()
 WHERE cle = 'accueil.aujourdhui.epingler' AND valeur_source IS DISTINCT FROM 'Épingler';

UPDATE shared.traduction t
   SET valeur = v.valeur, updated_at = NOW()
  FROM (VALUES
         ('fr', 'Épingler'),
         ('en', 'Pin'),
         ('es', 'Fijar'),
         ('pt', 'Fixar'),
         ('ar', 'تثبيت'),
         ('ha', 'Liƙa'),
         ('am', 'ሰካ'),
         ('zu', 'Phina'),
         ('yo', 'Pín mọ́'),
         ('mg', 'Apetaho'),
         ('ig', 'Pịnye'),
         ('wo', 'Takk'),
         ('ln', 'Kangisa'),
         ('ff', 'Ñippu')
       ) AS v(langue_code, valeur)
 WHERE t.cle = 'accueil.aujourdhui.epingler' AND t.langue_code = v.langue_code AND t.valeur IS DISTINCT FROM v.valeur;

UPDATE shared.cle_traduction
   SET valeur_source = 'Désépingler', updated_at = NOW()
 WHERE cle = 'accueil.aujourdhui.desepingler' AND valeur_source IS DISTINCT FROM 'Désépingler';

UPDATE shared.traduction t
   SET valeur = v.valeur, updated_at = NOW()
  FROM (VALUES
         ('fr', 'Désépingler'),
         ('en', 'Unpin'),
         ('es', 'Desfijar'),
         ('pt', 'Desafixar'),
         ('ar', 'إلغاء التثبيت'),
         ('ha', 'Cire liƙi'),
         ('am', 'ንቀል'),
         ('zu', 'Susa iphini'),
         ('yo', 'Yọ pín kúrò'),
         ('mg', 'Esory ny fametahana'),
         ('ig', 'Wepụ pịnye'),
         ('wo', 'Fulli'),
         ('ln', 'Longola'),
         ('ff', 'Ittu ñippol')
       ) AS v(langue_code, valeur)
 WHERE t.cle = 'accueil.aujourdhui.desepingler' AND t.langue_code = v.langue_code AND t.valeur IS DISTINCT FROM v.valeur;

UPDATE shared.cle_traduction
   SET valeur_source = 'Masquer aujourd’hui', updated_at = NOW()
 WHERE cle = 'accueil.aujourdhui.masquer' AND valeur_source IS DISTINCT FROM 'Masquer aujourd’hui';

UPDATE shared.traduction t
   SET valeur = v.valeur, updated_at = NOW()
  FROM (VALUES
         ('fr', 'Masquer aujourd’hui'),
         ('en', 'Hide for today'),
         ('es', 'Ocultar hoy'),
         ('pt', 'Ocultar hoje'),
         ('ar', 'إخفاء اليوم'),
         ('ha', 'Ɓoye yau'),
         ('am', 'ዛሬ ደብቅ'),
         ('zu', 'Fihla namuhla'),
         ('yo', 'Fi pamọ́ lónìí'),
         ('mg', 'Afeno androany'),
         ('ig', 'Zoo taa'),
         ('wo', 'Nëbb tey'),
         ('ln', 'Bomba lelo'),
         ('ff', 'Suuɗ hannde')
       ) AS v(langue_code, valeur)
 WHERE t.cle = 'accueil.aujourdhui.masquer' AND t.langue_code = v.langue_code AND t.valeur IS DISTINCT FROM v.valeur;

UPDATE shared.cle_traduction
   SET valeur_source = '« {encart} » restera ici chaque jour.', updated_at = NOW()
 WHERE cle = 'accueil.aujourdhui.epingle_ok' AND valeur_source IS DISTINCT FROM '« {encart} » restera ici chaque jour.';

UPDATE shared.traduction t
   SET valeur = v.valeur, updated_at = NOW()
  FROM (VALUES
         ('fr', '« {encart} » restera ici chaque jour.'),
         ('en', '“{encart}” will stay here every day.'),
         ('es', '«{encart}» se quedará aquí cada día.'),
         ('pt', '«{encart}» ficará aqui todos os dias.'),
         ('ar', '«{encart}» سيبقى هنا كل يوم.'),
         ('ha', '“{encart}” zai kasance nan kowace rana.'),
         ('am', '«{encart}» በየቀኑ እዚህ ይቆያል።'),
         ('zu', '“{encart}” izohlala lapha nsuku zonke.'),
         ('yo', '“{encart}” yóò wà níbí lójoojúmọ́.'),
         ('mg', '« {encart} » hijanona eto isan’andro.'),
         ('ig', '“{encart}” ga-anọ ebe a kwa ụbọchị.'),
         ('wo', '« {encart} » dina des fii bés bu nekk.'),
         ('ln', '« {encart} » ekotikala awa mokolo na mokolo.'),
         ('ff', '« {encart} » heddoto ɗoo ñalnde kala.')
       ) AS v(langue_code, valeur)
 WHERE t.cle = 'accueil.aujourdhui.epingle_ok' AND t.langue_code = v.langue_code AND t.valeur IS DISTINCT FROM v.valeur;

UPDATE shared.cle_traduction
   SET valeur_source = 'Désépinglé : il reviendra selon les jours.', updated_at = NOW()
 WHERE cle = 'accueil.aujourdhui.desepingle_ok' AND valeur_source IS DISTINCT FROM 'Désépinglé : il reviendra selon les jours.';

UPDATE shared.traduction t
   SET valeur = v.valeur, updated_at = NOW()
  FROM (VALUES
         ('fr', 'Désépinglé : il reviendra selon les jours.'),
         ('en', 'Unpinned: it will come back some days.'),
         ('es', 'Desfijado: volverá según el día.'),
         ('pt', 'Desafixado: voltará consoante o dia.'),
         ('ar', 'أُلغي التثبيت: سيعود حسب الأيام.'),
         ('ha', 'An cire liƙi: zai dawo wasu ranaku.'),
         ('am', 'ተነቅሏል፦ እንደ ቀኑ ይመለሳል።'),
         ('zu', 'Kususwe iphini: izobuya ngezinye izinsuku.'),
         ('yo', 'A ti yọ ọ́: yóò padà wá ní àwọn ọjọ́ kan.'),
         ('mg', 'Nesorina: hiverina arakaraka ny andro.'),
         ('ig', 'Ewepụla ya: ọ ga-alọta dịka ụbọchị si dị.'),
         ('wo', 'Fulli nañ ko: dina dellusi ci ay bés.'),
         ('ln', 'Elongolami: ekozonga na mikolo mosusu.'),
         ('ff', 'Ñippol ittaama: ma artu e ñalɗi goɗɗi.')
       ) AS v(langue_code, valeur)
 WHERE t.cle = 'accueil.aujourdhui.desepingle_ok' AND t.langue_code = v.langue_code AND t.valeur IS DISTINCT FROM v.valeur;

UPDATE shared.cle_traduction
   SET valeur_source = 'Masqué pour aujourd’hui. Un autre encart prend sa place.', updated_at = NOW()
 WHERE cle = 'accueil.aujourdhui.masque_ok' AND valeur_source IS DISTINCT FROM 'Masqué pour aujourd’hui. Un autre encart prend sa place.';

UPDATE shared.traduction t
   SET valeur = v.valeur, updated_at = NOW()
  FROM (VALUES
         ('fr', 'Masqué pour aujourd’hui. Un autre encart prend sa place.'),
         ('en', 'Hidden for today. Another box takes its place.'),
         ('es', 'Oculto por hoy. Otro recuadro ocupa su lugar.'),
         ('pt', 'Ocultado por hoje. Outro destaque ocupa o seu lugar.'),
         ('ar', 'أُخفي لليوم. يحلّ مكانه إطار آخر.'),
         ('ha', 'An ɓoye na yau. Wani akwati ya maye gurbinsa.'),
         ('am', 'ለዛሬ ተደብቋል። ሌላ ሳጥን ቦታውን ይይዛል።'),
         ('zu', 'Kufihliwe namuhla. Elinye ibhokisi lithatha indawo yalo.'),
         ('yo', 'A ti fi pamọ́ fún òní. Àpótí míì gba ipò rẹ̀.'),
         ('mg', 'Nafenina androany. Efajoro hafa no misolo azy.'),
         ('ig', 'Ezoro ya taa. Igbe ọzọ na-anọchi ya.'),
         ('wo', 'Nëbb nañ ko tey. Beneen kaaso dina ko wuutu.'),
         ('ln', 'Ebombami lelo. Kare mosusu ezwi esika na yango.'),
         ('ff', 'Suuɗaama hannde. Kaas goɗɗo nanngat nokku mum.')
       ) AS v(langue_code, valeur)
 WHERE t.cle = 'accueil.aujourdhui.masque_ok' AND t.langue_code = v.langue_code AND t.valeur IS DISTINCT FROM v.valeur;

UPDATE shared.cle_traduction
   SET valeur_source = 'Le fil met maintenant en avant {pays} et sa région.', updated_at = NOW()
 WHERE cle = 'accueil.aujourdhui.pays_ok' AND valeur_source IS DISTINCT FROM 'Le fil met maintenant en avant {pays} et sa région.';

UPDATE shared.traduction t
   SET valeur = v.valeur, updated_at = NOW()
  FROM (VALUES
         ('fr', 'Le fil met maintenant en avant {pays} et sa région.'),
         ('en', 'The feed now puts {pays} and its region first.'),
         ('es', 'El muro destaca ahora {pays} y su región.'),
         ('pt', 'O feed destaca agora {pays} e a sua região.'),
         ('ar', 'يُبرز الموجز الآن {pays} ومنطقتها.'),
         ('ha', 'Labarai yanzu suna nuna {pays} da yankinta a gaba.'),
         ('am', 'ምግቡ አሁን {pays}ን እና ክልሉን ያስቀድማል።'),
         ('zu', 'Okuqukethwe manje kugqamisa i-{pays} nesifunda sayo.'),
         ('yo', 'Ìròyìn ń fi {pays} àti agbègbè rẹ̀ ṣáájú báyìí.'),
         ('mg', 'Ny vaovao izao dia manasongadina an’i {pays} sy ny faritra misy azy.'),
         ('ig', 'Ozi na-ebute {pays} na mpaghara ya ụzọ ugbu a.'),
         ('wo', 'Xibaar yi léegi ñu ngi jiital {pays} ak gox bi.'),
         ('ln', 'Nsango ezali sikawa kotya {pays} mpe etúká na yango liboso.'),
         ('ff', 'Kabaruuji ina adda jooni {pays} e diiwaan mum.')
       ) AS v(langue_code, valeur)
 WHERE t.cle = 'accueil.aujourdhui.pays_ok' AND t.langue_code = v.langue_code AND t.valeur IS DISTINCT FROM v.valeur;

COMMIT;
