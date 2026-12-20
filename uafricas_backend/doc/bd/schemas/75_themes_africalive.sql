-- ============================================================================
-- 75 : thèmes communs à Africalive et à Africans International
-- ============================================================================
--
-- Document « Africalive : thèmes et actions » : 118 thèmes, plus « autre ».
-- L'identifiant seul est stocké ; la liste est tenue par l'API
-- (`constants/themes_africalive.rs`) et les noms par les traductions
-- (`themes.noms.*`).
--
--  innovation.africantive.theme   remplace le domaine à la saisie ;
--                                 `domaine_id` reste lu pour les anciennes fiches
--  media_content.evenement.type   reçoit désormais l'identifiant du thème
--
-- Additive et rejouable. À appliquer AVANT le déploiement : l'API lit la
-- colonne. Les anciens libellés sans équivalent net (« Développement durable »,
-- « Économie & Finance »…) sont gardés et s'affichent toujours.
-- ============================================================================

BEGIN;

ALTER TABLE innovation.africantive
    ADD COLUMN IF NOT EXISTS theme VARCHAR(80);

CREATE INDEX IF NOT EXISTS idx_africantive_theme
    ON innovation.africantive (theme) WHERE deleted_at IS NULL;

COMMENT ON COLUMN innovation.africantive.theme IS
    'Thème de la liste Africalive (constants/themes_africalive.rs), ou « autre » précisé par domaine_autre';

-- ── Initiatives déjà publiées : domaine → thème, quand le sens est le même
UPDATE innovation.africantive a
   SET theme = m.theme
  FROM shared.domaine_secteur d
  JOIN (VALUES
        ('agriculture', 'agriculture'),
        ('artisanat', 'artisanat'),
        ('education', 'education'),
        ('energie', 'energie'),
        ('gouvernance', 'bonne_gouvernance'),
        ('medias-communication', 'medias_communication'),
        ('sante', 'sante'),
        ('telecommunications', 'internet_telecommunications'),
        ('union-des-africains', 'integration_africaine')
       ) AS m(domaine, theme) ON m.domaine = d.slug
 WHERE a.domaine_id = d.id
   AND a.theme IS NULL;

UPDATE innovation.africantive
   SET theme = 'autre'
 WHERE theme IS NULL AND domaine_id IS NULL AND domaine_autre IS NOT NULL;

-- ── Événements : anciens libellés → thème
UPDATE media_content.evenement e
   SET type = m.theme
  FROM (VALUES
        ('Entrepreneuriat', 'entrepreneuriat'),
        ('Éducation & Formation', 'education'),
        ('Santé & Bien-être', 'sante'),
        ('Agriculture & Agroalimentaire', 'agriculture'),
        ('Gouvernance & Société civile', 'bonne_gouvernance'),
        ('Énergie', 'energie'),
        ('Jeunesse & Leadership', 'jeunesse'),
        ('Tourisme & Patrimoine', 'tourisme'),
        ('Culture & Arts', 'culture'),
        ('Sport', 'sport'),
        ('Autre', 'autre')
       ) AS m(ancien, theme)
 WHERE e.type = m.ancien;

COMMIT;
