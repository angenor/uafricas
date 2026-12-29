-- ============================================================================
-- 113 : Librafrica, La seconde soutenance (maquette librafrica-v2, étape 10)
-- ============================================================================
--
-- On invite un auteur à présenter son travail. RIEN ne paraît sans son accord :
-- l'évènement Africalive n'est créé qu'à son « oui » (`evenement_id`), et il
-- peut le reprendre. Une lecture partagée passe par le même chemin.
--
-- Additive et rejouable. À appliquer avant le déploiement. Suppose la 112.
-- ============================================================================

BEGIN;

CREATE TABLE IF NOT EXISTS media_content.librafrica_rencontre (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    livre_id     UUID        NOT NULL REFERENCES media_content.livre(id) ON DELETE CASCADE,
    membre_id    UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,  -- qui invite
    lecture_id   UUID        REFERENCES media_content.librafrica_lecture(id) ON DELETE SET NULL,
    lieu         VARCHAR(120) NOT NULL,           -- la localité ou l'organisation
    mode         VARCHAR(5)  NOT NULL CHECK (mode IN ('ligne', 'place', 'deux')),
    publics      TEXT[]      NOT NULL CHECK (cardinality(publics) BETWEEN 1 AND 8),
    invites      TEXT[]      NOT NULL DEFAULT '{}' CHECK (cardinality(invites) <= 14),
    prevenir     UUID[]      NOT NULL DEFAULT '{}', -- auteurs invités, prévenus après l'accord
    debut        TIMESTAMPTZ,                     -- NULL : à fixer avec l'auteur
    propose      TIMESTAMPTZ,                     -- l'autre date voulue par l'auteur
    etat         VARCHAR(10) NOT NULL DEFAULT 'attente'
                 CHECK (etat IN ('attente', 'date', 'acceptee', 'refusee', 'annulee')),
    decide_le    TIMESTAMPTZ,
    evenement_id UUID        REFERENCES media_content.evenement(id) ON DELETE SET NULL,
    compte_rendu VARCHAR(1500),
    rendu_accepte_le TIMESTAMPTZ,                 -- l'auteur a dit oui au compte rendu
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CHECK (etat <> 'date' OR propose IS NOT NULL),
    CHECK (etat <> 'acceptee' OR (debut IS NOT NULL AND decide_le IS NOT NULL)),
    CHECK (evenement_id IS NULL OR etat = 'acceptee'),
    CHECK (rendu_accepte_le IS NULL OR compte_rendu IS NOT NULL)
);
CREATE INDEX IF NOT EXISTS idx_librafrica_rencontre_livre ON media_content.librafrica_rencontre (livre_id);
CREATE INDEX IF NOT EXISTS idx_librafrica_rencontre_membre ON media_content.librafrica_rencontre (membre_id);
CREATE UNIQUE INDEX IF NOT EXISTS uq_librafrica_rencontre_attente
    ON media_content.librafrica_rencontre (livre_id, membre_id) WHERE etat IN ('attente', 'date');

COMMIT;
