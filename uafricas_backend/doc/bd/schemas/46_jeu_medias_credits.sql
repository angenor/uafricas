-- ════════════════════════════════════════════════════════════════════════════
-- 46 — Crédit des médias d'épreuve
-- ════════════════════════════════════════════════════════════════════════════
-- Suppose 37. Additive et idempotente.
--
-- Les photos et les sons libres (Wikimedia Commons, Openverse) sont pour la
-- plupart sous CC BY ou CC BY-SA : leur réutilisation oblige à citer l'auteur,
-- la licence et la source. L'épreuve porte donc son crédit.
--
-- Le crédit n'est montré qu'à la CORRECTION, jamais avec la question : le nom
-- d'un fichier Commons ou celui d'un auteur (« Tunisia.with.my.eyes ») dit
-- souvent la réponse. Même règle que pour l'adresse du média : rien de ce qui
-- part avec la question ne doit trahir la réponse.

BEGIN;

ALTER TABLE jeu.epreuve ADD COLUMN IF NOT EXISTS media_credit VARCHAR(300);
ALTER TABLE jeu.epreuve ADD COLUMN IF NOT EXISTS media_source_url VARCHAR(500);

COMMENT ON COLUMN jeu.epreuve.media_credit IS
    'Auteur et licence du média (« Photo : Bernard Gagnon · CC BY-SA 3.0 »). Montré à la correction seulement.';
COMMENT ON COLUMN jeu.epreuve.media_source_url IS
    'Page d''origine du média (page Commons, Freesound…). Montrée à la correction seulement.';

-- Un crédit sans média n'a pas de sens.
ALTER TABLE jeu.epreuve DROP CONSTRAINT IF EXISTS ck_epreuve_media_credit;
ALTER TABLE jeu.epreuve ADD CONSTRAINT ck_epreuve_media_credit
    CHECK ((media_credit IS NULL AND media_source_url IS NULL) OR media_url IS NOT NULL);

COMMIT;
