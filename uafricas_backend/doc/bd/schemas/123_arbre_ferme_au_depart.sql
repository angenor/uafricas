-- ════════════════════════════════════════════════════════════════════════════
-- 123 : Rootstree, l'arbre est fermé au départ
-- ════════════════════════════════════════════════════════════════════════════
-- Rejouable. Suppose la migration 25 (colonne `arbres.arbre_prive`).
-- Jusqu'ici, un arbre était comparé à ceux des autres membres sans que son
-- propriétaire l'ait demandé. Désormais il est fermé, et le membre l'ouvre
-- lui-même depuis la page Découvertes.
--
-- Rien n'est effacé : suggestions et correspondances confirmées restent en base
-- et réapparaissent quand les DEUX arbres sont ouverts.
--
-- Les arbres existants ne sont fermés qu'une seule fois, tant que l'ancienne
-- valeur par défaut est en place : rejouer ce fichier ne referme pas les arbres
-- que leurs propriétaires ont ouverts depuis.

DO $$
DECLARE
    fermes INTEGER;
BEGIN
    IF (SELECT column_default FROM information_schema.columns
        WHERE table_schema = 'arbre_genealogique' AND table_name = 'arbres'
          AND column_name = 'arbre_prive') IS DISTINCT FROM 'true' THEN

        UPDATE arbre_genealogique.arbres SET arbre_prive = TRUE WHERE arbre_prive = FALSE;
        GET DIAGNOSTICS fermes = ROW_COUNT;

        ALTER TABLE arbre_genealogique.arbres ALTER COLUMN arbre_prive SET DEFAULT TRUE;
        RAISE NOTICE 'Arbres fermés : %', fermes;
    ELSE
        RAISE NOTICE 'Déjà appliquée : aucun arbre modifié';
    END IF;
END $$;

COMMENT ON COLUMN arbre_genealogique.arbres.arbre_prive IS
    'Vrai au départ : hors recherche et rapprochements. Le membre l''ouvre lui-même.';
