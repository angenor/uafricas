-- ============================================================================
--  39c — LANGUES AFRICAINES ET ARABE (feature 017, prolonge 015 et 016)
-- ============================================================================
--
--  Déclare dix langues, actives, après fr, en, es, pt. Leurs traductions
--  sont semées par 39b_i18n_seed.sql (généré depuis le bundle
--  `app/i18n/locales/<code>/`), qui DOIT passer après ce fichier : la clé
--  étrangère `traduction.langue_code` exige que la langue existe.
--
--  - `ar` : arabe standard moderne, seule langue de droite à gauche.
--  - `ff` : fulfulde DU NIGER (variété centre-orientale, ISO 639-3 `fuq`).
--    Le code court `ff` est retenu faute de mieux : les dossiers du bundle
--    n'admettent que [a-z0-9_-], ce qui exclut `ff-NE` ; `Intl` reçoit
--    `ff-Latn-NE` (useFormatLocale). Une autre variété (pulaar du Sénégal,
--    adamawa) prendrait un code régional distinct.
--  - Les traductions hors arabe ont été rédigées sans relecture native :
--    elles sont publiées telles quelles et se corrigent au back-office.
--
--  Idempotent : une langue déjà créée au back-office sous ce code est
--  laissée telle quelle (libellés, activation, ordre).
--  Suppose 39_i18n.sql.
-- ============================================================================

INSERT INTO shared.langue (code, libelle, libelle_natif, direction, actif, est_defaut, ordre) VALUES
    ('ar', 'Arabe',              'العربية',    'rtl', TRUE, FALSE,  4),
    ('ha', 'Haoussa',            'Hausa',      'ltr', TRUE, FALSE,  5),
    ('am', 'Amharique',          'አማርኛ',       'ltr', TRUE, FALSE,  6),
    ('zu', 'Zoulou',             'isiZulu',    'ltr', TRUE, FALSE,  7),
    ('yo', 'Yorouba',            'Èdè Yorùbá', 'ltr', TRUE, FALSE,  8),
    ('mg', 'Malgache',           'Malagasy',   'ltr', TRUE, FALSE,  9),
    ('ig', 'Igbo',               'Asụsụ Igbo', 'ltr', TRUE, FALSE, 10),
    ('wo', 'Wolof',              'Wolof',      'ltr', TRUE, FALSE, 11),
    ('ln', 'Lingala',            'Lingála',    'ltr', TRUE, FALSE, 12),
    ('ff', 'Fulfulde (Niger)',   'Fulfulde',   'ltr', TRUE, FALSE, 13)
ON CONFLICT (code) DO NOTHING;
