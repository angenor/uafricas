-- ============================================================================
-- 68 : rôles de modération par module
-- ============================================================================
--
-- Le back-office n'ouvrait qu'aux rôles `admin` et `super_admin`. Il s'ouvre
-- désormais à tout rôle qui détient au moins une permission, chaque route
-- gardant la sienne (`middleware/admin.rs`). Cette migration fournit :
--
--  1. deux permissions plus étroites, pour modérer sans administrer :
--     `fiche_pays.moderer` (les contributions, pas la fiche) et
--     `afrolang_publication.moderer` (documents, vidéos et liens des salles) ;
--  2. trois rôles prêts à attribuer ;
--  3. le motif de retrait d'une publication de salle.
--
-- Additive et rejouable. Suppose 04h (catalogue de permissions) et 15_seed.
-- À appliquer AVANT le déploiement du code : il lit `motif_retrait`.
-- ============================================================================

BEGIN;

-- ── 0. Garde : sans 04h, les rôles naîtraient sans aucun droit Afrolang ────
DO $$
BEGIN
    IF (SELECT COUNT(*) FROM iam.permission
         WHERE slug IN ('afrolang.voir', 'afrolang.moderer')) < 2 THEN
        RAISE EXCEPTION 'Permissions Afrolang absentes : appliquer d''abord 04h_iam_permissions_backoffice.sql';
    END IF;
END $$;

-- ── 1. Permissions ─────────────────────────────────────────────────────────
INSERT INTO iam.permission (nom, slug, type_ressource, action, description) VALUES
    ('Modérer les contributions Afripulse', 'fiche_pays.moderer', 'fiche_pays', 'moderer',
     'Approuver, refuser, retirer ou réactiver une contribution, sans modifier la fiche elle-même'),
    ('Modérer les publications Afrolang', 'afrolang_publication.moderer', 'afrolang_publication', 'moderer',
     'Valider les liens et retirer les documents, vidéos et liens publiés dans les salles')
ON CONFLICT (slug) DO NOTHING;

-- Les rôles généraux existants suivent, comme dans 04h.
INSERT INTO iam.role_permission (role_id, permission_id)
SELECT r.id, p.id
  FROM iam.role r, iam.permission p
 WHERE r.slug IN ('admin', 'moderateur')
   AND p.slug IN ('fiche_pays.moderer', 'afrolang_publication.moderer')
ON CONFLICT DO NOTHING;

-- ── 2. Rôles ───────────────────────────────────────────────────────────────
-- `est_systeme = FALSE` : l'équipe peut les renommer et ajuster leurs droits.
INSERT INTO iam.role (nom, slug, description, est_systeme) VALUES
    ('Modérateur Afrolang', 'moderateur_afrolang',
     'Valide les propositions de salles, ferme une session pour abus, réactive une salle', FALSE),
    ('Modérateur des publications Afrolang', 'moderateur_publications_afrolang',
     'Valide ou retire les documents, vidéos et liens publiés dans les salles Afrolang', FALSE),
    ('Modérateur Afripulse', 'moderateur_afripulse',
     'Approuve ou refuse les contributions aux fiches pays, réactive celles que des signalements ont suspendues', FALSE)
ON CONFLICT DO NOTHING;

INSERT INTO iam.role_permission (role_id, permission_id)
SELECT r.id, p.id
  FROM (VALUES
        ('moderateur_afrolang',              'afrolang.voir'),
        ('moderateur_afrolang',              'afrolang.moderer'),
        ('moderateur_publications_afrolang', 'afrolang_publication.moderer'),
        ('moderateur_afripulse',             'fiche_pays.moderer')
       ) AS v(role_slug, permission_slug)
  JOIN iam.role r       ON r.slug = v.role_slug
  JOIN iam.permission p ON p.slug = v.permission_slug
ON CONFLICT DO NOTHING;

-- ── 3. Retrait d'une publication par la modération ─────────────────────────
-- Vide quand l'auteur retire lui-même la sienne.
ALTER TABLE afrolang.ressource_contribuee
    ADD COLUMN IF NOT EXISTS motif_retrait TEXT;

COMMIT;
