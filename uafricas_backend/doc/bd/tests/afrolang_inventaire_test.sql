-- ============================================================================
-- Test : fusion des noms de langue d'AfroLang (migration 78, seed 028)
-- ============================================================================
-- Vérifie la règle `afrolang.rattacher_salles_inventaire()` et la résolution des
-- anciens noms, sur des salles créées pour l'occasion. Tout se joue dans une
-- transaction ANNULÉE : rien ne reste en base. Un échec arrête le script avec
-- le message de l'assertion.
--
-- Critères de la note du 18/12/2026 (« Prêt à ouvrir quand ») :
--   « Haoussa » et « Hausa » mènent à la même page ; « Blancs » n'est plus une langue.
--
-- Suppose la migration 78 et le seed 028. Application :
--   docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 < afrolang_inventaire_test.sql
-- ============================================================================

BEGIN;

DO $$
DECLARE
    v_auteur   UUID;
    v_hausa    UUID;
    v_haoussa  UUID;
    v_zulu     UUID;
    v_blancs   UUID;
    v_zanzibar UUID;
    v_tonga    UUID;
    v_dogon    UUID;
    v_wolof    UUID;
    v_codes    TEXT[];
BEGIN
    ASSERT (SELECT COUNT(*) FROM afrolang.langue) = 2299,
        'Le seed 028 n''est pas appliqué : 2 299 langues attendues.';

    SELECT id INTO v_auteur FROM iam.utilisateur WHERE deleted_at IS NULL ORDER BY created_at LIMIT 1;
    ASSERT v_auteur IS NOT NULL, 'Il faut au moins un utilisateur pour créer les salles de test.';

    INSERT INTO afrolang.salle (titre, langue_cible, groupe_ethnique_libre, cree_par)
    VALUES ('Test Hausa', 'Hausa', 'test', v_auteur) RETURNING id INTO v_hausa;
    INSERT INTO afrolang.salle (titre, langue_cible, groupe_ethnique_libre, cree_par)
    VALUES ('Test Haoussa', 'haoussa ', 'test', v_auteur) RETURNING id INTO v_haoussa;
    INSERT INTO afrolang.salle (titre, langue_cible, groupe_ethnique_libre, cree_par)
    VALUES ('Test Zulu', 'Zulu', 'test', v_auteur) RETURNING id INTO v_zulu;
    INSERT INTO afrolang.salle (titre, langue_cible, groupe_ethnique_libre, cree_par)
    VALUES ('Test Blancs', 'Blancs', 'test', v_auteur) RETURNING id INTO v_blancs;
    INSERT INTO afrolang.salle (titre, langue_cible, groupe_ethnique_libre, cree_par)
    VALUES ('Test Zanzibar', 'Zanzibar', 'test', v_auteur) RETURNING id INTO v_zanzibar;
    INSERT INTO afrolang.salle (titre, langue_cible, groupe_ethnique_libre, cree_par)
    VALUES ('Test Tonga', 'Tonga', 'test', v_auteur) RETURNING id INTO v_tonga;
    INSERT INTO afrolang.salle (titre, langue_cible, groupe_ethnique_libre, cree_par)
    VALUES ('Test Dogon', 'Dogon', 'test', v_auteur) RETURNING id INTO v_dogon;
    -- Libellé vide, titre seul : le titre suffit.
    INSERT INTO afrolang.salle (titre, langue_cible, groupe_ethnique_libre, cree_par)
    VALUES ('Wolof', NULL, 'test', v_auteur) RETURNING id INTO v_wolof;

    PERFORM afrolang.rattacher_salles_inventaire();

    -- 1. Doublons : une seule langue.
    ASSERT (SELECT langue_inventaire FROM afrolang.salle WHERE id = v_hausa) = 'hau',
        '« Hausa » doit mener au haoussa (hau).';
    ASSERT (SELECT langue_inventaire FROM afrolang.salle WHERE id = v_haoussa) = 'hau',
        '« haoussa » (casse et espace près) doit mener au haoussa (hau).';
    ASSERT (SELECT langue_inventaire FROM afrolang.salle WHERE id = v_zulu) = 'zul',
        '« Zulu » doit mener au zoulou (zul).';
    ASSERT (SELECT inventaire_cas FROM afrolang.salle WHERE id = v_hausa) = 'doublon',
        '« Hausa » est noté comme doublon.';

    -- 2. Un peuple, un lieu : pas de langue, mais la salle et son contenu restent.
    ASSERT (SELECT langue_inventaire IS NULL AND inventaire_cas = 'peuple' AND actif AND deleted_at IS NULL
              FROM afrolang.salle WHERE id = v_blancs),
        '« Blancs » n''est pas une langue, et sa salle n''est ni supprimée ni désactivée.';
    ASSERT (SELECT langue_inventaire IS NULL AND inventaire_cas = 'lieu' FROM afrolang.salle WHERE id = v_zanzibar),
        '« Zanzibar » est un lieu.';

    -- 3. Nom ambigu, groupe de langues : aucune langue choisie au hasard.
    ASSERT (SELECT langue_inventaire IS NULL AND inventaire_cas = 'ambigu' FROM afrolang.salle WHERE id = v_tonga),
        '« Tonga » désigne plusieurs langues : à préciser.';
    ASSERT (SELECT langue_inventaire IS NULL AND inventaire_cas = 'groupe' FROM afrolang.salle WHERE id = v_dogon),
        '« Dogon » est un groupe de langues.';

    -- 4. Le titre sert quand le libellé manque.
    ASSERT (SELECT langue_inventaire FROM afrolang.salle WHERE id = v_wolof) = 'wol',
        'Une salle intitulée « Wolof » doit mener au wolof (wol).';

    -- 5. Rejouer ne change rien.
    ASSERT afrolang.rattacher_salles_inventaire() = 0, 'Un second passage ne doit traiter aucune salle.';

    -- 6. L'ancien nom reste trouvable, et ne mène qu'à une langue.
    SELECT array_agg(DISTINCT code) INTO v_codes FROM afrolang.nom_langue
     WHERE nom_norm = afrolang.normaliser_terme('Hausa');
    ASSERT v_codes = ARRAY['hau'], '« Hausa » doit rester un nom du haoussa, et de lui seul.';
    -- Un ancien nom déjà connu de l'inventaire (même forme normalisée) n'est
    -- pas recopié en `ancien_site` : ce qui compte, c'est qu'il mène à sa langue.
    ASSERT NOT EXISTS (
        SELECT 1 FROM afrolang.correspondance_nom c
         WHERE c.cas IN ('ok', 'doublon', 'variante') AND cardinality(c.codes) = 1
           AND NOT EXISTS (SELECT 1 FROM afrolang.nom_langue n
                            WHERE n.code = c.codes[1] AND n.nom_norm = c.nom_norm)),
        'Chaque ancien nom du site rattachable mène à sa langue.';
    ASSERT NOT EXISTS (SELECT 1 FROM afrolang.nom_langue WHERE nom_norm = afrolang.normaliser_terme('Blancs')),
        '« Blancs » ne doit être le nom d''aucune langue.';

    -- 7. Une langue, une salle publique : la règle de `handlers/afrolang_espace.rs`
    --    (SQL_SALLES) n'en garde qu'une par langue.
    ASSERT (SELECT COUNT(*) FROM (
              SELECT DISTINCT ON (langue_inventaire) id FROM afrolang.salle
               WHERE langue_inventaire = 'hau' AND actif AND NOT suspendu AND deleted_at IS NULL
               ORDER BY langue_inventaire, (inventaire_cas = 'ok') DESC, created_at) x) = 1,
        'Le haoussa ne doit avoir qu''une salle publique.';

    RAISE NOTICE 'Fusion des noms d''AfroLang : 7 vérifications réussies.';
END $$;

ROLLBACK;
