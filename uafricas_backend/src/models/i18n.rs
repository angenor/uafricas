//! Modèles publics de l'internationalisation du front-office (feature 015).

use std::collections::BTreeMap;

use serde::Serialize;
use sqlx::FromRow;

/// Une langue proposée dans le sélecteur du site.
#[derive(Debug, Serialize, FromRow)]
pub struct LanguePublique {
    pub code: String,
    pub libelle_natif: String,
    pub direction: String,
    pub est_defaut: bool,
}

/// Dictionnaire PLAT d'une langue : `{ "media.tele.titre": "…" }`.
///
/// `BTreeMap` et non `HashMap` : l'ordre des clés est stable, donc le corps
/// sérialisé l'est aussi, et l'empreinte (`version`/ETag) ne bouge que si le
/// contenu bouge.
#[derive(Debug, Serialize)]
pub struct MessagesLangue {
    pub code: String,
    pub version: String,
    pub messages: BTreeMap<String, String>,
}

/// Ligne `(cle, valeur)` lue pour construire un dictionnaire.
#[derive(Debug, FromRow)]
pub struct LigneMessage {
    pub cle: String,
    pub valeur: String,
}
