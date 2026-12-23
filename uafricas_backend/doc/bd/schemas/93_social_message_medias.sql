-- ============================================================================
-- 93 — Messagerie : photo, message vocal et animal (maquette du fil v2, § 7.4)
-- ============================================================================
-- Additive et rejouable. Un message garde sa ligne dans `social.message` ; il
-- gagne un genre. Les fichiers (photo réencodée en JPEG, voix en MP3, l'une et
-- l'autre sans métadonnée) sont rangés sous COFFRE_DIR/messagerie/, que Nginx
-- ne sert pas : seuls les deux membres de la conversation les lisent, par une
-- adresse signée de 12 h.
-- ============================================================================

ALTER TABLE social.message
  ADD COLUMN IF NOT EXISTS genre    VARCHAR(10) NOT NULL DEFAULT 'texte',
  ADD COLUMN IF NOT EXISTS animal   VARCHAR(20),
  ADD COLUMN IF NOT EXISTS fichier  VARCHAR(80),
  ADD COLUMN IF NOT EXISTS duree_s  SMALLINT;

DO $$
BEGIN
  IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ck_message_genre') THEN
    ALTER TABLE social.message ADD CONSTRAINT ck_message_genre
      CHECK (genre IN ('texte', 'photo', 'voix', 'animal'));
  END IF;

  -- Un texte a de 1 à 2 000 caractères ; une photo, une voix ou un animal peut
  -- venir sans texte (une légende de photo reste possible).
  IF EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ck_message_contenu_longueur') THEN
    ALTER TABLE social.message DROP CONSTRAINT ck_message_contenu_longueur;
  END IF;
  ALTER TABLE social.message ADD CONSTRAINT ck_message_contenu_longueur
    CHECK (char_length(contenu) <= 2000 AND (genre <> 'texte' OR char_length(contenu) >= 1));

  IF NOT EXISTS (SELECT 1 FROM pg_constraint WHERE conname = 'ck_message_genre_coherent') THEN
    ALTER TABLE social.message ADD CONSTRAINT ck_message_genre_coherent CHECK (
      (genre = 'texte'  AND animal IS NULL AND fichier IS NULL)
      OR (genre = 'animal' AND animal IS NOT NULL AND fichier IS NULL)
      OR (genre = 'photo'  AND fichier IS NOT NULL AND animal IS NULL)
      OR (genre = 'voix'   AND fichier IS NOT NULL AND animal IS NULL AND duree_s BETWEEN 1 AND 120)
    );
  END IF;
END $$;
