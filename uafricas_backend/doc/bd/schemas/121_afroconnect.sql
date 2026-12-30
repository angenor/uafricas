-- ════════════════════════════════════════════════════════════════════
-- 121_afroconnect.sql — Afroconnect remplace Africonnect (étape 1 : les avis)
-- ════════════════════════════════════════════════════════════════════
--
--  Maquette Bouillons/afroconnect-v1. Additive et rejouable : les avis
--  existants restent, avec leur adresse. Suppose 16_retrouve_amis et 39b.
--
--    • trois natures d'avis : recherche, merci, rencontre ;
--    • onze liens, déduits du type de relation pour les avis existants ;
--    • portrait dessiné, décor, photo floutée, question secrète (hachée) ;
--    • `nouvelles_at` : un avis se met en pause après six mois sans nouvelles
--      de son auteur (rien n'est écrit, la lecture le déduit) ;
--    • une rencontre ne peut pas porter de photo, de genre ni de description
--      physique : la base le refuse ;
--    • Guadeloupe, Martinique, Guyane, La Réunion et Mayotte deviennent
--      choisissables.
-- ════════════════════════════════════════════════════════════════════

ALTER TABLE retrouve_amis.avis_recherche
    ADD COLUMN IF NOT EXISTS nature          VARCHAR(12)  NOT NULL DEFAULT 'recherche',
    ADD COLUMN IF NOT EXISTS titre           VARCHAR(80),
    ADD COLUMN IF NOT EXISTS lien            VARCHAR(16),
    ADD COLUMN IF NOT EXISTS portrait        JSONB,
    ADD COLUMN IF NOT EXISTS decor           VARCHAR(16),
    ADD COLUMN IF NOT EXISTS photo_floue_url VARCHAR(500),
    ADD COLUMN IF NOT EXISTS photo_moi_url   VARCHAR(500),
    ADD COLUMN IF NOT EXISTS question        VARCHAR(160),
    ADD COLUMN IF NOT EXISTS reponse_hachee  TEXT,
    ADD COLUMN IF NOT EXISTS nouvelles_at    TIMESTAMPTZ  NOT NULL DEFAULT NOW(),
    ADD COLUMN IF NOT EXISTS relance_at      TIMESTAMPTZ,
    -- « Tout mettre en pause » (Vos données) : l'avis attend, rien n'est perdu.
    ADD COLUMN IF NOT EXISTS pause_at        TIMESTAMPTZ;

-- « Être retrouvable » : le surnom d'autrefois, lu par le rapprochement seul.
ALTER TABLE iam.utilisateur ADD COLUMN IF NOT EXISTS surnom_trouvable VARCHAR(60);

UPDATE retrouve_amis.avis_recherche SET lien = CASE type_relation::text
        WHEN 'amis_enfance' THEN 'amis'
        WHEN 'amis_ecole'   THEN 'camarades'
        WHEN 'collegue'     THEN 'collegues'
        WHEN 'frere_soeur'  THEN 'famille'
        WHEN 'parent'       THEN 'famille'
        ELSE 'autres' END
 WHERE lien IS NULL;
ALTER TABLE retrouve_amis.avis_recherche ALTER COLUMN lien SET DEFAULT 'autres';
ALTER TABLE retrouve_amis.avis_recherche ALTER COLUMN lien SET NOT NULL;

ALTER TABLE retrouve_amis.avis_recherche DROP CONSTRAINT IF EXISTS ck_avis_nature;
ALTER TABLE retrouve_amis.avis_recherche ADD CONSTRAINT ck_avis_nature
    CHECK (nature IN ('recherche', 'merci', 'rencontre'));
ALTER TABLE retrouve_amis.avis_recherche DROP CONSTRAINT IF EXISTS ck_avis_lien;
ALTER TABLE retrouve_amis.avis_recherche ADD CONSTRAINT ck_avis_lien
    CHECK (lien IN ('famille', 'racines', 'amis', 'camarades', 'collegues', 'voisins',
                    'coequipiers', 'voyageurs', 'bienfaiteurs', 'rencontres', 'autres'));
ALTER TABLE retrouve_amis.avis_recherche DROP CONSTRAINT IF EXISTS ck_avis_rencontre_sans_apparence;
ALTER TABLE retrouve_amis.avis_recherche ADD CONSTRAINT ck_avis_rencontre_sans_apparence
    CHECK (nature <> 'rencontre' OR (photo_url IS NULL AND photo_floue_url IS NULL AND photo_moi_url IS NULL
           AND portrait IS NULL AND genre_recherche IS NULL AND description_physique IS NULL));
ALTER TABLE retrouve_amis.avis_recherche DROP CONSTRAINT IF EXISTS ck_avis_titre;
ALTER TABLE retrouve_amis.avis_recherche ADD CONSTRAINT ck_avis_titre
    CHECK (nature = 'recherche' OR btrim(COALESCE(titre, '')) <> '');

CREATE INDEX IF NOT EXISTS idx_avis_lien ON retrouve_amis.avis_recherche (lien, created_at DESC)
    WHERE est_public AND etat = 'actif' AND deleted_at IS NULL;

-- ── Territoires choisissables (déjà connus de Librafrica) ───────────
INSERT INTO shared.pays (nom, code_iso2, code_iso3, indicatif_tel, capitale, continent) VALUES
    ('Guadeloupe', 'GP', 'GLP', '+590', 'Basse-Terre',    'Amérique du Nord'),
    ('Martinique', 'MQ', 'MTQ', '+596', 'Fort-de-France', 'Amérique du Nord'),
    ('Guyane',     'GF', 'GUF', '+594', 'Cayenne',        'Amérique du Sud'),
    ('La Réunion', 'RE', 'REU', '+262', 'Saint-Denis',    'Océan Indien'),
    ('Mayotte',    'YT', 'MYT', '+262', 'Mamoudzou',      'Océan Indien')
ON CONFLICT DO NOTHING;

-- Une étape privée (« cache ») ne sert à aucun rapprochement.
ALTER TABLE retrouve_amis.parcours_trouvable ADD COLUMN IF NOT EXISTS cache BOOLEAN NOT NULL DEFAULT FALSE;
CREATE OR REPLACE VIEW retrouve_amis.parcours_ouvert AS
    SELECT * FROM retrouve_amis.parcours_trouvable WHERE NOT cache;

-- ── Rapprochements : entre avis de recherche seulement ──────────────
CREATE OR REPLACE FUNCTION retrouve_amis.calculer_correspondances(p_avis_id UUID)
RETURNS TABLE(
    cible_type      retrouve_amis.type_cible,
    cible_id        UUID,
    score_total     NUMERIC(5,2),
    details         JSONB
) AS $$
DECLARE
    v_avis RECORD;
    v_auteur_id UUID;
BEGIN
    -- Charger l'avis source
    SELECT * INTO v_avis FROM retrouve_amis.avis_recherche WHERE id = p_avis_id AND deleted_at IS NULL;
    IF NOT FOUND THEN
        RETURN;
    END IF;
    -- Un merci ou une rencontre ne se rapproche jamais d'un profil (migration 121).
    IF v_avis.nature <> 'recherche' THEN
        RETURN;
    END IF;
    v_auteur_id := v_avis.auteur_id;

    -- ── Branche 1 : avis ↔ avis ───────────────────────────────────────────
    RETURN QUERY
    SELECT
        'avis'::retrouve_amis.type_cible AS cible_type,
        a2.id AS cible_id,
        (
            -- Score nom (40 pts) : max entre similarités directes et croisées
            GREATEST(
                similarity(unaccent(lower(v_avis.nom_recherche)), unaccent(lower(a2.nom_recherche))),
                COALESCE(similarity(unaccent(lower(v_avis.nom_recherche)), unaccent(lower(a2.prenom_recherche))), 0),
                COALESCE(similarity(unaccent(lower(COALESCE(v_avis.prenom_recherche, ''))), unaccent(lower(a2.nom_recherche))), 0),
                CASE
                    WHEN v_avis.prenom_recherche IS NOT NULL AND a2.prenom_recherche IS NOT NULL THEN
                        similarity(
                            unaccent(lower(v_avis.nom_recherche || ' ' || v_avis.prenom_recherche)),
                            unaccent(lower(a2.nom_recherche || ' ' || a2.prenom_recherche))
                        )
                    ELSE 0
                END
            ) * 40
            -- Score école (20 pts)
            + CASE
                WHEN v_avis.ecole IS NOT NULL AND a2.ecole IS NOT NULL THEN
                    similarity(unaccent(lower(v_avis.ecole)), unaccent(lower(a2.ecole))) * 20
                ELSE 0
              END
            -- Score ville (15 pts)
            + CASE
                WHEN v_avis.ville IS NOT NULL AND a2.ville IS NOT NULL THEN
                    similarity(unaccent(lower(v_avis.ville)), unaccent(lower(a2.ville))) * 15
                ELSE 0
              END
            -- Score période (15 pts) : ratio de chevauchement
            + CASE
                WHEN v_avis.periode_debut IS NOT NULL AND a2.periode_debut IS NOT NULL THEN
                    GREATEST(0,
                        LEAST(
                            COALESCE(v_avis.periode_fin, v_avis.periode_debut),
                            COALESCE(a2.periode_fin, a2.periode_debut)
                        )
                        - GREATEST(v_avis.periode_debut, a2.periode_debut)
                    )::NUMERIC / GREATEST(1,
                        GREATEST(
                            COALESCE(v_avis.periode_fin, v_avis.periode_debut),
                            COALESCE(a2.periode_fin, a2.periode_debut)
                        )
                        - LEAST(v_avis.periode_debut, a2.periode_debut)
                    ) * 15
                ELSE 0
              END
            -- Score pays (10 pts) : correspondance exacte
            + CASE
                WHEN v_avis.pays_id IS NOT NULL AND a2.pays_id IS NOT NULL AND v_avis.pays_id = a2.pays_id THEN 10
                ELSE 0
              END
        )::NUMERIC(5,2) AS score_total,
        jsonb_build_object(
            'nom', GREATEST(
                similarity(unaccent(lower(v_avis.nom_recherche)), unaccent(lower(a2.nom_recherche))),
                COALESCE(similarity(unaccent(lower(v_avis.nom_recherche)), unaccent(lower(a2.prenom_recherche))), 0),
                COALESCE(similarity(unaccent(lower(COALESCE(v_avis.prenom_recherche, ''))), unaccent(lower(a2.nom_recherche))), 0)
            ) * 40,
            'ecole', CASE
                WHEN v_avis.ecole IS NOT NULL AND a2.ecole IS NOT NULL THEN
                    similarity(unaccent(lower(v_avis.ecole)), unaccent(lower(a2.ecole))) * 20
                ELSE 0
            END,
            'ville', CASE
                WHEN v_avis.ville IS NOT NULL AND a2.ville IS NOT NULL THEN
                    similarity(unaccent(lower(v_avis.ville)), unaccent(lower(a2.ville))) * 15
                ELSE 0
            END,
            'periode', CASE
                WHEN v_avis.periode_debut IS NOT NULL AND a2.periode_debut IS NOT NULL THEN
                    GREATEST(0,
                        LEAST(
                            COALESCE(v_avis.periode_fin, v_avis.periode_debut),
                            COALESCE(a2.periode_fin, a2.periode_debut)
                        )
                        - GREATEST(v_avis.periode_debut, a2.periode_debut)
                    )::NUMERIC / GREATEST(1,
                        GREATEST(
                            COALESCE(v_avis.periode_fin, v_avis.periode_debut),
                            COALESCE(a2.periode_fin, a2.periode_debut)
                        )
                        - LEAST(v_avis.periode_debut, a2.periode_debut)
                    ) * 15
                ELSE 0
            END,
            'pays', CASE
                WHEN v_avis.pays_id IS NOT NULL AND a2.pays_id IS NOT NULL AND v_avis.pays_id = a2.pays_id THEN 10
                ELSE 0
            END
        ) AS details
    FROM retrouve_amis.avis_recherche a2
    WHERE a2.id != p_avis_id
      AND a2.auteur_id != v_auteur_id
      AND a2.etat = 'actif'
      AND a2.nature = 'recherche'
      AND a2.deleted_at IS NULL
      -- Pas dans la blacklist
      AND NOT EXISTS (
          SELECT 1 FROM retrouve_amis.blacklist bl
          WHERE bl.utilisateur_a_id = LEAST(v_auteur_id, a2.auteur_id)
            AND bl.utilisateur_b_id = GREATEST(v_auteur_id, a2.auteur_id)
      )
      -- Pas de correspondance active existante entre cet avis source et cet avis cible
      AND NOT EXISTS (
          SELECT 1 FROM retrouve_amis.correspondance c
          WHERE c.avis_id = p_avis_id AND c.cible_avis_id = a2.id
            AND c.etat NOT IN ('declinee', 'archivee')
      );

    -- ── Branche 2 : avis ↔ profil trouvable ───────────────────────────────
    RETURN QUERY
    SELECT
        'profil'::retrouve_amis.type_cible AS cible_type,
        u.id AS cible_id,
        best.score_total,
        best.details
    FROM iam.utilisateur u
    CROSS JOIN LATERAL (
        SELECT
            GREATEST(
                -- Score nom direct contre utilisateur (40 pts)
                GREATEST(
                    similarity(unaccent(lower(v_avis.nom_recherche)), unaccent(lower(u.nom))),
                    similarity(unaccent(lower(v_avis.nom_recherche)), unaccent(lower(u.prenom))),
                    similarity(unaccent(lower(COALESCE(v_avis.prenom_recherche, ''))), unaccent(lower(u.nom))),
                    similarity(unaccent(lower(COALESCE(v_avis.surnom, ''))), unaccent(lower(COALESCE(u.surnom_trouvable, '')))),
                    similarity(unaccent(lower(COALESCE(v_avis.prenom_recherche, ''))), unaccent(lower(COALESCE(u.surnom_trouvable, ''))))
                ) * 40
                -- Meilleur score école parmi les parcours (20 pts)
                + COALESCE((
                    SELECT MAX(similarity(unaccent(lower(v_avis.ecole)), unaccent(lower(p.nom)))) * 20
                    FROM retrouve_amis.parcours_ouvert p
                    WHERE p.utilisateur_id = u.id AND p.type_entree = 'ecole'
                      AND v_avis.ecole IS NOT NULL
                ), 0)
                -- Meilleur score ville parmi les parcours (15 pts)
                + COALESCE((
                    SELECT MAX(GREATEST(
                        similarity(unaccent(lower(v_avis.ville)), unaccent(lower(p.nom))),
                        COALESCE(similarity(unaccent(lower(v_avis.ville)), unaccent(lower(COALESCE(p.ville, '')))), 0)
                    )) * 15
                    FROM retrouve_amis.parcours_ouvert p
                    WHERE p.utilisateur_id = u.id
                      AND p.type_entree = 'ville_residence'
                      AND v_avis.ville IS NOT NULL
                ), 0)
                -- Meilleur score période parmi les parcours (15 pts)
                + COALESCE((
                    SELECT MAX(
                        GREATEST(0,
                            LEAST(
                                COALESCE(v_avis.periode_fin, v_avis.periode_debut),
                                COALESCE(p.periode_fin, p.periode_debut)
                            )
                            - GREATEST(v_avis.periode_debut, p.periode_debut)
                        )::NUMERIC / GREATEST(1,
                            GREATEST(
                                COALESCE(v_avis.periode_fin, v_avis.periode_debut),
                                COALESCE(p.periode_fin, p.periode_debut)
                            )
                            - LEAST(v_avis.periode_debut, p.periode_debut)
                        ) * 15
                    )
                    FROM retrouve_amis.parcours_ouvert p
                    WHERE p.utilisateur_id = u.id
                      AND v_avis.periode_debut IS NOT NULL
                      AND p.periode_debut IS NOT NULL
                ), 0)
                -- Score pays (10 pts)
                + CASE
                    WHEN v_avis.pays_id IS NOT NULL AND EXISTS (
                        SELECT 1 FROM retrouve_amis.parcours_ouvert p
                        WHERE p.utilisateur_id = u.id AND p.pays_id = v_avis.pays_id
                    ) THEN 10
                    ELSE 0
                  END
            )::NUMERIC(5,2) AS score_total,
            jsonb_build_object(
                'nom', GREATEST(
                    similarity(unaccent(lower(v_avis.nom_recherche)), unaccent(lower(u.nom))),
                    similarity(unaccent(lower(v_avis.nom_recherche)), unaccent(lower(u.prenom))),
                    similarity(unaccent(lower(COALESCE(v_avis.surnom, ''))), unaccent(lower(COALESCE(u.surnom_trouvable, ''))))
                ) * 40,
                'ecole', COALESCE((
                    SELECT MAX(similarity(unaccent(lower(v_avis.ecole)), unaccent(lower(p.nom)))) * 20
                    FROM retrouve_amis.parcours_ouvert p
                    WHERE p.utilisateur_id = u.id AND p.type_entree = 'ecole' AND v_avis.ecole IS NOT NULL
                ), 0),
                'ville', COALESCE((
                    SELECT MAX(similarity(unaccent(lower(v_avis.ville)), unaccent(lower(p.nom)))) * 15
                    FROM retrouve_amis.parcours_ouvert p
                    WHERE p.utilisateur_id = u.id AND p.type_entree = 'ville_residence' AND v_avis.ville IS NOT NULL
                ), 0),
                'periode', COALESCE((
                    SELECT MAX(
                        GREATEST(0,
                            LEAST(
                                COALESCE(v_avis.periode_fin, v_avis.periode_debut),
                                COALESCE(p.periode_fin, p.periode_debut)
                            )
                            - GREATEST(v_avis.periode_debut, p.periode_debut)
                        )::NUMERIC / GREATEST(1,
                            GREATEST(
                                COALESCE(v_avis.periode_fin, v_avis.periode_debut),
                                COALESCE(p.periode_fin, p.periode_debut)
                            )
                            - LEAST(v_avis.periode_debut, p.periode_debut)
                        ) * 15
                    )
                    FROM retrouve_amis.parcours_ouvert p
                    WHERE p.utilisateur_id = u.id AND v_avis.periode_debut IS NOT NULL AND p.periode_debut IS NOT NULL
                ), 0),
                'pays', CASE
                    WHEN v_avis.pays_id IS NOT NULL AND EXISTS (
                        SELECT 1 FROM retrouve_amis.parcours_ouvert p
                        WHERE p.utilisateur_id = u.id AND p.pays_id = v_avis.pays_id
                    ) THEN 10
                    ELSE 0
                END
            ) AS details
    ) best
    WHERE u.est_trouvable = TRUE
      AND u.id != v_auteur_id
      AND u.deleted_at IS NULL
      AND u.etat = 'actif'
      -- Pas dans la blacklist
      AND NOT EXISTS (
          SELECT 1 FROM retrouve_amis.blacklist bl
          WHERE bl.utilisateur_a_id = LEAST(v_auteur_id, u.id)
            AND bl.utilisateur_b_id = GREATEST(v_auteur_id, u.id)
      )
      -- Pas de correspondance active existante
      AND NOT EXISTS (
          SELECT 1 FROM retrouve_amis.correspondance c
          WHERE c.avis_id = p_avis_id AND c.cible_utilisateur_id = u.id
            AND c.etat NOT IN ('declinee', 'archivee')
      )
      AND best.score_total > 0;
END;
$$ LANGUAGE plpgsql;

-- ── Le nom dans les textes d'interface déjà semés ───────────────────
-- 39b ne réécrit jamais une valeur : même correction que 61 et 74.
UPDATE shared.cle_traduction SET valeur_source = replace(valeur_source, 'Africonnect', 'Afroconnect'), updated_at = NOW()
 WHERE valeur_source LIKE '%Africonnect%';
UPDATE shared.traduction SET valeur = replace(valeur, 'Africonnect', 'Afroconnect'), updated_at = NOW()
 WHERE valeur LIKE '%Africonnect%';
UPDATE social.question_fil
   SET pour_tous = replace(pour_tous, 'Africonnect', 'Afroconnect'), continent = replace(continent, 'Africonnect', 'Afroconnect'),
       diaspora = replace(diaspora, 'Africonnect', 'Afroconnect'), afrodescendant = replace(afrodescendant, 'Africonnect', 'Afroconnect'),
       bouton = replace(bouton, 'Africonnect', 'Afroconnect'), reponses = replace(reponses::text, 'Africonnect', 'Afroconnect')::jsonb
 WHERE concat_ws(' ', pour_tous, continent, diaspora, afrodescendant, bouton, reponses::text) LIKE '%Africonnect%';
UPDATE iam.permission SET nom = replace(nom, 'Africonnect', 'Afroconnect') WHERE nom LIKE '%Africonnect%';
