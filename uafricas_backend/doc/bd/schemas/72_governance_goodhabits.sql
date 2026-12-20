-- ════════════════════════════════════════════════════════════════════════════
-- 72_governance_goodhabits.sql — fin de Badhabits, Goodhabits seul
-- ════════════════════════════════════════════════════════════════════════════
--
--  La plateforme ne publie plus de dénonciation : le volet « Badhabits »
--  (mauvaises pratiques) disparaît, « Goodhabits » (bonnes pratiques) reste.
--
--  1. `type_pratique` dit enfin ce qu'est une ligne de governance.bad_habit.
--     Jusqu'ici rien ne le disait : une félicitation était resservie comme une
--     « mauvaise pratique ». Faute de pouvoir trier les anciennes lignes, TOUTES
--     sont tenues pour des signalements et retirées (état « suspendu »).
--     Rien n'est effacé.
--  2. Deux CHECK rendent la règle infranchissable : un signalement ne peut plus
--     être publié, une bonne pratique n'accepte que les catégories positives.
--     `type_pratique` n'a PAS de valeur par défaut : l'ancien code, encore en
--     place pendant un déploiement, ne peut donc plus rien publier ici.
--  3. La table garde son nom (bad_habit) : le backend précédent la lit encore
--     pendant le déploiement, et `bad_habit` est recopié dans les journaux, les
--     points et les mises en avant.
--
--  À appliquer AVANT le déploiement, puis rejouer 39b_i18n_seed.sql (nouvelles
--  clés). Rejouable.
-- ════════════════════════════════════════════════════════════════════════════

BEGIN;

-- ── 1. Nature de la pratique et impact ──────────────────────────────────────
ALTER TABLE governance.bad_habit
    ADD COLUMN IF NOT EXISTS type_pratique VARCHAR(10),
    ADD COLUMN IF NOT EXISTS impact        VARCHAR(20);

UPDATE governance.bad_habit SET type_pratique = 'mauvaise' WHERE type_pratique IS NULL;

UPDATE governance.bad_habit
   SET etat = 'suspendu'
 WHERE type_pratique = 'mauvaise' AND etat NOT IN ('suspendu', 'supprime');

ALTER TABLE governance.bad_habit ALTER COLUMN type_pratique SET NOT NULL;

-- ── 2. Règles ───────────────────────────────────────────────────────────────
ALTER TABLE governance.bad_habit
    DROP CONSTRAINT IF EXISTS bad_habit_categorie_probleme_check,
    DROP CONSTRAINT IF EXISTS ck_bad_habit_type_pratique,
    DROP CONSTRAINT IF EXISTS ck_bad_habit_impact,
    DROP CONSTRAINT IF EXISTS ck_bad_habit_signalement_retire;

ALTER TABLE governance.bad_habit
    ADD CONSTRAINT ck_bad_habit_type_pratique
        CHECK (type_pratique IN ('bonne', 'mauvaise')),
    ADD CONSTRAINT ck_bad_habit_impact
        CHECK (impact IS NULL OR impact IN ('faible', 'fort', 'exemplaire')),
    ADD CONSTRAINT ck_bad_habit_signalement_retire
        CHECK (type_pratique = 'bonne' OR etat IN ('suspendu', 'supprime')),
    ADD CONSTRAINT bad_habit_categorie_probleme_check
        CHECK (CASE type_pratique
            WHEN 'bonne' THEN categorie_probleme IN (
                'civisme', 'service_public_exemplaire', 'solidarite',
                'innovation_sociale', 'initiative_citoyenne', 'leadership_exemplaire',
                'transparence', 'environnement', 'education', 'sante', 'autre')
            ELSE categorie_probleme IN (
                'corruption', 'service_public_defaillant', 'infrastructure_degradee',
                'acces_services_limite', 'insalubrite', 'probleme_securite', 'autre')
        END);

COMMENT ON COLUMN governance.bad_habit.type_pratique IS
    'bonne = Goodhabits ; mauvaise = ancien signalement Badhabits, retiré et non publiable.';
COMMENT ON COLUMN governance.bad_habit.impact IS
    'Impact d''une bonne pratique. `gravite` ne sert plus qu''aux anciens signalements.';

-- ── 3. Partages sur le mur ──────────────────────────────────────────────────
ALTER TABLE governance.partage_contribution
    DROP CONSTRAINT IF EXISTS partage_contribution_type_contribution_check;

UPDATE governance.partage_contribution
   SET type_contribution = 'goodhabits'
 WHERE type_contribution = 'badhabits';

ALTER TABLE governance.partage_contribution
    ADD CONSTRAINT partage_contribution_type_contribution_check
        CHECK (type_contribution IN ('factcheck', 'goodhabits', 'ideaforces'));

-- ── 4. Libellé de la permission ─────────────────────────────────────────────
UPDATE iam.permission SET nom = 'Modérer les Goodhabits' WHERE slug = 'bad_habit.moderer';

-- ── 5. Textes d'interface devenus sans objet ────────────────────────────────
-- Les traductions suivent par cascade. La réponse de la FAQ garde sa clé : elle
-- n'est retirée que si elle cite encore l'ancien nom, et revient au rejeu de 39b.
DELETE FROM shared.cle_traduction
 WHERE cle LIKE 'universite.gouvernance.badhabits.%'
    OR cle LIKE 'universite.gouvernance.modale_badhabits.%'
    OR cle LIKE 'universite.gouvernance.decouverte.badhabits.%'
    OR cle LIKE 'universite.gouvernance.niveaux.gravite.%'
    OR cle LIKE 'coquille.univers.novagouv.apps.badgoodhabits.%'
    OR cle LIKE 'projets.gouvernance.categories_probleme.%'
    OR cle IN ('universite.gouvernance.index.espaces.badhabits',
               'universite.gouvernance.niveaux.impact.moyen',
               'coquille.fil_ariane.badhabits',
               'coquille.fil_ariane.bad_good_habits',
               'publications.contribution.gravite',
               'publications.contribution.urgence')
    OR (cle = 'apropos.faq.q6.reponse' AND valeur_source LIKE '%BadGoodhabits%');

COMMIT;
