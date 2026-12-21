-- ============================================================================
-- Test : réservation des places d'une rencontre AfroLang (migration 79)
-- ============================================================================
-- Vérifie `afrolang.reserver_place` et les contraintes de `afrolang.rencontre`,
-- sur une rencontre créée pour l'occasion. Tout se joue dans une transaction
-- ANNULÉE : rien ne reste en base. Un échec arrête le script avec le message
-- de l'assertion.
--
-- Règle de la note du 18/12/2026 (§8) : « Une place se réserve une seule fois,
-- même si deux personnes touchent le bouton ensemble. » La fonction prend la
-- place sous verrou de la ligne `rencontre` (SELECT … FOR UPDATE) : deux appels
-- simultanés sont servis l'un après l'autre et le second compte la place du
-- premier. Ce script, qui tient dans une seule connexion, vérifie le compte ;
-- le verrou se vérifie à deux connexions (voir la fin du fichier).
--
-- Suppose les migrations 78 et 79, une salle AfroLang et un compte existants.
-- Application :
--   docker exec -i uafricas_postgres psql -U uafricas -d africans_db -v ON_ERROR_STOP=1 < afrolang_rencontres_test.sql
-- ============================================================================

BEGIN;

DO $$
DECLARE
    v_guide    UUID;
    v_salle    UUID;
    v_privee   UUID;
    v_privee2  UUID;
    v_r        UUID;
    v_u1       UUID := uuid_generate_v4();
    v_u2       UUID := uuid_generate_v4();
    v_u3       UUID := uuid_generate_v4();
    v_etat     TEXT;
    v_n        INT := 0;
BEGIN
    SELECT id INTO v_guide FROM iam.utilisateur WHERE deleted_at IS NULL ORDER BY created_at LIMIT 1;
    SELECT id INTO v_salle FROM afrolang.salle WHERE deleted_at IS NULL ORDER BY created_at LIMIT 1;
    ASSERT v_guide IS NOT NULL AND v_salle IS NOT NULL, 'Il faut un compte et une salle AfroLang.';

    -- Deux salles privées de rencontre pour le même guide dans la même salle
    -- publique : permis (la règle « une salle privée par personne » ne les vise pas).
    INSERT INTO afrolang.salle_privee (salle_id, titre, code_acces_hash, cree_par, pour_rencontre)
    VALUES (v_salle, 'Essai 1', repeat('x', 60), v_guide, TRUE) RETURNING id INTO v_privee;
    INSERT INTO afrolang.salle_privee (salle_id, titre, code_acces_hash, cree_par, pour_rencontre)
    VALUES (v_salle, 'Essai 2', repeat('x', 60), v_guide, TRUE) RETURNING id INTO v_privee2;
    v_n := v_n + 1;

    -- Trois places, guide compris : deux places libres.
    INSERT INTO afrolang.rencontre (code, type, titre, debut_at, duree_minutes, places, guide_id, salle_privee_id)
    VALUES ('hau', 'causerie', 'Essai', NOW() + interval '1 hour', 20, 3, v_guide, v_privee)
    RETURNING id INTO v_r;

    v_etat := afrolang.reserver_place(v_r, v_u1);
    ASSERT v_etat = 'ok', 'Première place : ok, et non ' || v_etat;
    v_etat := afrolang.reserver_place(v_r, v_u1);
    ASSERT v_etat = 'deja', 'Deuxième clic de la même personne : deja, et non ' || v_etat;
    ASSERT (SELECT COUNT(*) FROM afrolang.reservation_rencontre WHERE rencontre_id = v_r) = 1,
        'Un deuxième clic ne prend pas une deuxième place.';
    v_n := v_n + 2;

    v_etat := afrolang.reserver_place(v_r, v_u2);
    ASSERT v_etat = 'ok', 'Dernière place : ok, et non ' || v_etat;
    v_etat := afrolang.reserver_place(v_r, v_u3);
    ASSERT v_etat = 'complet', 'Place de trop : complet, et non ' || v_etat;
    ASSERT (SELECT COUNT(*) FROM afrolang.reservation_rencontre WHERE rencontre_id = v_r) = 2,
        'Jamais plus de places prises que de places libres.';
    v_n := v_n + 3;

    v_etat := afrolang.reserver_place(v_r, v_guide);
    ASSERT v_etat = 'guide', 'Le guide a toujours sa place : guide, et non ' || v_etat;
    v_n := v_n + 1;

    -- Une place rendue se reprend.
    DELETE FROM afrolang.reservation_rencontre WHERE rencontre_id = v_r AND utilisateur_id = v_u2;
    v_etat := afrolang.reserver_place(v_r, v_u3);
    ASSERT v_etat = 'ok', 'Place rendue puis reprise : ok, et non ' || v_etat;
    v_n := v_n + 1;

    -- Rencontre annulée, puis rencontre finie : plus de place à prendre.
    UPDATE afrolang.rencontre SET annulee_at = NOW() WHERE id = v_r;
    v_etat := afrolang.reserver_place(v_r, v_u2);
    ASSERT v_etat = 'terminee', 'Rencontre annulée : terminee, et non ' || v_etat;
    UPDATE afrolang.rencontre SET annulee_at = NULL,
           debut_at = NOW() - interval '2 hours' WHERE id = v_r;
    v_etat := afrolang.reserver_place(v_r, v_u2);
    ASSERT v_etat = 'terminee', 'Rencontre finie : terminee, et non ' || v_etat;
    v_etat := afrolang.reserver_place(uuid_generate_v4(), v_u2);
    ASSERT v_etat = 'introuvable', 'Rencontre inconnue : introuvable, et non ' || v_etat;
    v_n := v_n + 3;

    -- Une rencontre privée a un code (haché) ; une rencontre publique n'en a pas.
    BEGIN
        INSERT INTO afrolang.rencontre (code, type, titre, debut_at, duree_minutes, places, prive, guide_id, salle_privee_id)
        VALUES ('hau', 'causerie', 'Sans code', NOW() + interval '1 hour', 20, 6, TRUE, v_guide, v_privee2);
        RAISE EXCEPTION 'Une rencontre privée sans code ne doit pas passer.';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    -- « Pour qui » ne vaut que pour une leçon.
    BEGIN
        INSERT INTO afrolang.rencontre (code, type, pour, titre, debut_at, duree_minutes, places, guide_id, salle_privee_id)
        VALUES ('hau', 'causerie', 'enfants', 'Causerie', NOW() + interval '1 hour', 20, 6, v_guide, v_privee2);
        RAISE EXCEPTION 'Une causerie « pour enfants » ne doit pas passer.';
    EXCEPTION WHEN check_violation THEN NULL;
    END;
    v_n := v_n + 2;

    RAISE NOTICE 'Réservations d''AfroLang : % vérifications réussies.', v_n;
END $$;

ROLLBACK;

-- Vérifier le verrou à deux connexions (à la main) :
--   A : BEGIN; SELECT afrolang.reserver_place('<rencontre à une place libre>', '<personne 1>');
--   B : SELECT afrolang.reserver_place('<même rencontre>', '<personne 2>');   -- attend A
--   A : COMMIT;                                                              -- B rend 'complet'
