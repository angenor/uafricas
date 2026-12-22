-- =============================================================================
-- 87 — Réactions aux messages des discussions (fil v2, étape 8 ; note partie 13)
-- =============================================================================
-- Additive et rejouable. Une réaction par membre et par message, parmi les
-- douze animaux de `social.reaction` (migration 82). « J'aime pas » n'est
-- jamais servi à un autre que son auteur : la règle est dans le serveur
-- (handlers/messagerie.rs), la table garde la vérité.
-- =============================================================================

CREATE TABLE IF NOT EXISTS social.message_reaction (
    message_id  UUID        NOT NULL REFERENCES social.message(id) ON DELETE CASCADE,
    membre_id   UUID        NOT NULL REFERENCES iam.utilisateur(id) ON DELETE CASCADE,
    animal      VARCHAR(12) NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (message_id, membre_id),
    CONSTRAINT ck_message_reaction_animal CHECK (animal IN
        ('jaime', 'jadore', 'fierte', 'rire', 'emerveille', 'tendresse',
         'bravo', 'bizarre', 'triste', 'pasaime', 'force', 'recueil'))
);
