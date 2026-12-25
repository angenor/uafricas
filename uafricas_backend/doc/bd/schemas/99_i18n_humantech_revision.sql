-- ════════════════════════════════════════════════════════════════════
-- 99_i18n_humantech_revision.sql — textes Humantech révisés avant la
-- relecture native (34 traductions dans 10 langues).
-- ════════════════════════════════════════════════════════════════════
--
--  Données seules, rejouable. Suppose 39_i18n, 39b_i18n_seed et 96_humantech.
--
--  Le bundle (app/i18n/locales/**) porte déjà les nouveaux textes, mais
--  39b_i18n_seed.sql est en ON CONFLICT DO NOTHING : une base où il a déjà été
--  joué garde l’ancien texte, que l’API sert par-dessus le bundle. Chaque ligne
--  n’est remplacée que si elle porte encore l’ancien texte : une correction
--  faite au back-office entre-temps est gardée.
-- ════════════════════════════════════════════════════════════════════

BEGIN;

UPDATE shared.traduction AS t
   SET valeur = v.apres, updated_at = NOW()
  FROM (VALUES
    ($t$bibliotheque.espace_humantech.recues$t$, $t$en$t$, $t$Meetings you are asked for$t$, $t$Meeting requests you received$t$),
    ($t$bibliotheque.espace_humantech.ecrire$t$, $t$en$t$, $t$Write$t$, $t$Send a message$t$),
    ($t$bibliotheque.espace_humantech.recit_statut.en_attente$t$, $t$en$t$, $t$Being reviewed by moderation$t$, $t$Being listened to$t$),
    ($t$bibliotheque.espace_humantech.mot_label$t$, $t$en$t$, $t$A word for {nom} (optional)$t$, $t$A note for {nom} (optional)$t$),
    ($t$bibliotheque.numerique.recits.voix$t$, $t$en$t$, $t$Voice$t$, $t$Audio$t$),
    ($t$bibliotheque.espace_humantech.son_mot$t$, $t$es$t$, $t$Su respuesta$t$, $t$Respuesta recibida$t$),
    ($t$bibliotheque.espace_humantech.recues$t$, $t$es$t$, $t$Encuentros que le piden$t$, $t$Solicitudes de encuentro recibidas$t$),
    ($t$bibliotheque.espace_humantech.son_mot$t$, $t$pt$t$, $t$A resposta$t$, $t$Resposta recebida$t$),
    ($t$bibliotheque.espace_humantech.recues$t$, $t$pt$t$, $t$Encontros que lhe pedem$t$, $t$Pedidos de encontro recebidos$t$),
    ($t$bibliotheque.espace_humantech.son_mot$t$, $t$ar$t$, $t$ردّه$t$, $t$ردّ الطرف الآخر$t$),
    ($t$bibliotheque.espace_humantech.accepter$t$, $t$am$t$, $t$ተቀበል$t$, $t$ይቀበሉ$t$),
    ($t$bibliotheque.espace_humantech.annuler$t$, $t$am$t$, $t$ግንኙነቱን ሰርዝ$t$, $t$ግንኙነቱን ይሰርዙ$t$),
    ($t$bibliotheque.espace_humantech.confirmer_annuler$t$, $t$am$t$, $t$መሰረዙን አረጋግጥ$t$, $t$መሰረዙን ያረጋግጡ$t$),
    ($t$bibliotheque.espace_humantech.confirmer_retirer$t$, $t$am$t$, $t$አረጋግጥ፦ አስወግድና ፋይሉን ሰርዝ$t$, $t$ያረጋግጡ፦ ያስወግዱና ፋይሉን ይሰርዙ$t$),
    ($t$bibliotheque.espace_humantech.decliner$t$, $t$am$t$, $t$ውድቅ አድርግ$t$, $t$ውድቅ ያድርጉ$t$),
    ($t$bibliotheque.espace_humantech.ecrire$t$, $t$am$t$, $t$ጻፍ$t$, $t$መልእክት ይጻፉ$t$),
    ($t$bibliotheque.espace_humantech.retirer$t$, $t$am$t$, $t$አስወግድ$t$, $t$ያስወግዱ$t$),
    ($t$bibliotheque.espace_humantech.salle.rejoindre$t$, $t$am$t$, $t$ወደ ክፍሉ ግባ$t$, $t$ወደ ክፍሉ ይግቡ$t$),
    ($t$bibliotheque.espace_humantech.son_mot$t$, $t$ha$t$, $t$Amsarsa$t$, $t$Amsar ɗayan$t$),
    ($t$bibliotheque.espace_humantech.mot_label$t$, $t$zu$t$, $t$Igama ku-{nom} (akuphoqelekile)$t$, $t$Umlayezo oya ku-{nom} (akuphoqelekile)$t$),
    ($t$bibliotheque.espace_humantech.confirmer_retirer$t$, $t$mg$t$, $t$Hamafiso: hanala sy hamafa ny rakitra$t$, $t$Hanamafy: hanala sy hamafa ny rakitra$t$),
    ($t$bibliotheque.espace_humantech.salle.annonce$t$, $t$mg$t$, $t$An-tserasera: misokatra eto 10 minitra mialoha ny efitrano video. Misy fampahatsiahivana alefa ny alin’iny sy 15 minitra mialoha.$t$, $t$An-tserasera: misokatra eto ny efitrano video 10 minitra mialoha. Misy fampahatsiahivana alefa ny andro mialoha sy 15 minitra mialoha.$t$),
    ($t$bibliotheque.espace_humantech.aucun_recit$t$, $t$wo$t$, $t$Amul benn léeb bu ñu dencc.$t$, $t$Amul benn léeb bu ñu denc.$t$),
    ($t$bibliotheque.espace_humantech.enregistrer$t$, $t$wo$t$, $t$Dencc léeb$t$, $t$Denc léeb$t$),
    ($t$bibliotheque.espace_humantech.sous_titre$t$, $t$wo$t$, $t$Say ndaje ak bibliyoteek yu dund yi ak say léeb yu ñu dencc.$t$, $t$Say ndaje ak bibliyoteek yu dund yi ak say léeb yu ñu denc.$t$),
    ($t$bibliotheque.numerique.recits.texte$t$, $t$wo$t$, $t$Baatu ñi yor fàttaliku yi, ñu dencc ko ak seen nangu ci Humantech.$t$, $t$Baatu ñi yor fàttaliku yi, ñu denc ko ak seen nangu ci Humantech.$t$),
    ($t$bibliotheque.espace_humantech.confirmer_retirer$t$, $t$wo$t$, $t$Dëggal: far te far fiseb bi$t$, $t$Dëggal: dindi ko te far fiseb bi$t$),
    ($t$bibliotheque.espace_humantech.retirer$t$, $t$wo$t$, $t$Far$t$, $t$Dindi$t$),
    ($t$bibliotheque.espace_humantech.retire$t$, $t$wo$t$, $t$Far nañu léeb bi, far nañu fiseb bi.$t$, $t$Dindi nañu léeb bi, far nañu fiseb bi.$t$),
    ($t$bibliotheque.numerique.recits.video$t$, $t$wo$t$, $t$Wideyo$t$, $t$Widewo$t$),
    ($t$bibliotheque.espace_humantech.mot_label$t$, $t$ln$t$, $t$Liloba mpo na {nom} (ezali na makambo te)$t$, $t$Liloba mpo na {nom} (soki olingi)$t$),
    ($t$bibliotheque.espace_humantech.salle.annonce$t$, $t$ln$t$, $t$Na internet: shambre ya vidéo ekofungwama awa miniti 10 liboso. Bakotinda bokundoli mokolo liboso mpe miniti 15 liboso.$t$, $t$Na internet: esika ya video ekofungwama awa miniti 10 liboso. Bakotinda bokundoli mokolo liboso mpe miniti 15 liboso.$t$),
    ($t$bibliotheque.espace_humantech.salle.ouverte$t$, $t$ln$t$, $t$Shambre ya vidéo efungwami.$t$, $t$Esika ya video efungwami.$t$),
    ($t$bibliotheque.espace_humantech.salle.rejoindre$t$, $t$ln$t$, $t$Kokɔta na shambre$t$, $t$Kɔta na esika ya video$t$)
  ) AS v (cle, langue_code, avant, apres)
 WHERE t.cle = v.cle
   AND t.langue_code = v.langue_code
   AND t.valeur = v.avant;

COMMIT;
