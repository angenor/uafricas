-- ════════════════════════════════════════════════════════════════════════════
-- 60 — Réponses multiples : « Langue d'Afrique » et « Alliances à plaisanterie »
-- ════════════════════════════════════════════════════════════════════════════
-- Demande d'Issa du 2026-12-03. Suppose 37, 38 et 51. Additive et idempotente :
-- se joue AVANT le déploiement.
--
-- Deux types de réponse de plus, jugés par la même fonction `evaluer` que les
-- autres (tirage, horloge, `crediter`, revue inchangés) :
--
--   • `pays_multiples` : cocher sur la carte TOUS les pays d'une liste
--     (« Où parle-t-on le swahili ? »). Deux listes : `pays_requis_ids`, à
--     cocher tous (statut officiel ou national, vérifiable dans les lois), et
--     `pays_toleres_ids`, qu'on peut cocher sans être compté faux (communauté
--     importante de locuteurs sans statut). Juste si tous les pays requis sont
--     cochés et aucun pays hors des deux listes. Le nombre de pays requis est
--     servi avec l'épreuve : il ne révèle rien.
--   • `choix_multiples` : cocher toutes les bonnes propositions (« Qui sont les
--     alliés à plaisanterie des Sérères ? »). `solution` porte les clés des
--     bonnes ; juste si l'ensemble coché est exactement celui-là.
--
-- La réponse d'un joueur à une épreuve `pays_multiples` est gardée dans
-- `jeu.reponse.pays_choisis_ids` ; celle d'un `choix_multiples`, dans
-- `reponse_detail`, comme l'ordre et les paires.

BEGIN;

-- ── 1. Deux modules, deux entrées de la page Activités ─────────────────────
-- La route est l'application où lire avant de jouer : Afrolang, Codimoi.
INSERT INTO jeu.module (code, libelle, route, icone, ordre) VALUES
    ('langues',   'Langue d''Afrique',          '/afrolang', 'comments',  8),
    ('alliances', 'Alliances à plaisanterie', '/codi-moi', 'handshake', 9)
ON CONFLICT (code) DO NOTHING;

-- ── 2. Épreuve : les deux listes de pays ───────────────────────────────────
-- `pays_multiples` et `choix_multiples` dépassent les 10 caractères d'origine.
ALTER TABLE jeu.epreuve ALTER COLUMN type_reponse TYPE VARCHAR(20);
ALTER TABLE jeu.epreuve ADD COLUMN IF NOT EXISTS pays_requis_ids  UUID[];
ALTER TABLE jeu.epreuve ADD COLUMN IF NOT EXISTS pays_toleres_ids UUID[];

ALTER TABLE jeu.epreuve DROP CONSTRAINT IF EXISTS ck_epreuve_type_reponse;
ALTER TABLE jeu.epreuve ADD  CONSTRAINT ck_epreuve_type_reponse
    CHECK (type_reponse IN ('choix', 'carte', 'ordre', 'paires', 'mot',
                            'pays_multiples', 'choix_multiples'));

ALTER TABLE jeu.epreuve DROP CONSTRAINT IF EXISTS ck_epreuve_solution_si_ordre_paires;
ALTER TABLE jeu.epreuve ADD  CONSTRAINT ck_epreuve_solution_si_ordre_paires
    CHECK ((solution IS NOT NULL) = (type_reponse IN ('ordre', 'paires', 'mot', 'choix_multiples')));

ALTER TABLE jeu.epreuve DROP CONSTRAINT IF EXISTS ck_epreuve_pays_multiples_si;
ALTER TABLE jeu.epreuve ADD  CONSTRAINT ck_epreuve_pays_multiples_si
    CHECK ((pays_requis_ids IS NOT NULL) = (type_reponse = 'pays_multiples')
       AND (pays_toleres_ids IS NOT NULL) = (type_reponse = 'pays_multiples'));

-- Au moins deux pays requis, sans doublon entre les listes ; aucune
-- proposition (la carte EST la réponse) ; un pays d'épreuve n'aurait pas de
-- sens (la langue en couvre plusieurs) : la Tour d'Afrique et « Pose le pays »
-- ne la tirent donc jamais.
ALTER TABLE jeu.epreuve DROP CONSTRAINT IF EXISTS ck_epreuve_pays_multiples;
ALTER TABLE jeu.epreuve ADD  CONSTRAINT ck_epreuve_pays_multiples CHECK (
    type_reponse <> 'pays_multiples'
    OR (cardinality(pays_requis_ids) BETWEEN 2 AND 55
        AND cardinality(pays_toleres_ids) <= 55
        AND NOT (pays_requis_ids && pays_toleres_ids)
        AND cardinality(propositions) = 0
        AND pays_id IS NULL));

-- Un CHECK ne peut contenir de sous-requête : la règle passe par une fonction.
CREATE OR REPLACE FUNCTION jeu.sans_doublon(v SMALLINT[]) RETURNS BOOLEAN
LANGUAGE sql IMMUTABLE AS $$
    SELECT cardinality(v) = (SELECT COUNT(DISTINCT c) FROM unnest(v) c)
$$;

-- 3 à 6 propositions, au moins une bonne et au moins une fausse, clés
-- distinctes et dans la plage.
ALTER TABLE jeu.epreuve DROP CONSTRAINT IF EXISTS ck_epreuve_choix_multiples;
ALTER TABLE jeu.epreuve ADD  CONSTRAINT ck_epreuve_choix_multiples CHECK (
    type_reponse <> 'choix_multiples'
    OR (cardinality(propositions) BETWEEN 3 AND 6
        AND cardinality(solution) BETWEEN 1 AND cardinality(propositions) - 1
        AND 1 <= ALL (solution)
        AND cardinality(propositions) >= ALL (solution)
        AND jeu.sans_doublon(solution)));

-- ── 3. Réponse : les pays cochés ───────────────────────────────────────────
ALTER TABLE jeu.reponse ADD COLUMN IF NOT EXISTS pays_choisis_ids UUID[];

COMMIT;
