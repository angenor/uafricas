-- ════════════════════════════════════════════════════════════════════════════
-- 80 : AfroLang, une salle publique pour chaque langue de l'inventaire
--
-- « Toutes les salles devraient répondre » (21/12/2026). 211 langues sur 2 299
-- avaient une salle, héritée des groupes ethniques ; les autres montraient une
-- salle d'attente qui ne s'ouvrait pas. La salle d'une langue s'ouvre désormais
-- au premier qui y entre (`POST /api/afrolang/espace/langues/{code}/salle`).
--
-- Une telle salle est rattachée à SA LANGUE seule (`langue_inventaire`), sans
-- groupe ethnique : la note du 18/12 demande de ne jamais confondre peuple et
-- langue. La contrainte qui exigeait un groupe (08h) l'accepte maintenant.
-- Rejouable ; ne touche aucune ligne.
-- ════════════════════════════════════════════════════════════════════════════

BEGIN;

ALTER TABLE afrolang.salle DROP CONSTRAINT IF EXISTS chk_salle_groupe_present;
ALTER TABLE afrolang.salle
    ADD CONSTRAINT chk_salle_groupe_present
    CHECK (groupe_ethnique_id IS NOT NULL OR groupe_ethnique_libre IS NOT NULL OR langue_inventaire IS NOT NULL);

COMMIT;
