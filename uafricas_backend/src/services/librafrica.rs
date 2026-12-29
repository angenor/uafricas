//! Recherche de Librafrica : pertinence, mots voisins, une faute de frappe
//! permise. Fonctions pures, sur les seuls titres en ligne.

use unicode_normalization::UnicodeNormalization;

/// Mots voisins : « ordures » trouve « déchets ». À enrichir.
const VOISINS: &[&[&str]] = &[
    &["pluie", "inondation", "inonde", "ravin", "erosion", "assainissement", "canal", "egout"],
    &["dechet", "ordure", "poubelle", "salete"],
    &["ecole", "eleve", "lecture", "classe", "enseignement", "education"],
    &["terre", "foncier", "sol", "champ"],
    &["bus", "transport", "route", "mobilite", "voie"],
    &["sante", "hopital", "soin", "malade", "enfant"],
    &["mairie", "commune", "decentralisation", "gouvernance", "elu"],
    &["eau", "puits", "nappe", "sel", "forage"],
    &["migration", "partir", "exil", "depart"],
    &["marche", "commerce", "vendeuse", "revendeuse", "credit", "banque"],
    &["roman", "livre", "conte", "histoire", "litterature"],
    &["arbre", "foret", "agriculture", "mil", "zai", "compost"],
    &["ville", "quartier", "urbain", "urbanisme", "logement"],
];

/// Petits mots sans intérêt pour la recherche.
const IGNORES: &[&str] = &[
    "les", "des", "une", "dans", "sur", "pour", "avec", "par", "que", "qui", "est", "aux", "ses", "son",
    "leur", "mon", "mes", "nos", "vos", "cette", "ces", "comment", "pourquoi", "quand", "quel", "quelle",
    "quels", "quelles", "plus", "moins", "tout", "tous", "pas", "sans", "entre", "chez", "faire",
];

const TERMINAISONS: &[&str] = &[
    "ations", "ation", "ements", "ement", "euses", "euse", "eurs", "eur", "es", "s", "x", "e",
];

/// Minuscules, sans accents, apostrophes en espaces.
pub fn plat(texte: &str) -> String {
    texte
        .nfd()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .flat_map(char::to_lowercase)
        .collect::<String>()
        .replace('œ', "oe")
        .replace(['’', '\''], " ")
        .trim()
        .to_string()
}

fn mots(texte: &str) -> Vec<String> {
    plat(texte)
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|m| !m.is_empty())
        .map(String::from)
        .collect()
}

/// Les mots utiles d'une recherche.
pub fn termes(recherche: &str) -> Vec<String> {
    mots(recherche)
        .into_iter()
        .filter(|m| (m.len() > 2 || m.bytes().all(|b| b.is_ascii_digit()) || m == "ht") && !IGNORES.contains(&m.as_str()))
        .take(12)
        .collect()
}

pub fn racine(mot: &str) -> &str {
    TERMINAISONS.iter().find_map(|t| mot.strip_suffix(t)).unwrap_or(mot)
}

/// Combien de mots utiles de la question se retrouvent dans ce texte. Une
/// question est une phrase : on ne peut pas exiger tous ses mots, comme
/// `chercher` le fait pour une recherche.
pub fn mots_communs(question: &str, texte: &str) -> usize {
    let la = mots(texte);
    termes(question)
        .iter()
        .filter(|t| t.len() > 3)
        .map(|t| racine(t).to_string())
        .filter(|r| r.len() > 3)
        .collect::<std::collections::HashSet<_>>()
        .iter()
        .filter(|r| la.iter().any(|m| m.starts_with(r.as_str())))
        .count()
}

/// Un titre répond à une question s'il est du MÊME pays et du MÊME domaine.
/// « Autre » n'est pas un domaine commun : il faut alors un mot commun.
pub fn repond(pays: &str, domaine: &str, territoires: &[String], domaine_titre: Option<&str>, communs: usize) -> bool {
    territoires.iter().any(|t| t == pays) && domaine_titre == Some(domaine) && (domaine != "autre" || communs > 0)
}

/// Une lettre en trop, en moins, changée, ou deux lettres voisines inversées.
fn presque(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() == b.len() && a.len() > 4 {
        let d: Vec<usize> = (0..a.len()).filter(|&i| a[i] != b[i]).collect();
        if let [i, j] = d[..]
            && j == i + 1
            && a[i] == b[j]
            && a[j] == b[i]
        {
            return true;
        }
    }
    if a.len().abs_diff(b.len()) > 1 || a.len() < 5 {
        return false;
    }
    let (mut i, mut j, mut fautes) = (0, 0, 0);
    while i < a.len() && j < b.len() {
        if a[i] != b[j] {
            fautes += 1;
            if fautes > 1 {
                return false;
            }
            if a.len() > b.len() {
                i += 1;
                continue;
            }
            if b.len() > a.len() {
                j += 1;
                continue;
            }
        }
        i += 1;
        j += 1;
    }
    fautes + (a.len() - i) + (b.len() - j) <= 1
}

/// Un champ où chercher : son texte, son poids, et le nom montré au lecteur
/// (« Trouvé dans : titre »).
pub struct Champ<'a> {
    pub texte: String,
    pub poids: f32,
    pub nom: &'a str,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Trouvaille {
    pub note: f32,
    pub ou: Vec<String>,
    /// Trouvé par un mot voisin seulement.
    pub voisin: bool,
}

/// Une cote tapée, même incomplète (« SN 352 », « bj363ben2019 »).
fn est_cote(serre: &str) -> bool {
    let o = serre.as_bytes();
    o.len() > 2 && o[0].is_ascii_lowercase() && o[1].is_ascii_lowercase() && o[2].is_ascii_digit()
}

fn serrer(texte: &str) -> String {
    plat(texte).chars().filter(char::is_ascii_alphanumeric).collect()
}

/// `None` : ce titre ne répond pas. Tous les mots doivent être trouvés.
pub fn chercher(recherche: &str, cote: Option<&str>, titres: &[&str], champs: &[Champ]) -> Option<Trouvaille> {
    let termes = termes(recherche);
    if termes.is_empty() {
        return None;
    }
    let serre = serrer(recherche);
    if est_cote(&serre) {
        let c = serrer(cote.unwrap_or_default());
        return c.starts_with(&serre).then(|| Trouvaille {
            note: if c == serre { 999.0 } else { 900.0 },
            ou: vec!["cote".into()],
            voisin: false,
        });
    }

    let champs: Vec<(Vec<String>, f32, &str)> = champs.iter().map(|c| (mots(&c.texte), c.poids, c.nom)).collect();
    let (mut note, mut ou, mut voisin) = (0.0_f32, Vec::<String>::new(), false);
    for t in &termes {
        let r = racine(t);
        let mut meilleur = 0.0_f32;
        for (liste, poids, nom) in &champs {
            for m in liste {
                let s = if m == t {
                    1.0
                } else if t.len() > 2 && m.starts_with(t.as_str()) {
                    0.95
                } else if r.len() > 2 && m.starts_with(r) {
                    0.6
                } else if presque(t, m) {
                    0.5
                } else {
                    continue;
                };
                if !ou.iter().any(|o| o == nom) {
                    ou.push(nom.to_string());
                }
                meilleur = meilleur.max(s * poids);
            }
        }
        if meilleur == 0.0
            && let Some(groupe) = VOISINS
                .iter()
                .find(|g| g.iter().any(|v| v == t || (r.len() > 2 && v.starts_with(r))))
        {
            for v in groupe.iter().map(|v| racine(v)).filter(|v| v.len() > 2) {
                for (liste, poids, _) in &champs {
                    if liste.iter().any(|m| m.starts_with(v)) {
                        meilleur = meilleur.max(0.2 * poids);
                        voisin = true;
                    }
                }
            }
        }
        if meilleur == 0.0 {
            return None;
        }
        note += meilleur;
    }
    let debut = plat(recherche);
    if titres.iter().any(|t| plat(t).starts_with(&debut)) {
        note += 8.0;
    }
    Some(Trouvaille { note, ou, voisin })
}

/// La phrase où le mot apparaît ; à défaut, la première.
pub fn passage(recherche: &str, textes: &[&str]) -> Option<String> {
    let termes = termes(recherche);
    let racines: Vec<&str> = termes.iter().map(|t| racine(t)).filter(|r| r.len() > 2).collect();
    let mut phrases = Vec::new();
    for texte in textes {
        let mut debut = 0;
        for (i, c) in texte.char_indices() {
            let fin = i + c.len_utf8();
            if matches!(c, '.' | '!' | '?') && texte[fin..].starts_with(char::is_whitespace) {
                phrases.push(texte[debut..fin].trim());
                debut = fin;
            }
        }
        phrases.push(texte[debut..].trim());
    }
    phrases.retain(|p| !p.is_empty());
    phrases
        .iter()
        .find(|p| mots(p).iter().any(|m| racines.iter().any(|r| m.starts_with(r))))
        .or(phrases.first())
        .map(|p| p.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dans(recherche: &str) -> Option<Trouvaille> {
        chercher(recherche, Some("CM 711 NGA 2015"), &["La seconde vie des déchets"], &[
            Champ { texte: "La seconde vie des déchets".into(), poids: 6.0, nom: "titre" },
            Champ { texte: "Yaoundé Cameroun".into(), poids: 5.0, nom: "lieu" },
            Champ { texte: "Des groupes ramassent dans les ruelles. Les familles paient.".into(), poids: 2.0, nom: "resume" },
        ])
    }

    #[test]
    fn meme_pays_et_meme_domaine() {
        let ici = ["SN".to_string(), "ML".to_string()];
        assert!(repond("ML", "eau", &ici, Some("eau"), 0));
        assert!(!repond("TG", "eau", &ici, Some("eau"), 5));
        assert!(!repond("SN", "eau", &ici, Some("ville"), 5));
        assert!(!repond("SN", "autre", &ici, Some("autre"), 0));
        assert!(repond("SN", "autre", &ici, Some("autre"), 1));
        assert!(!repond("SN", "eau", &ici, None, 5));
    }

    #[test]
    fn mots_communs_d_une_question() {
        assert_eq!(mots_communs("Pourquoi l’eau de nos puits devient-elle salée ?", "Les puits du Saloum"), 1);
        assert_eq!(mots_communs("Pourquoi les nos des ?", "Pourquoi les nos des"), 0);
        assert_eq!(mots_communs("déchets, déchet", "La seconde vie des déchets"), 1);
    }

    #[test]
    fn accents_fautes_et_mots_voisins() {
        assert_eq!(dans("DECHETS").unwrap().ou, ["titre"]);
        assert!(dans("décehts").is_some(), "lettres inversées");
        assert!(dans("yaunde").is_some(), "une lettre oubliée");
        let v = dans("ordures").unwrap();
        assert!(v.voisin && v.note < dans("familles").unwrap().note);
        assert!(dans("déchets Dakar").is_none(), "tous les mots comptent");
        assert!(dans("les des").is_none());
    }

    #[test]
    fn la_cote_et_le_debut_du_titre_passent_devant() {
        assert_eq!(dans("cm-711-nga-2015").unwrap().note, 999.0);
        assert_eq!(dans("CM 711").unwrap().note, 900.0);
        assert!(dans("SN 711").is_none());
        assert!(dans("la seconde vie").unwrap().note > dans("vie seconde").unwrap().note);
    }

    #[test]
    fn le_passage_est_la_phrase_trouvee() {
        let t = ["Des groupes ramassent dans les ruelles. Les familles paient."];
        assert_eq!(passage("famille", &t).unwrap(), "Les familles paient.");
        assert_eq!(passage("Dakar", &t).unwrap(), "Des groupes ramassent dans les ruelles.");
        assert_eq!(passage("famille", &[]), None);
    }
}
