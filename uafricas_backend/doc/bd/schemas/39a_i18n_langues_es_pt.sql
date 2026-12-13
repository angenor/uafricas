-- ============================================================================
--  39a — LANGUES ESPAGNOL ET PORTUGAIS (feature 016, prolonge 015)
-- ============================================================================
--
--  Déclare `es` et `pt`, actives, après `fr` et `en`. Leurs traductions
--  sont semées par 39b_i18n_seed.sql (généré depuis le bundle
--  `app/i18n/locales/{es,pt}/`), qui DOIT passer après ce fichier : la
--  clé étrangère `traduction.langue_code` exige que la langue existe.
--
--  Le portugais est rédigé dans la norme européenne/africaine (AO 1990 :
--  Angola, Mozambique, Cap-Vert, Guinée-Bissau, São Tomé), d'où le code
--  `pt` et non `pt-BR`.
--
--  Idempotent : une langue déjà créée au back-office sous ce code est
--  laissée telle quelle (libellés, activation, ordre).
--  Suppose 39_i18n.sql.
-- ============================================================================

INSERT INTO shared.langue (code, libelle, libelle_natif, direction, actif, est_defaut, ordre) VALUES
    ('es', 'Espagnol',  'Español',   'ltr', TRUE, FALSE, 2),
    ('pt', 'Portugais', 'Português', 'ltr', TRUE, FALSE, 3)
ON CONFLICT (code) DO NOTHING;
