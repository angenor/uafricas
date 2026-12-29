//! Dépôt dans Librafrica (migration 106) : le texte de l'accord, les formats
//! acceptés, les choix d'accès.
//!
//! Le texte de l'accord vit ICI, pas dans les messages d'interface : un message
//! se corrige au back-office, un accord signé doit rester celui que l'auteur a
//! lu. Toute correction change `VERSION_ACCORD`. Français et anglais ; les
//! autres langues lisent le français.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const VERSION_ACCORD: &str = "2026-12-28";
/// 50 Mo, comme la page.
pub const FICHIER_MAX: usize = 50 * 1024 * 1024;

pub const ACCES: [&str; 6] = ["lire", "demande", "fiche", "membres", "date", "personnes"];
pub const TELECHARGEMENTS: [&str; 4] = ["non", "demande", "protegee", "fichier"];
pub const USAGES: [&str; 5] = ["impr", "cours", "trad", "audio", "ia"];

pub fn langue(l: &str) -> &'static str {
    if l == "en" { "en" } else { "fr" }
}

// ── L'accord ────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Signataire {
    /// Il a écrit seul.
    Seul,
    /// Il dépose un travail écrit à plusieurs.
    Ensemble,
    /// Co-auteur invité à signer.
    Coauteur,
}

#[derive(Serialize)]
pub struct Texte {
    pub version: &'static str,
    pub langue: &'static str,
    pub titre: &'static str,
    pub sous_titre: &'static str,
    pub clauses: Vec<&'static str>,
    pub protections: Vec<&'static str>,
}

pub fn texte(l: &str, qui: Signataire, commandee: bool) -> Texte {
    let langue = langue(l);
    let en = langue == "en";
    let d = |fr: &'static str, anglais: &'static str| if en { anglais } else { fr };
    let mut clauses = vec![match qui {
        Signataire::Coauteur => d(
            "Je suis co-auteur de ce travail, et c’est moi qui remplis ce formulaire.",
            "I am a co-author of this work, and I am the one filling in this form.",
        ),
        _ => d(
            "Je suis l’auteur de ce travail, et c’est moi qui remplis ce formulaire.",
            "I am the author of this work, and I am the one filling in this form.",
        ),
    }];
    clauses.push(d(
        "Je détiens les droits. Si une revue, un éditeur ou une université en détient une part, j’ai son accord écrit.",
        "I hold the rights. If a journal, a publisher or a university holds a share of them, I have its written consent.",
    ));
    if commandee {
        clauses.push(d(
            "Celui qui a commandé l’étude accepte ce partage par écrit.",
            "Whoever commissioned the study agrees in writing to this sharing.",
        ));
    }
    if qui == Signataire::Ensemble {
        clauses.push(d(
            "Mes co-auteurs seront invités à signer. Le texte reste fermé tant qu’ils n’ont pas tous dit oui.",
            "My co-authors will be invited to sign. The text stays closed until they have all said yes.",
        ));
    }
    clauses.push(d(
        "Les photos, cartes, tableaux et citations d’autres personnes portent leur nom, et j’ai le droit de les montrer.",
        "Photos, maps, tables and quotations by other people carry their names, and I have the right to show them.",
    ));
    clauses.push(d(
        "Le texte ne montre pas le nom, l’adresse ou la santé d’une personne qui n’a pas donné son accord.",
        "The text does not reveal the name, address or health of anyone who has not given their consent.",
    ));
    clauses.push(d(
        "J’autorise AfricanS à montrer ce travail sur Librafrica, selon mes choix, gratuitement et pour un usage gratuit seulement. Cet accord n’est pas exclusif : je garde tous mes droits.",
        "I allow AfricanS to show this work on Librafrica, according to my choices, free of charge and for free use only. This agreement is not exclusive: I keep all my rights.",
    ));
    Texte {
        version: VERSION_ACCORD,
        langue,
        titre: d("Accord de l’auteur", "Author’s agreement"),
        sous_titre: d(
            "Autorisation de diffusion non exclusive, Librafrica, réseau AfricanS",
            "Non-exclusive permission to share, Librafrica, AfricanS network",
        ),
        clauses,
        protections: vec![
            d("Mon nom reste attaché au travail, partout.", "My name stays attached to the work, everywhere."),
            d("Je change mes choix ou je retire mon travail quand je veux.", "I change my choices or withdraw my work whenever I want."),
            d(
                "Mon travail reste gratuit. AfricanS ne le donne à personne d’autre.",
                "My work stays free of charge. AfricanS gives it to no one else.",
            ),
            d(
                "Une copie gardée ne s’ouvre que pour une personne, sur un seul appareil.",
                "A saved copy opens for one person only, on a single device.",
            ),
            d("Je reçois une preuve datée de mon dépôt.", "I receive dated proof of my deposit."),
        ],
    }
}

/// Ce que l'auteur a choisi, contrôlé.
#[derive(Clone, Debug, Deserialize, Default)]
#[serde(default)]
pub struct Choix {
    pub ouvert_a: String,
    pub ouvert_le: Option<chrono::NaiveDate>,
    pub telechargement: String,
    pub usages: Vec<String>,
    /// « Personnes choisies » : leurs courriels.
    pub lecteurs: Vec<String>,
}

impl Choix {
    /// Range les choix : rien de contradictoire ne passe, rien n'est ouvert par défaut.
    /// `papier` : aucun texte n'est déposé, seule la fiche se voit.
    pub fn controler(mut self, papier: bool, auteur: &str) -> Result<Choix, &'static str> {
        if papier {
            self.ouvert_a = "fiche".into();
        }
        if !ACCES.contains(&self.ouvert_a.as_str()) {
            return Err("Choisissez qui peut lire.");
        }
        if self.ouvert_a == "date" && self.ouvert_le.is_none() {
            return Err("Choisissez la date.");
        }
        if self.ouvert_a != "date" {
            self.ouvert_le = None;
        }
        self.lecteurs = if self.ouvert_a == "personnes" { courriels(&self.lecteurs, 100)? } else { vec![] };
        self.lecteurs.retain(|c| c != auteur);
        if self.ouvert_a == "personnes" && self.lecteurs.is_empty() {
            return Err("Donnez au moins un courriel.");
        }
        if self.ouvert_a == "fiche" {
            self.telechargement = "non".into();
            self.usages.clear();
        }
        if !TELECHARGEMENTS.contains(&self.telechargement.as_str()) {
            return Err("Dites si l’on peut télécharger.");
        }
        if self.telechargement == "fichier" && self.ouvert_a != "lire" {
            return Err("Le fichier ne se donne que si tout le monde peut lire.");
        }
        self.usages.retain(|u| USAGES.contains(&u.as_str()));
        self.usages.sort();
        self.usages.dedup();
        Ok(self)
    }

    /// Les choix en toutes lettres, tels qu'ils entrent dans l'accord.
    pub fn en_lettres(&self, l: &str) -> Vec<(&'static str, String)> {
        let en = langue(l) == "en";
        let d = |fr: &'static str, anglais: &'static str| if en { anglais } else { fr };
        let acces = match self.ouvert_a.as_str() {
            "lire" => d("Lire en ligne", "Read online"),
            "demande" => d("Sur demande", "On request"),
            "membres" => d("Réservé aux membres", "Members only"),
            "date" => d("À partir d’une date", "From a date"),
            "personnes" => d("Personnes choisies", "Chosen people"),
            _ => d("Fiche seulement", "Record only"),
        };
        let acces = match self.ouvert_le {
            Some(j) => format!("{acces}{}{}", d(", dès le ", ", from "), j.format(d("%d/%m/%Y", "%Y-%m-%d"))),
            None => acces.to_string(),
        };
        let tele = match self.telechargement.as_str() {
            "demande" => d("Sur demande, en privé", "On request, in private"),
            "protegee" => d("Oui, une copie protégée", "Yes, a protected copy"),
            "fichier" => d("Oui, le fichier", "Yes, the file"),
            _ => d("Non", "No"),
        };
        let usage = |u: &str| match u {
            "impr" => d("l’imprimer", "print it"),
            "cours" => d("l’utiliser en cours", "use it in class"),
            "trad" => d("le traduire", "translate it"),
            "audio" => d("le lire à voix haute", "read it aloud"),
            _ => d("entraîner une intelligence artificielle", "train an artificial intelligence"),
        };
        let liste = |oui: bool| {
            let v: Vec<&str> = USAGES.iter().filter(|u| self.usages.iter().any(|x| x == *u) == oui).map(|u| usage(u)).collect();
            if v.is_empty() { d("rien de plus", "nothing more").to_string() } else { v.join(", ") }
        };
        vec![
            (d("Accès", "Access"), acces),
            (d("Télécharger", "Download"), tele.to_string()),
            (d("Autorisé sans me demander", "Allowed without asking me"), liste(true)),
            (d("Interdit sans mon accord", "Forbidden without my consent"), liste(false)),
        ]
    }
}

/// Courriels nettoyés, sans doublon. Une adresse fausse est refusée, pas oubliée.
pub fn courriels(bruts: &[String], max: usize) -> Result<Vec<String>, &'static str> {
    let mut liste: Vec<String> = Vec::new();
    for c in bruts.iter().map(|c| c.trim().to_lowercase()).filter(|c| !c.is_empty()) {
        if !courriel_plausible(&c) {
            return Err("Un des courriels n’est pas correct.");
        }
        if !liste.contains(&c) {
            liste.push(c);
        }
    }
    if liste.len() > max { Err("Il y a trop de courriels.") } else { Ok(liste) }
}

pub fn courriel_plausible(c: &str) -> bool {
    c.len() <= 254
        && c.parse::<lettre::Address>().is_ok()
        && c.rsplit_once('@').is_some_and(|(_, d)| d.contains('.') && !d.ends_with('.'))
}

// ── Le fichier ──────────────────────────────────────────────────────────────

pub fn dossier() -> PathBuf {
    PathBuf::from(std::env::var("COFFRE_DIR").unwrap_or_else(|_| "./coffre".into())).join("librafrica")
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Format {
    pub forme: &'static str,
    pub ext: &'static str,
    pub mime: &'static str,
}

const FORMATS: [Format; 11] = [
    Format { forme: "pdf", ext: "pdf", mime: "application/pdf" },
    Format { forme: "epub", ext: "epub", mime: "application/epub+zip" },
    Format { forme: "word", ext: "docx", mime: "application/vnd.openxmlformats-officedocument.wordprocessingml.document" },
    Format { forme: "word", ext: "odt", mime: "application/vnd.oasis.opendocument.text" },
    Format { forme: "word", ext: "doc", mime: "application/msword" },
    Format { forme: "word", ext: "rtf", mime: "application/rtf" },
    Format { forme: "photo", ext: "jpg", mime: "image/jpeg" },
    Format { forme: "son", ext: "mp3", mime: "audio/mpeg" },
    Format { forme: "son", ext: "ogg", mime: "audio/ogg" },
    Format { forme: "son", ext: "wav", mime: "audio/wav" },
    Format { forme: "son", ext: "m4a", mime: "audio/mp4" },
];

/// Reconnu à son contenu, jamais à son nom.
pub fn reconnaitre(o: &[u8]) -> Option<Format> {
    let contient = |m: &[u8], dans: &[u8]| dans.windows(m.len()).any(|w| w == m);
    let debut = &o[..o.len().min(200)];
    let ext = if o.starts_with(b"%PDF-") {
        "pdf"
    } else if o.starts_with(b"PK\x03\x04") {
        if contient(b"application/epub+zip", debut) {
            "epub"
        } else if contient(b"application/vnd.oasis.opendocument.text", debut) {
            "odt"
        } else if contient(b"word/document.xml", o) {
            "docx"
        } else {
            return None;
        }
    } else if o.starts_with(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]) {
        "doc"
    } else if o.starts_with(b"{\\rtf") {
        "rtf"
    } else if matches!(crate::services::coffre::type_reconnu(o), Some("image/jpeg" | "image/png" | "image/webp")) {
        "jpg" // toujours réencodée
    } else if o.starts_with(b"ID3") || o.len() > 2 && o[0] == 0xFF && o[1] & 0xE0 == 0xE0 {
        "mp3"
    } else if o.starts_with(b"OggS") {
        "ogg"
    } else if o.len() > 12 && o.starts_with(b"RIFF") && &o[8..12] == b"WAVE" {
        "wav"
    } else if o.len() > 12 && &o[4..8] == b"ftyp" {
        "m4a"
    } else {
        return None;
    };
    FORMATS.into_iter().find(|f| f.ext == ext)
}

/// Un nom de fichier à nous : UUID et extension connue, rien d'autre.
pub fn nom_sur(nom: &str) -> bool {
    nom.rsplit_once('.').is_some_and(|(base, ext)| Uuid::parse_str(base).is_ok() && FORMATS.iter().any(|f| f.ext == ext))
}

/// Écrit le texte sous un nom opaque. Une photo perd ses métadonnées, un son
/// aussi : un téléphone y note le lieu. Rend le nom et le type.
pub fn ranger(octets: &[u8], format: Format) -> Result<String, String> {
    let dossier = dossier();
    std::fs::create_dir_all(&dossier).map_err(|e| format!("Dossier indisponible : {e}"))?;
    let nom = format!("{}.{}", Uuid::new_v4(), format.ext);
    let cible = dossier.join(&nom);
    let resultat = match format.forme {
        "photo" => crate::services::image_validation::photo_et_vignette(octets)
            .map_err(|e| e.message())
            .and_then(|(grand, _)| std::fs::write(&cible, grand).map_err(|e| e.to_string())),
        "son" => son_propre(octets, &cible, format.ext),
        _ => std::fs::write(&cible, octets).map_err(|e| e.to_string()),
    };
    match resultat {
        Ok(()) => Ok(nom),
        Err(e) => {
            let _ = std::fs::remove_file(&cible);
            Err(e)
        }
    }
}

/// Le son recopié tel quel, sans métadonnée ni pochette. Le format d'entrée est
/// imposé : ffmpeg ne devine rien.
fn son_propre(octets: &[u8], cible: &Path, ext: &str) -> Result<(), String> {
    let source = cible.with_extension("recu");
    std::fs::write(&source, octets).map_err(|e| e.to_string())?;
    let entree = if ext == "m4a" { "mov" } else { ext };
    let sortie = std::process::Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y", "-f", entree, "-i"])
        .arg(&source)
        .args(["-map", "0:a:0", "-vn", "-c", "copy", "-map_metadata", "-1", "-map_metadata:s:a", "-1", "-map_chapters", "-1"])
        .arg(cible)
        .output();
    let _ = std::fs::remove_file(&source);
    match sortie {
        Ok(s) if s.status.success() => Ok(()),
        Ok(s) => {
            log::warn!("librafrica : son refusé par ffmpeg : {}", String::from_utf8_lossy(&s.stderr));
            Err("Ce son ne se lit pas. Choisissez un fichier MP3, M4A, OGG ou WAV.".into())
        }
        Err(e) => {
            log::error!("ffmpeg indisponible : {e}");
            Err("Ce son n’a pas pu être préparé.".into())
        }
    }
}

pub fn effacer(nom: &str) {
    if nom_sur(nom) {
        let _ = std::fs::remove_file(dossier().join(nom));
    }
}

/// L'ancien `type_document`, encore lu par les autres pages du site.
pub fn ancien_type(type_cle: &str, famille: &str) -> &'static str {
    match (famille, type_cle) {
        ("diplome", "doctorat" | "exercice") => "Thèse",
        ("diplome", _) => "Mémoire",
        ("recherche", _) => "Article de revue",
        ("commande" | "terrain" | "donnees", _) => "Rapport",
        ("litt", "roman") => "Roman",
        (_, "autre") => "Autre",
        _ => "Livre",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choix(a: &str, t: &str) -> Choix {
        Choix { ouvert_a: a.into(), telechargement: t.into(), ..Default::default() }
    }

    #[test]
    fn les_choix_ne_s_ouvrent_jamais_seuls() {
        assert!(choix("", "non").controler(false, "").is_err());
        assert!(choix("tout", "non").controler(false, "").is_err());
        assert!(choix("date", "non").controler(false, "").is_err());
        assert!(choix("personnes", "non").controler(false, "").is_err());
        assert!(choix("membres", "fichier").controler(false, "").is_err(), "le fichier suppose la lecture ouverte à tous");
        assert!(choix("lire", "fichier").controler(false, "").is_ok());
        let papier = Choix { usages: vec!["ia".into()], ..choix("lire", "fichier") }.controler(true, "").unwrap();
        assert_eq!((papier.ouvert_a.as_str(), papier.telechargement.as_str(), papier.usages.len()), ("fiche", "non", 0));
        let soi = Choix { lecteurs: vec!["Moi@ex.org".into()], ..choix("personnes", "non") };
        assert!(soi.controler(false, "moi@ex.org").is_err());
    }

    #[test]
    fn l_intelligence_artificielle_est_interdite_par_defaut() {
        let l = choix("lire", "demande").controler(false, "").unwrap().en_lettres("fr");
        assert_eq!(l[2].1, "rien de plus");
        assert!(l[3].1.contains("intelligence artificielle"));
    }

    #[test]
    fn les_clauses_suivent_le_signataire() {
        let n = |q, c| texte("fr", q, c).clauses.len();
        assert_eq!((n(Signataire::Seul, false), n(Signataire::Seul, true), n(Signataire::Ensemble, false)), (5, 6, 6));
        assert!(texte("fr", Signataire::Coauteur, false).clauses[0].contains("co-auteur"));
        assert_eq!(texte("wo", Signataire::Seul, false).langue, "fr");
        assert_eq!(texte("en", Signataire::Ensemble, true).clauses.len(), 7);
    }

    #[test]
    fn le_contenu_decide_du_format() {
        assert_eq!(reconnaitre(b"%PDF-1.7 ...").unwrap().forme, "pdf");
        assert_eq!(reconnaitre(b"PK\x03\x04......mimetypeapplication/epub+zip").unwrap().forme, "epub");
        assert_eq!(reconnaitre(b"PK\x03\x04......word/document.xml").unwrap().ext, "docx");
        assert!(reconnaitre(b"PK\x03\x04......xl/workbook.xml").is_none());
        assert!(reconnaitre(b"<html><script>").is_none());
        assert!(reconnaitre(b"MZ\x90").is_none());
        assert!(reconnaitre(b"").is_none());
    }

    #[test]
    fn noms_et_courriels() {
        assert!(nom_sur(&format!("{}.pdf", Uuid::new_v4())));
        assert!(!nom_sur("../../.env") && !nom_sur("a.pdf") && !nom_sur(&format!("{}.html", Uuid::new_v4())));
        assert_eq!(courriels(&["A@b.org ".into(), "a@B.org".into(), " ".into()], 5).unwrap(), ["a@b.org"]);
        assert!(courriels(&["pas un courriel".into()], 5).is_err());
        assert!(courriels(&["a@b".into()], 5).is_err());
    }
}
