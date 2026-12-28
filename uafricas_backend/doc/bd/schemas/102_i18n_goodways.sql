-- ============================================================================
-- 102_i18n_goodways.sql : le formulaire « bonne pratique » du fil, version Goodways
-- (3 textes français, 39 traductions).
-- ============================================================================
--  Données seules, rejouable. Suppose 39_i18n et 39b_i18n_seed (déjà semé).
--  Même principe que 99 : 39b ne réécrit jamais une valeur en base ; un texte
--  n'est remplacé que s'il porte encore l'ancienne version.
-- ============================================================================

BEGIN;

UPDATE shared.cle_traduction AS c
   SET valeur_source = v.apres, updated_at = NOW()
  FROM (VALUES
    ($t$accueil.formulaires.pratique.nom$t$, $t$Saluer un bon geste$t$, $t$Raconter une bonne pratique$t$),
    ($t$accueil.formulaires.pratique.bouton$t$, $t$Saluer ce geste$t$, $t$Envoyer$t$),
    ($t$accueil.formulaires.pratique.apres$t$, $t$Il paraît dans Goodways et dans le fil.$t$, $t$L’équipe vérifie la preuve, puis votre pratique paraît sur Goodways et dans le fil.$t$)
  ) AS v (cle, avant, apres)
 WHERE c.cle = v.cle AND c.valeur_source = v.avant;

UPDATE shared.traduction AS t
   SET valeur = v.apres, updated_at = NOW()
  FROM (VALUES
    ($t$accueil.formulaires.pratique.nom$t$, $t$am$t$, $t$Saluer un bon geste$t$, $t$መልካም ተግባር ይተርኩ$t$),
    ($t$accueil.formulaires.pratique.bouton$t$, $t$am$t$, $t$Saluer ce geste$t$, $t$ላክ$t$),
    ($t$accueil.formulaires.pratique.apres$t$, $t$am$t$, $t$Il paraît dans Goodways et dans le fil.$t$, $t$ቡድኑ ማስረጃውን ያረጋግጣል፣ ከዚያ ተግባርዎ በGoodways እና በገጹ ላይ ይታያል።$t$),
    ($t$accueil.formulaires.pratique.nom$t$, $t$ar$t$, $t$Saluer un bon geste$t$, $t$احكوا عن ممارسة جيدة$t$),
    ($t$accueil.formulaires.pratique.bouton$t$, $t$ar$t$, $t$Saluer ce geste$t$, $t$إرسال$t$),
    ($t$accueil.formulaires.pratique.apres$t$, $t$ar$t$, $t$Il paraît dans Goodways et dans le fil.$t$, $t$يتحقق الفريق من الدليل، ثم تظهر ممارستكم على Goodways وفي الصفحة.$t$),
    ($t$accueil.formulaires.pratique.nom$t$, $t$en$t$, $t$Praise a good deed$t$, $t$Tell a good practice$t$),
    ($t$accueil.formulaires.pratique.bouton$t$, $t$en$t$, $t$Praise this deed$t$, $t$Send$t$),
    ($t$accueil.formulaires.pratique.apres$t$, $t$en$t$, $t$It appears in Goodways and in the feed.$t$, $t$The team checks the proof, then your practice appears on Goodways and in the feed.$t$),
    ($t$accueil.formulaires.pratique.nom$t$, $t$es$t$, $t$Saluer un bon geste$t$, $t$Contar una buena práctica$t$),
    ($t$accueil.formulaires.pratique.bouton$t$, $t$es$t$, $t$Saluer ce geste$t$, $t$Enviar$t$),
    ($t$accueil.formulaires.pratique.apres$t$, $t$es$t$, $t$Il paraît dans Goodways et dans le fil.$t$, $t$El equipo revisa la prueba y luego su práctica aparece en Goodways y en el muro.$t$),
    ($t$accueil.formulaires.pratique.nom$t$, $t$ff$t$, $t$Saluer un bon geste$t$, $t$Haalu golle moƴƴe$t$),
    ($t$accueil.formulaires.pratique.bouton$t$, $t$ff$t$, $t$Saluer ce geste$t$, $t$Neldu$t$),
    ($t$accueil.formulaires.pratique.apres$t$, $t$ff$t$, $t$Il paraît dans Goodways et dans le fil.$t$, $t$Kawral ngal ndaaray seedee, ɓaawo golle mon peeña e Goodways e nder hello kabaaruuji.$t$),
    ($t$accueil.formulaires.pratique.nom$t$, $t$ha$t$, $t$Saluer un bon geste$t$, $t$Ba da labarin kyakkyawan aiki$t$),
    ($t$accueil.formulaires.pratique.bouton$t$, $t$ha$t$, $t$Saluer ce geste$t$, $t$Aika$t$),
    ($t$accueil.formulaires.pratique.apres$t$, $t$ha$t$, $t$Il paraît dans Goodways et dans le fil.$t$, $t$Tawagar tana duba hujjar, sannan aikinku ya bayyana a Goodways da shafin labarai.$t$),
    ($t$accueil.formulaires.pratique.nom$t$, $t$ig$t$, $t$Saluer un bon geste$t$, $t$Kọọ omume ọma$t$),
    ($t$accueil.formulaires.pratique.bouton$t$, $t$ig$t$, $t$Saluer ce geste$t$, $t$Ziga$t$),
    ($t$accueil.formulaires.pratique.apres$t$, $t$ig$t$, $t$Il paraît dans Goodways et dans le fil.$t$, $t$Ndị otu na-enyocha ihe akaebe, emesịa omume gị apụta na Goodways na n’ibe akụkọ.$t$),
    ($t$accueil.formulaires.pratique.nom$t$, $t$ln$t$, $t$Saluer un bon geste$t$, $t$Yebisa ezaleli ya malamu$t$),
    ($t$accueil.formulaires.pratique.bouton$t$, $t$ln$t$, $t$Saluer ce geste$t$, $t$Tinda$t$),
    ($t$accueil.formulaires.pratique.apres$t$, $t$ln$t$, $t$Il paraît dans Goodways et dans le fil.$t$, $t$Ekipe etalaka elembeteli, na nsima ezaleli na bino ebimaka na Goodways mpe na lokasa ya nsango.$t$),
    ($t$accueil.formulaires.pratique.nom$t$, $t$mg$t$, $t$Saluer un bon geste$t$, $t$Hitantara fomba tsara$t$),
    ($t$accueil.formulaires.pratique.bouton$t$, $t$mg$t$, $t$Saluer ce geste$t$, $t$Handefa$t$),
    ($t$accueil.formulaires.pratique.apres$t$, $t$mg$t$, $t$Il paraît dans Goodways et dans le fil.$t$, $t$Manamarina ny porofo ny ekipa, dia miseho ao amin’ny Goodways sy ny pejy ny fombanao.$t$),
    ($t$accueil.formulaires.pratique.nom$t$, $t$pt$t$, $t$Saluer un bon geste$t$, $t$Contar uma boa prática$t$),
    ($t$accueil.formulaires.pratique.bouton$t$, $t$pt$t$, $t$Saluer ce geste$t$, $t$Enviar$t$),
    ($t$accueil.formulaires.pratique.apres$t$, $t$pt$t$, $t$Il paraît dans Goodways et dans le fil.$t$, $t$A equipa verifica a prova e depois a sua prática aparece no Goodways e no mural.$t$),
    ($t$accueil.formulaires.pratique.nom$t$, $t$wo$t$, $t$Saluer un bon geste$t$, $t$Nettali jëf ju baax$t$),
    ($t$accueil.formulaires.pratique.bouton$t$, $t$wo$t$, $t$Saluer ce geste$t$, $t$Yónnee$t$),
    ($t$accueil.formulaires.pratique.apres$t$, $t$wo$t$, $t$Il paraît dans Goodways et dans le fil.$t$, $t$Kurél gi day seet firnde bi, ba noppi seen jëf feeñ ci Goodways ak ci xët wi.$t$),
    ($t$accueil.formulaires.pratique.nom$t$, $t$yo$t$, $t$Saluer un bon geste$t$, $t$Sọ nípa ìṣe rere$t$),
    ($t$accueil.formulaires.pratique.bouton$t$, $t$yo$t$, $t$Saluer ce geste$t$, $t$Fi ránṣẹ́$t$),
    ($t$accueil.formulaires.pratique.apres$t$, $t$yo$t$, $t$Il paraît dans Goodways et dans le fil.$t$, $t$Ẹgbẹ́ náà yóò yẹ ẹ̀rí wò, lẹ́yìn náà ìṣe yín yóò hàn lórí Goodways àti lórí ojúewé ìròyìn.$t$),
    ($t$accueil.formulaires.pratique.nom$t$, $t$zu$t$, $t$Saluer un bon geste$t$, $t$Xoxa ngomkhuba omuhle$t$),
    ($t$accueil.formulaires.pratique.bouton$t$, $t$zu$t$, $t$Saluer ce geste$t$, $t$Thumela$t$),
    ($t$accueil.formulaires.pratique.apres$t$, $t$zu$t$, $t$Il paraît dans Goodways et dans le fil.$t$, $t$Ithimba lihlola ubufakazi, bese umkhuba wakho uvela ku-Goodways nasekhasini.$t$)
  ) AS v (cle, langue_code, avant, apres)
 WHERE t.cle = v.cle AND t.langue_code = v.langue_code AND t.valeur = v.avant;

COMMIT;
