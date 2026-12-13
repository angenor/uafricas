-- ============================================================================
--  Migration 58 — Les Découvertes : inventeurs afro-descendants
--  (demande d'Issa du 2026-12-03)
-- ============================================================================
--  Une découverte était rattachée à un pays d'Afrique (pays_id NOT NULL). Un
--  inventeur afro-descendant (Lewis Latimer, Gladys West…) n'en a pas : on
--  donne son PAYS DE NAISSANCE, et la révélation le présente sans carte de
--  pays africain. Exactement l'un des deux est renseigné.
--
--  Domaine « telecommunications » ajouté (téléphone, voix sur internet).
--
--  Additive et idempotente : rien n'est supprimé, aucune donnée réécrite.
-- ============================================================================

BEGIN;

ALTER TABLE jeu.decouverte ALTER COLUMN pays_id DROP NOT NULL;
ALTER TABLE jeu.decouverte
    ADD COLUMN IF NOT EXISTS pays_naissance_id UUID REFERENCES shared.pays(id);

COMMENT ON COLUMN jeu.decouverte.pays_naissance_id IS
    'Inventeur afro-descendant : pays de naissance (hors d''Afrique en général). Exclusif de pays_id.';

ALTER TABLE jeu.decouverte DROP CONSTRAINT IF EXISTS ck_decouverte_origine;
ALTER TABLE jeu.decouverte ADD CONSTRAINT ck_decouverte_origine
    CHECK ((pays_id IS NULL) <> (pays_naissance_id IS NULL));

ALTER TABLE jeu.decouverte DROP CONSTRAINT IF EXISTS ck_decouverte_domaine;
ALTER TABLE jeu.decouverte ADD CONSTRAINT ck_decouverte_domaine
    CHECK (domaine IN ('mathematiques', 'metallurgie', 'architecture', 'savoir', 'medecine',
                       'chimie', 'energie', 'datation', 'telecommunications'));

COMMIT;
