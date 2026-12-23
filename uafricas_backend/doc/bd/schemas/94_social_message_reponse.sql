-- ============================================================================
-- 94 — Messagerie : répondre à un message (maquette du fil v2, « citer »)
-- ----------------------------------------------------------------------------
-- Additive et rejouable. Un message peut citer un message de la MÊME
-- conversation (contrôlé par le serveur à l'envoi). Le message cité supprimé
-- reste cité, sans son contenu : c'est la lecture qui le masque.
-- ============================================================================

ALTER TABLE social.message
    ADD COLUMN IF NOT EXISTS reponse_a_id UUID REFERENCES social.message(id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS idx_message_reponse_a
    ON social.message (reponse_a_id) WHERE reponse_a_id IS NOT NULL;
