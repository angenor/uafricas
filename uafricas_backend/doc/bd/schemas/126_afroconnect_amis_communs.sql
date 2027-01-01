-- ════════════════════════════════════════════════════════════════════════════
-- 126 : Afroconnect, les amis en commun comptent dans « Ma route »
-- ════════════════════════════════════════════════════════════════════════════
-- Additive et rejouable. Suppose la migration 122.
-- Un accord à part (`amis`) : celui des lieux promet de ne montrer que le lieu
-- et les années. Sans ligne, c'est non, comme pour les autres.
ALTER TABLE retrouve_amis.accord DROP CONSTRAINT IF EXISTS accord_type_check;
ALTER TABLE retrouve_amis.accord ADD CONSTRAINT accord_type_check
    CHECK (type IN ('croisement', 'amis', 'origine', 'suggestions', 'messages'));
