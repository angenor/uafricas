-- ════════════════════════════════════════════════════════════════════════════
-- 90 — Conte d'ESSAI pour les Contes du terroir (feature 027, tâche T015)
-- ════════════════════════════════════════════════════════════════════════════
-- LOCAL SEULEMENT (hors de schemas/, jamais déployé). Suppose la migration 52.
-- Idempotent : rien n'est réinséré si le conte `conte-essai-anansi` existe.
-- Aucun UUID en dur : pays par code ISO, personnages et conte par slug.
--
-- Il sert à démontrer le parcours membre AVANT le back-office : 6 scènes,
-- 3 personnages, 2 paris, 2 détails cachés, 3 épreuves saisies, une relecture
-- d'essai, publié. Les textes sont une réécriture d'essai de la trame akan
-- « Anansi achète les histoires de Nyame » ; les décors sont des dessins
-- provisoires sous `public/medias-contes/essai/`. À retirer de la base dès que
-- le seed 018 (contenu de départ relu) est appliqué.

BEGIN;

-- ── Répertoire : trois personnages (rejouable) ───────────────────────────────
INSERT INTO jeu.personnage_conte
    (slug, nom, nom_langue, langue, trait, symbolique, tradition, silhouette_url, largeur, hauteur,
     credit_auteur, licence, credit_source_url)
VALUES
    ('anansi', 'Anansi', 'Ananse', 'twi', 'la ruse',
     'L''araignée des contes akan : petite et sans force, elle l''emporte par l''esprit. Elle n''est ni tout à fait bonne ni tout à fait mauvaise, et ses ruses se retournent parfois contre elle.',
     'Akan (Ghana)', '/medias-contes/essai/anansi.svg', 300, 300,
     'UAfricas (dessin provisoire)', 'cc_by_sa', NULL),
    ('onini', 'Onini', 'Onini', 'twi', 'l''orgueil',
     'Le grand python. Fier de sa longueur, il se laisse prendre en voulant la prouver.',
     'Akan (Ghana)', '/medias-contes/essai/onini.svg', 500, 240,
     'UAfricas (dessin provisoire)', 'cc_by_sa', NULL),
    ('nyame', 'Nyame', 'Onyankopɔn Nyame', 'twi', 'la puissance',
     'Le dieu du ciel des Akan. Dans ce conte, il garde toutes les histoires du monde dans un coffre et fixe un prix que nul ne croit pouvoir payer.',
     'Akan (Ghana)', '/medias-contes/essai/nyame.svg', 260, 420,
     'UAfricas (dessin provisoire)', 'cc_by_sa', NULL)
ON CONFLICT (slug) WHERE deleted_at IS NULL DO NOTHING;

DO $$
DECLARE
    v_conte   UUID;
    v_s       UUID[] := ARRAY[]::UUID[];
    v_scene   UUID;
    v_anansi  UUID := (SELECT id FROM jeu.personnage_conte WHERE slug = 'anansi' AND deleted_at IS NULL);
    v_onini   UUID := (SELECT id FROM jeu.personnage_conte WHERE slug = 'onini'  AND deleted_at IS NULL);
    v_nyame   UUID := (SELECT id FROM jeu.personnage_conte WHERE slug = 'nyame'  AND deleted_at IS NULL);
    v_ghana   UUID := (SELECT id FROM shared.pays WHERE UPPER(code_iso2) = 'GH');
    v_ci      UUID := (SELECT id FROM shared.pays WHERE UPPER(code_iso2) = 'CI');
    v_sn      UUID := (SELECT id FROM shared.pays WHERE UPPER(code_iso2) = 'SN');
    v_var     UUID;
    v_e       UUID;
    k         INT;
    titres    TEXT[] := ARRAY[
        'Le temps où les histoires dormaient au ciel',
        'Le prix de Nyame',
        'Onini, le grand python',
        'Les frelons Mmoboro',
        'Osebo, le léopard',
        'Le retour chez Nyame'];
    alts      TEXT[] := ARRAY[
        'Un village en ombres chinoises au crépuscule, deux cases sous un baobab ; Anansi lève la tête vers Nyame.',
        'Au pied d''un grand arbre, Anansi se tient devant Nyame, beaucoup plus grand que lui.',
        'Dans la savane, le long python Onini s''étire près d''une branche de palmier ; Anansi l''observe.',
        'Sous les arbres, Anansi tient une calebasse ; un essaim de frelons tourne au-dessus.',
        'Le soir tombe sur la brousse ; Anansi creuse une fosse sur le chemin du léopard.',
        'La nuit, sous la lune, Anansi revient au village chargé de ses prises, devant Nyame.'];
BEGIN
    IF EXISTS (SELECT 1 FROM jeu.conte WHERE slug = 'conte-essai-anansi' AND deleted_at IS NULL) THEN
        RETURN;
    END IF;

    INSERT INTO jeu.conte
        (slug, titre, accroche, duree_minutes, couverture_url, vignette_url, morale, morales_leurres,
         peuple, langue, region, type_source, references_sources, auteur_reecriture, licence_texte,
         contexte_recit, formule_ouverture, formule_cloture, etat)
    VALUES
        ('conte-essai-anansi', 'Anansi et la boîte aux histoires (essai)',
         'Comment l''araignée, petite et sans force, obtint du dieu du ciel toutes les histoires du monde.',
         8, '/medias-contes/essai/fond-1.svg', '/medias-contes/essai/fond-1.svg',
         'L''intelligence et la persévérance ouvrent des portes que la force ne peut pas ouvrir.',
         ARRAY['Les puissants ne cèdent jamais rien aux petits.',
               'Il vaut mieux garder les histoires pour soi.'],
         'Akan', 'twi', 'ouest', 'reecriture',
         'Trame traditionnelle akan « Anansi achète les histoires du dieu du ciel ». Consulté : R. S. Rattray, Akan-Ashanti Folk-Tales, Oxford, 1930 (domaine public). TEXTE D''ESSAI, non relu par un référent culturel.',
         'Équipe éditoriale UAfricas (texte d''essai)', 'cc_by_sa',
         'Chez les Akan, les histoires d''Anansi (anansesɛm) se racontent le soir, à la veillée, après les travaux du jour. Le conteur ouvre et ferme le récit par des formules qui rappellent que l''on ne prétend pas dire la vérité.',
         'Nous ne disons pas que c''est vrai, nous ne disons pas que c''est vrai…',
         'Voici mon conte. S''il est doux, ou s''il ne l''est pas, prenez-en une part ailleurs, et laissez le reste me revenir.',
         'brouillon')
    RETURNING id INTO v_conte;

    INSERT INTO jeu.conte_pays (conte_id, pays_id, principal) VALUES (v_conte, v_ghana, TRUE);

    FOR k IN 1..6 LOOP
        INSERT INTO jeu.scene_conte
            (conte_id, ordre, titre, texte_alternatif, fond_url, milieu_url, avant_url, largeur, hauteur,
             credit_auteur, licence)
        VALUES (v_conte, k, titres[k], alts[k],
                '/medias-contes/essai/fond-' || k || '.svg', '/medias-contes/essai/milieu-' || k || '.svg',
                '/medias-contes/essai/avant-' || k || '.svg', 2400, 800,
                'UAfricas (décor provisoire)', 'cc_by_sa')
        RETURNING id INTO v_scene;
        v_s := v_s || v_scene;
    END LOOP;

    -- Scène 1
    INSERT INTO jeu.fragment_conte (scene_id, ordre, texte) VALUES
        (v_s[1], 1, 'Il y a très longtemps, les hommes n''avaient aucune histoire à se raconter le soir. Toutes les histoires du monde dormaient au ciel, dans le coffre de Nyame.'),
        (v_s[1], 2, 'Anansi l''araignée regardait le ciel et se disait : « Si les histoires étaient à nous, les veillées seraient moins longues. »');
    UPDATE jeu.scene_conte SET savez_vous = 'Pour les Akan, Nyame est le dieu du ciel, créateur du monde. On le dit trop lointain pour se mêler des affaires des hommes : c''est pourquoi Anansi doit monter jusqu''à lui.',
                               savez_vous_mot = 'Nyame', savez_vous_traduction = 'le dieu du ciel'
     WHERE id = v_s[1];
    INSERT INTO jeu.scene_personnage (scene_id, personnage_id, u, v, echelle) VALUES
        (v_s[1], v_anansi, 0.30, 0.78, 0.6), (v_s[1], v_nyame, 0.72, 0.62, 1);

    -- Scène 2 : pari
    INSERT INTO jeu.fragment_conte (scene_id, ordre, moment, texte) VALUES
        (v_s[2], 1, 'avant_pari', 'Anansi tissa un long fil jusqu''au ciel et demanda à Nyame le prix de ses histoires.'),
        (v_s[2], 2, 'avant_pari', 'Nyame rit : « Rois et chefs ont essayé avant toi. Apporte-moi Onini le python, les frelons Mmoboro et Osebo le léopard. »'),
        (v_s[2], 3, 'apres_pari', 'Anansi ne baissa pas la tête : « Je les apporterai. » Les dieux du ciel se mirent à rire, mais Nyame accepta le marché.');
    INSERT INTO jeu.pari_conte (scene_id, question, suites, bonne_suite) VALUES
        (v_s[2], 'Que va répondre Anansi à ce prix impossible ?',
         ARRAY['Il demande un prix plus bas.', 'Il accepte le marché.', 'Il renonce et redescend.'], 2);
    INSERT INTO jeu.scene_personnage (scene_id, personnage_id, u, v, echelle) VALUES
        (v_s[2], v_anansi, 0.38, 0.80, 0.6), (v_s[2], v_nyame, 0.60, 0.60, 1.1);

    -- Scène 3 : pari + détail
    INSERT INTO jeu.fragment_conte (scene_id, ordre, moment, texte) VALUES
        (v_s[3], 1, 'avant_pari', 'Anansi coupa une longue branche de palmier et alla trouver Onini le python, qui se chauffait au soleil.'),
        (v_s[3], 2, 'apres_pari', 'Il dit tout haut : « Ma femme prétend que tu es plus court que cette branche. » Vexé, Onini s''allongea contre elle — et Anansi l''y attacha d''un bout à l''autre.');
    INSERT INTO jeu.pari_conte (scene_id, question, suites, bonne_suite) VALUES
        (v_s[3], 'Comment Anansi va-t-il prendre le python ?',
         ARRAY['En l''endormant d''une chanson.', 'En creusant un piège sur son chemin.',
               'En le défiant de prouver sa longueur contre la branche.'], 3);
    INSERT INTO jeu.detail_conte (scene_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance) VALUES
        (v_s[3], 1, 'La branche de palmier', 'Trouvez ce qu''Anansi a apporté pour mesurer le python.',
         'Regardez près du serpent, au ras du sol.',
         'La branche sert de mesure : Onini, trop fier, s''allonge contre elle pour prouver qu''il est le plus long.',
         0.55, 0.74, 8);
    INSERT INTO jeu.scene_personnage (scene_id, personnage_id, u, v, echelle) VALUES
        (v_s[3], v_anansi, 0.25, 0.80, 0.55), (v_s[3], v_onini, 0.55, 0.80, 1);

    -- Scène 4 : détail
    INSERT INTO jeu.fragment_conte (scene_id, ordre, texte) VALUES
        (v_s[4], 1, 'Pour les frelons, Anansi remplit une calebasse d''eau. Il en aspergea leur nid et cria : « Il pleut ! Abritez-vous dans ma calebasse ! »'),
        (v_s[4], 2, 'Les frelons s''y précipitèrent, et Anansi referma la calebasse avec une feuille.');
    INSERT INTO jeu.detail_conte (scene_id, ordre, libelle, indice, indice_renforce, explication, u, v, tolerance) VALUES
        (v_s[4], 1, 'La calebasse', 'Trouvez l''abri que propose Anansi aux frelons.',
         'Elle est posée au pied du grand arbre de droite.',
         'La calebasse, gourde tirée d''un fruit séché, sert de récipient dans tout le monde akan.',
         0.70, 0.76, 8);
    INSERT INTO jeu.scene_personnage (scene_id, personnage_id, u, v, echelle) VALUES
        (v_s[4], v_anansi, 0.45, 0.80, 0.6);

    -- Scène 5
    INSERT INTO jeu.fragment_conte (scene_id, ordre, texte) VALUES
        (v_s[5], 1, 'Pour Osebo le léopard, Anansi creusa une fosse sur son chemin et la couvrit de branches. Au matin, le léopard était au fond.'),
        (v_s[5], 2, 'Anansi lui tendit une liane pour l''aider à remonter… et l''attacha solidement.');
    UPDATE jeu.scene_conte SET savez_vous = 'Les contes d''Anansi sont si nombreux qu''en twi, le mot qui désigne les contes en général vient de son nom.',
                               savez_vous_mot = 'anansesɛm', savez_vous_traduction = 'les histoires d''araignée, les contes'
     WHERE id = v_s[5];
    INSERT INTO jeu.scene_personnage (scene_id, personnage_id, u, v, echelle) VALUES
        (v_s[5], v_anansi, 0.50, 0.80, 0.6);

    -- Scène 6
    INSERT INTO jeu.fragment_conte (scene_id, ordre, texte) VALUES
        (v_s[6], 1, 'Anansi remonta au ciel avec le python, les frelons et le léopard. Nyame réunit sa cour et déclara : « Désormais, toutes les histoires sont à Anansi. »'),
        (v_s[6], 2, 'Anansi les rapporta sur la terre. Depuis ce jour, on les raconte à la veillée.');
    INSERT INTO jeu.scene_personnage (scene_id, personnage_id, u, v, echelle) VALUES
        (v_s[6], v_anansi, 0.35, 0.80, 0.6), (v_s[6], v_nyame, 0.70, 0.60, 1);

    -- Variante (essai)
    INSERT INTO jeu.variante_conte (conte_id, ordre, peuple, resume, source)
    VALUES (v_conte, 1, 'Wolof',
            'Chez les Wolof, c''est Leuk le lièvre qui tient le rôle du petit rusé, face à Bouki l''hyène, forte et gloutonne.',
            'Tradition orale wolof (variante de rôle, non du même récit) — essai')
    RETURNING id INTO v_var;
    INSERT INTO jeu.variante_pays (variante_id, pays_id) VALUES (v_var, v_sn);
    INSERT INTO jeu.variante_conte (conte_id, ordre, peuple, resume, source)
    VALUES (v_conte, 2, 'Baoulé',
            'Les Baoulé, voisins akan de Côte d''Ivoire, racontent eux aussi les aventures d''Anansi, qu''ils appellent Kacou Ananzè.',
            'Tradition orale baoulé — essai')
    RETURNING id INTO v_var;
    INSERT INTO jeu.variante_pays (variante_id, pays_id) VALUES (v_var, v_ci);

    -- Trois épreuves saisies, liées au conte (le quiz final)
    INSERT INTO jeu.epreuve (module_code, enonce, propositions, bonne_reponse, explication, difficulte, theme,
                             pays_id, origine, etat, valide_at)
    VALUES ('contes', 'Dans le conte d''Anansi, qui gardait toutes les histoires du monde ?',
            ARRAY['Onini le python', 'Nyame, le dieu du ciel', 'Osebo le léopard', 'Les frelons Mmoboro'], 2,
            'Les histoires dormaient au ciel, dans le coffre de Nyame, jusqu''à ce qu''Anansi en paie le prix.',
            1, 'conte-essai', v_ghana, 'saisie', 'jouable', NOW())
    RETURNING id INTO v_e;
    INSERT INTO jeu.conte_epreuve (conte_id, epreuve_id, ordre) VALUES (v_conte, v_e, 1);

    INSERT INTO jeu.epreuve (module_code, enonce, propositions, bonne_reponse, explication, difficulte, theme,
                             pays_id, origine, etat, valide_at)
    VALUES ('contes', 'Comment Anansi a-t-il capturé le python Onini ?',
            ARRAY['Il l''a défié de prouver sa longueur contre une branche', 'Il l''a endormi en chantant',
                  'Il l''a fait tomber dans une fosse', 'Il l''a enfermé dans une calebasse'], 1,
            'Vexé, Onini s''est allongé contre la branche de palmier pour prouver sa longueur, et Anansi l''y a attaché.',
            1, 'conte-essai', v_ghana, 'saisie', 'jouable', NOW())
    RETURNING id INTO v_e;
    INSERT INTO jeu.conte_epreuve (conte_id, epreuve_id, ordre) VALUES (v_conte, v_e, 2);

    INSERT INTO jeu.epreuve (module_code, enonce, propositions, bonne_reponse, explication, difficulte, theme,
                             pays_id, origine, etat, valide_at)
    VALUES ('contes', 'Quelle leçon le conte d''Anansi et de la boîte aux histoires veut-il transmettre ?',
            ARRAY['Les puissants ne cèdent jamais rien aux petits.',
                  'L''intelligence et la persévérance ouvrent des portes que la force ne peut pas ouvrir.',
                  'Il vaut mieux garder les histoires pour soi.'], 2,
            'Petit et sans force, Anansi obtient par la ruse ce que rois et chefs n''avaient pas pu acheter.',
            1, 'conte-essai', v_ghana, 'saisie', 'jouable', NOW())
    RETURNING id INTO v_e;
    INSERT INTO jeu.conte_epreuve (conte_id, epreuve_id, ordre) VALUES (v_conte, v_e, 3);

    -- Relecture d'essai, puis publication. L'empreinte est calculée APRÈS
    -- l'insertion de tout le contenu, et l'état passe hors brouillon en même
    -- temps (les CHECK de provenance s'appliquent).
    UPDATE jeu.conte SET etat = 'approuve' WHERE id = v_conte;
    INSERT INTO jeu.relecture_conte (conte_id, relecteur_nom, qualite, decision, atteste_non_sacre, empreinte)
    VALUES (v_conte, 'Relecture d''essai', 'compte de test local, non un référent culturel', 'approuve', TRUE,
            jeu.empreinte_conte(v_conte));
    UPDATE jeu.conte SET etat = 'publie', publie_at = NOW() WHERE id = v_conte;
END $$;

COMMIT;
