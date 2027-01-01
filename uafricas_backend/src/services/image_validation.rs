//! Validation des photos de contribution visiteur (galerie Afripulse).
//!
//! Défense en profondeur (research.md §D4) :
//!   • taille ≤ 2 Mo (2 097 152 octets)
//!   • format JPEG ou PNG exclusivement (magic bytes via `image::guess_format`)
//!   • dimensions ≤ 2048 × 2048 px
//!
//! La validation se fait EN MÉMOIRE, AVANT écriture disque, un fichier
//! invalide ne touche jamais `./uploads/`.

use image::GenericImageView;
use std::io::Cursor;

pub const TAILLE_MAX_OCTETS: usize = 2_097_152; // 2 Mo
pub const DIMENSION_MAX: u32 = 2048;

/// Taille maximale acceptée EN ENTRÉE avant normalisation (15 Mo).
pub const TAILLE_MAX_ENTREE: usize = 15 * 1024 * 1024;
/// Dimension cible après normalisation (le plus grand côté).
pub const DIMENSION_CIBLE: u32 = 2000;

/// Limite de taille des photos d'annonce du Marché Africain (3 Mo, spec).
pub const TAILLE_MAX_OCTETS_ANNONCE: usize = 3_145_728; // 3 Mo
/// Dimension maximale des photos d'annonce (pixels).
pub const DIMENSION_MAX_ANNONCE: u32 = 4096;

/// Dimensions et métadonnées validées d'une photo acceptée.
#[derive(Debug, Clone)]
pub struct DimensionsValides {
    pub format: FormatPhoto,
    pub taille_octets: usize,
    pub largeur: u32,
    pub hauteur: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatPhoto {
    Jpeg,
    Png,
    Webp,
}

impl FormatPhoto {
    pub fn as_str(&self) -> &'static str {
        match self {
            FormatPhoto::Jpeg => "jpeg",
            FormatPhoto::Png => "png",
            FormatPhoto::Webp => "webp",
        }
    }

    pub fn extension(&self) -> &'static str {
        match self {
            FormatPhoto::Jpeg => "jpg",
            FormatPhoto::Png => "png",
            FormatPhoto::Webp => "webp",
        }
    }

    /// Type MIME associé (pour persistance `annonce_media.type_mime`).
    pub fn type_mime(&self) -> &'static str {
        match self {
            FormatPhoto::Jpeg => "image/jpeg",
            FormatPhoto::Png => "image/png",
            FormatPhoto::Webp => "image/webp",
        }
    }
}

/// Cause de rejet d'une photo soumise.
#[derive(Debug, Clone)]
pub enum ErreurValidationPhoto {
    TailleTropGrande { taille_octets: usize, max_octets: usize },
    FormatNonAutorise { format_detecte: Option<String> },
    DimensionsTropGrandes { largeur: u32, hauteur: u32, max: u32 },
    DecodageImpossible,
    /// Un panorama équirectangulaire doit être deux fois plus large que haut.
    ProportionsPanorama { largeur: u32, hauteur: u32 },
}

impl ErreurValidationPhoto {
    pub fn message(&self) -> String {
        match self {
            Self::TailleTropGrande { taille_octets, max_octets } => format!(
                "Photo trop volumineuse : {} octets (max {}).",
                taille_octets, max_octets
            ),
            Self::FormatNonAutorise { format_detecte } => match format_detecte {
                Some(f) => format!("Format photo non autorisé : {} (JPEG ou PNG uniquement).", f),
                None => "Format photo non reconnu (JPEG ou PNG uniquement).".to_string(),
            },
            Self::DimensionsTropGrandes { largeur, hauteur, max } => format!(
                "Dimensions photo trop grandes : {}×{} (max {}×{}).",
                largeur, hauteur, max, max
            ),
            Self::DecodageImpossible => "Photo illisible ou corrompue.".to_string(),
            Self::ProportionsPanorama { largeur, hauteur } => format!(
                "Un panorama doit être deux fois plus large que haut (reçu {} × {}).",
                largeur, hauteur
            ),
        }
    }
}

/// Valide une photo de contribution : taille, format magic bytes, dimensions.
pub fn valider_photo_contribution(bytes: &[u8]) -> Result<DimensionsValides, ErreurValidationPhoto> {
    if bytes.len() > TAILLE_MAX_OCTETS {
        return Err(ErreurValidationPhoto::TailleTropGrande {
            taille_octets: bytes.len(),
            max_octets: TAILLE_MAX_OCTETS,
        });
    }

    let format_detecte = image::guess_format(bytes)
        .map_err(|_| ErreurValidationPhoto::FormatNonAutorise { format_detecte: None })?;

    let format = match format_detecte {
        image::ImageFormat::Jpeg => FormatPhoto::Jpeg,
        image::ImageFormat::Png => FormatPhoto::Png,
        autre => {
            return Err(ErreurValidationPhoto::FormatNonAutorise {
                format_detecte: Some(format!("{:?}", autre).to_lowercase()),
            });
        }
    };

    let image = image::load_from_memory(bytes)
        .map_err(|_| ErreurValidationPhoto::DecodageImpossible)?;

    let (largeur, hauteur) = image.dimensions();
    if largeur > DIMENSION_MAX || hauteur > DIMENSION_MAX {
        return Err(ErreurValidationPhoto::DimensionsTropGrandes {
            largeur,
            hauteur,
            max: DIMENSION_MAX,
        });
    }

    Ok(DimensionsValides {
        format,
        taille_octets: bytes.len(),
        largeur,
        hauteur,
    })
}

/// Valide une photo d'annonce du Marché Africain : taille ≤ 3 Mo, format
/// JPEG/PNG/WebP (magic bytes), dimensions ≤ 4096 px. Validation EN MÉMOIRE
/// avant écriture disque (défense en profondeur, comme les contributions).
pub fn valider_photo_annonce(bytes: &[u8]) -> Result<DimensionsValides, ErreurValidationPhoto> {
    if bytes.len() > TAILLE_MAX_OCTETS_ANNONCE {
        return Err(ErreurValidationPhoto::TailleTropGrande {
            taille_octets: bytes.len(),
            max_octets: TAILLE_MAX_OCTETS_ANNONCE,
        });
    }

    let format_detecte = image::guess_format(bytes)
        .map_err(|_| ErreurValidationPhoto::FormatNonAutorise { format_detecte: None })?;

    let format = match format_detecte {
        image::ImageFormat::Jpeg => FormatPhoto::Jpeg,
        image::ImageFormat::Png => FormatPhoto::Png,
        image::ImageFormat::WebP => FormatPhoto::Webp,
        autre => {
            return Err(ErreurValidationPhoto::FormatNonAutorise {
                format_detecte: Some(format!("{:?}", autre).to_lowercase()),
            });
        }
    };

    let image = image::load_from_memory(bytes)
        .map_err(|_| ErreurValidationPhoto::DecodageImpossible)?;

    let (largeur, hauteur) = image.dimensions();
    if largeur > DIMENSION_MAX_ANNONCE || hauteur > DIMENSION_MAX_ANNONCE {
        return Err(ErreurValidationPhoto::DimensionsTropGrandes {
            largeur,
            hauteur,
            max: DIMENSION_MAX_ANNONCE,
        });
    }

    Ok(DimensionsValides {
        format,
        taille_octets: bytes.len(),
        largeur,
        hauteur,
    })
}

/// Normalise une image fournie par l'usager (image illustrative, preuve photo) :
/// accepte JPEG/PNG/WebP, redimensionne si un côté dépasse `DIMENSION_CIBLE`, et
/// ré-encode pour borner le poids. Ne rejette jamais sur la taille/dimensions
/// (sauf entrée absurde > `TAILLE_MAX_ENTREE` ou fichier illisible).
/// Retourne (octets normalisés, format de sortie, largeur, hauteur).
pub fn normaliser_photo(
    bytes: &[u8],
) -> Result<(Vec<u8>, FormatPhoto, u32, u32), ErreurValidationPhoto> {
    if bytes.len() > TAILLE_MAX_ENTREE {
        return Err(ErreurValidationPhoto::TailleTropGrande {
            taille_octets: bytes.len(),
            max_octets: TAILLE_MAX_ENTREE,
        });
    }

    let format_detecte = image::guess_format(bytes)
        .map_err(|_| ErreurValidationPhoto::FormatNonAutorise { format_detecte: None })?;
    let format_entree = match format_detecte {
        image::ImageFormat::Jpeg => FormatPhoto::Jpeg,
        image::ImageFormat::Png => FormatPhoto::Png,
        image::ImageFormat::WebP => FormatPhoto::Webp,
        autre => {
            return Err(ErreurValidationPhoto::FormatNonAutorise {
                format_detecte: Some(format!("{:?}", autre).to_lowercase()),
            });
        }
    };

    let img =
        image::load_from_memory(bytes).map_err(|_| ErreurValidationPhoto::DecodageImpossible)?;
    let (largeur, hauteur) = img.dimensions();

    let doit_redim = largeur > DIMENSION_CIBLE || hauteur > DIMENSION_CIBLE;
    let doit_reencoder = doit_redim || bytes.len() > TAILLE_MAX_OCTETS;

    // Image déjà raisonnable : on conserve les octets d'origine.
    if !doit_reencoder {
        return Ok((bytes.to_vec(), format_entree, largeur, hauteur));
    }

    let img = if doit_redim {
        img.resize(
            DIMENSION_CIBLE,
            DIMENSION_CIBLE,
            image::imageops::FilterType::Lanczos3,
        )
    } else {
        img
    };
    let (nl, nh) = img.dimensions();

    let mut out = Vec::new();
    // PNG conservé (transparence) ; JPEG/WebP ré-encodés en JPEG.
    let format_sortie = match format_entree {
        FormatPhoto::Png => {
            img.write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png)
                .map_err(|_| ErreurValidationPhoto::DecodageImpossible)?;
            FormatPhoto::Png
        }
        _ => {
            // JPEG ne supporte pas l'alpha → conversion RGB explicite.
            image::DynamicImage::ImageRgb8(img.to_rgb8())
                .write_to(&mut Cursor::new(&mut out), image::ImageFormat::Jpeg)
                .map_err(|_| ErreurValidationPhoto::DecodageImpossible)?;
            FormatPhoto::Jpeg
        }
    };

    Ok((out, format_sortie, nl, nh))
}

/// Grand format et vignette d'une photo de bataille (feature 016, research R8).
///
/// Contrairement à `normaliser_photo`, qui garde les octets d'origine d'une
/// image déjà petite (et donc ses métadonnées), l'image est TOUJOURS décodée
/// puis réencodée en JPEG : aucune donnée EXIF ni coordonnée GPS ne survit.
/// Grand format : 1 600 px de côté au plus. Vignette : 480 px de large, pour
/// le fil (FR-027).
pub fn photo_et_vignette(bytes: &[u8]) -> Result<(Vec<u8>, Vec<u8>), ErreurValidationPhoto> {
    use image::codecs::jpeg::JpegEncoder;

    if bytes.len() > TAILLE_MAX_ENTREE {
        return Err(ErreurValidationPhoto::TailleTropGrande {
            taille_octets: bytes.len(),
            max_octets: TAILLE_MAX_ENTREE,
        });
    }
    match image::guess_format(bytes) {
        Ok(image::ImageFormat::Jpeg | image::ImageFormat::Png | image::ImageFormat::WebP) => {}
        Ok(autre) => {
            return Err(ErreurValidationPhoto::FormatNonAutorise {
                format_detecte: Some(format!("{:?}", autre).to_lowercase()),
            });
        }
        Err(_) => return Err(ErreurValidationPhoto::FormatNonAutorise { format_detecte: None }),
    }

    let img = image::load_from_memory(bytes).map_err(|_| ErreurValidationPhoto::DecodageImpossible)?;
    let rgb = image::DynamicImage::ImageRgb8(img.to_rgb8());

    let encoder = |image: &image::DynamicImage, qualite: u8| -> Result<Vec<u8>, ErreurValidationPhoto> {
        let mut out = Vec::new();
        JpegEncoder::new_with_quality(&mut Cursor::new(&mut out), qualite)
            .encode_image(image)
            .map_err(|_| ErreurValidationPhoto::DecodageImpossible)?;
        Ok(out)
    };

    let (l, h) = rgb.dimensions();
    let grand = if l > 1600 || h > 1600 {
        rgb.resize(1600, 1600, image::imageops::FilterType::Lanczos3)
    } else {
        rgb.clone()
    };
    let vignette = if l > 480 {
        rgb.resize(480, u32::MAX, image::imageops::FilterType::Triangle)
    } else {
        rgb
    };

    Ok((encoder(&grand, 82)?, encoder(&vignette, 72)?))
}

/// Photo ou couverture de profil (fil v2, étape 9). Recadrée dans le
/// navigateur, mais jamais crue sur parole : la signature doit être celle d'une
/// image JPEG, PNG ou WebP (un fichier renommé en .jpg est refusé), l'image est
/// décodée, ramenée exactement à `largeur` × `hauteur` (recadrage au centre si
/// les proportions diffèrent) et réencodée en JPEG, sans aucune métadonnée.
pub fn image_profil(bytes: &[u8], largeur: u32, hauteur: u32) -> Result<Vec<u8>, ErreurValidationPhoto> {
    use image::codecs::jpeg::JpegEncoder;

    if bytes.len() > TAILLE_MAX_ENTREE {
        return Err(ErreurValidationPhoto::TailleTropGrande { taille_octets: bytes.len(), max_octets: TAILLE_MAX_ENTREE });
    }
    match image::guess_format(bytes) {
        Ok(image::ImageFormat::Jpeg | image::ImageFormat::Png | image::ImageFormat::WebP) => {}
        Ok(autre) => {
            return Err(ErreurValidationPhoto::FormatNonAutorise { format_detecte: Some(format!("{:?}", autre).to_lowercase()) });
        }
        Err(_) => return Err(ErreurValidationPhoto::FormatNonAutorise { format_detecte: None }),
    }
    let img = image::load_from_memory(bytes).map_err(|_| ErreurValidationPhoto::DecodageImpossible)?;
    let (l, h) = img.dimensions();
    if l > 12_000 || h > 12_000 {
        return Err(ErreurValidationPhoto::DimensionsTropGrandes { largeur: l, hauteur: h, max: 12_000 });
    }
    let rgb = image::DynamicImage::ImageRgb8(img.to_rgb8())
        .resize_to_fill(largeur, hauteur, image::imageops::FilterType::Lanczos3);
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut Cursor::new(&mut out), 85)
        .encode_image(&rgb)
        .map_err(|_| ErreurValidationPhoto::DecodageImpossible)?;
    Ok(out)
}

/// Photo d'une personne de l'arbre. La signature du fichier décide, pas le nom ni
/// le type annoncés. L'image est TOUJOURS décodée, redressée selon son orientation
/// EXIF, ramenée à 1 600 px au plus et réencodée en JPEG : aucune métadonnée, donc
/// aucune position GPS, ne survit.
pub fn photo_personne(bytes: &[u8]) -> Result<Vec<u8>, ErreurValidationPhoto> {
    use image::ImageDecoder;
    use image::codecs::jpeg::JpegEncoder;

    if bytes.len() > TAILLE_MAX_ENTREE {
        return Err(ErreurValidationPhoto::TailleTropGrande { taille_octets: bytes.len(), max_octets: TAILLE_MAX_ENTREE });
    }
    let format = match image::guess_format(bytes) {
        Ok(f @ (image::ImageFormat::Jpeg | image::ImageFormat::Png | image::ImageFormat::WebP)) => f,
        Ok(autre) => {
            return Err(ErreurValidationPhoto::FormatNonAutorise { format_detecte: Some(format!("{:?}", autre).to_lowercase()) });
        }
        Err(_) => return Err(ErreurValidationPhoto::FormatNonAutorise { format_detecte: None }),
    };
    let illisible = |_| ErreurValidationPhoto::DecodageImpossible;
    let mut decodeur = image::ImageReader::with_format(Cursor::new(bytes), format).into_decoder().map_err(illisible)?;
    let (l, h) = decodeur.dimensions();
    if l > 12_000 || h > 12_000 {
        return Err(ErreurValidationPhoto::DimensionsTropGrandes { largeur: l, hauteur: h, max: 12_000 });
    }
    let orientation = decodeur.orientation().unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut img = image::DynamicImage::from_decoder(decodeur).map_err(illisible)?;
    img.apply_orientation(orientation);
    if img.width() > 1_600 || img.height() > 1_600 {
        img = img.resize(1_600, 1_600, image::imageops::FilterType::Lanczos3);
    }
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut Cursor::new(&mut out), 85)
        .encode_image(&image::DynamicImage::ImageRgb8(img.to_rgb8()))
        .map_err(illisible)?;
    Ok(out)
}

/// Photo de la personne cherchée (Afroconnect) : ramenée à une vingtaine de
/// points de large puis agrandie. Le visage n'est plus dans le fichier : aucun
/// réglage du navigateur ne peut le rendre net.
pub fn photo_floutee(bytes: &[u8]) -> Result<Vec<u8>, ErreurValidationPhoto> {
    use image::codecs::jpeg::JpegEncoder;
    use image::imageops::FilterType;

    let net = image_profil(bytes, 600, 680)?;
    let img = image::load_from_memory(&net).map_err(|_| ErreurValidationPhoto::DecodageImpossible)?;
    let flou = img.resize_exact(15, 17, FilterType::Triangle).resize_exact(600, 680, FilterType::CatmullRom);
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut Cursor::new(&mut out), 80)
        .encode_image(&image::DynamicImage::ImageRgb8(flou.to_rgb8()))
        .map_err(|_| ErreurValidationPhoto::DecodageImpossible)?;
    Ok(out)
}

#[cfg(test)]
mod tests_profil {
    use super::*;

    #[test]
    fn image_piegee_refusee() {
        // Un texte renommé en .jpg : la signature n'est pas celle d'une image.
        assert!(matches!(image_profil(b"<?php echo 'piege'; ?>", 320, 320), Err(ErreurValidationPhoto::FormatNonAutorise { .. })));
        // Une en-tête JPEG suivie de n'importe quoi : indécodable.
        let mut faux = vec![0xFF, 0xD8, 0xFF, 0xE0];
        faux.extend_from_slice(&[0u8; 64]);
        assert!(image_profil(&faux, 320, 320).is_err());
    }

    #[test]
    fn image_ramenee_au_format() {
        let img = image::DynamicImage::new_rgb8(1200, 500);
        let mut png = Vec::new();
        img.write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        let sortie = image_profil(&png, 960, 320).unwrap();
        let relue = image::load_from_memory(&sortie).unwrap();
        assert_eq!(relue.dimensions(), (960, 320));
        assert_eq!(image::guess_format(&sortie).unwrap(), image::ImageFormat::Jpeg);
    }
}

/// Entrée maximale d'un média de visite guidée (feature 023, research R6) :
/// un panorama d'origine dépasse souvent les 15 Mo d'une photo ordinaire.
pub const TAILLE_MAX_MEDIA_VISITE: usize = 30 * 1024 * 1024;

/// Un média de visite prêt à servir : grand format, vignette, dimensions servies.
pub struct MediaVisite {
    pub grand: Vec<u8>,
    pub vignette: Vec<u8>,
    pub largeur: u32,
    pub hauteur: u32,
}

/// Panorama équirectangulaire d'un arrêt de visite (feature 023, research R6).
///
/// Comme [`photo_et_vignette`], l'image est TOUJOURS décodée puis réencodée en
/// JPEG : aucune donnée EXIF ni coordonnée GPS ne survit. Rapport 2 pour 1 à
/// ± 2 % exigé, largeur ramenée à 4 096 px au plus (au-delà, le poids pénalise
/// le mobile en 3G sans gain visible), vignette de 480 px.
pub fn panorama_et_vignette(bytes: &[u8]) -> Result<MediaVisite, ErreurValidationPhoto> {
    reencoder_media_visite(bytes, true)
}

/// Photo d'un arrêt de visite : 1 600 px de côté au plus, réencodée, vignette.
pub fn photo_visite_et_vignette(bytes: &[u8]) -> Result<MediaVisite, ErreurValidationPhoto> {
    reencoder_media_visite(bytes, false)
}

fn reencoder_media_visite(bytes: &[u8], panorama: bool) -> Result<MediaVisite, ErreurValidationPhoto> {
    use image::codecs::jpeg::JpegEncoder;

    if bytes.len() > TAILLE_MAX_MEDIA_VISITE {
        return Err(ErreurValidationPhoto::TailleTropGrande {
            taille_octets: bytes.len(),
            max_octets: TAILLE_MAX_MEDIA_VISITE,
        });
    }
    match image::guess_format(bytes) {
        Ok(image::ImageFormat::Jpeg | image::ImageFormat::Png | image::ImageFormat::WebP) => {}
        Ok(autre) => {
            return Err(ErreurValidationPhoto::FormatNonAutorise {
                format_detecte: Some(format!("{:?}", autre).to_lowercase()),
            });
        }
        Err(_) => return Err(ErreurValidationPhoto::FormatNonAutorise { format_detecte: None }),
    }

    let img = image::load_from_memory(bytes).map_err(|_| ErreurValidationPhoto::DecodageImpossible)?;
    let (l, h) = img.dimensions();
    if panorama && (l as i64 - 2 * h as i64).unsigned_abs() > (l as u64) / 50 {
        return Err(ErreurValidationPhoto::ProportionsPanorama { largeur: l, hauteur: h });
    }
    let rgb = image::DynamicImage::ImageRgb8(img.to_rgb8());

    let grand = if panorama {
        if l > 4096 { rgb.resize(4096, u32::MAX, image::imageops::FilterType::Lanczos3) } else { rgb.clone() }
    } else if l > 1600 || h > 1600 {
        rgb.resize(1600, 1600, image::imageops::FilterType::Lanczos3)
    } else {
        rgb.clone()
    };
    let vignette = if l > 480 {
        rgb.resize(480, u32::MAX, image::imageops::FilterType::Triangle)
    } else {
        rgb
    };

    let encoder = |image: &image::DynamicImage, qualite: u8| -> Result<Vec<u8>, ErreurValidationPhoto> {
        let mut out = Vec::new();
        JpegEncoder::new_with_quality(&mut Cursor::new(&mut out), qualite)
            .encode_image(image)
            .map_err(|_| ErreurValidationPhoto::DecodageImpossible)?;
        Ok(out)
    };
    let (largeur, hauteur) = grand.dimensions();
    Ok(MediaVisite {
        grand: encoder(&grand, if panorama { 85 } else { 82 })?,
        vignette: encoder(&vignette, 72)?,
        largeur,
        hauteur,
    })
}

// ─── Contes du terroir (feature 027, research R6) ───────────────────────────

/// Entrée maximale d'une couche de décor, d'une silhouette ou d'une couverture.
pub const TAILLE_MAX_MEDIA_CONTE: usize = 15 * 1024 * 1024;

/// Un média de conte prêt à servir.
pub struct MediaConte {
    pub octets: Vec<u8>,
    /// `jpg` ou `webp`.
    pub extension: &'static str,
    pub largeur: u32,
    pub hauteur: u32,
}

fn decoder_media_conte(bytes: &[u8]) -> Result<image::DynamicImage, ErreurValidationPhoto> {
    if bytes.len() > TAILLE_MAX_MEDIA_CONTE {
        return Err(ErreurValidationPhoto::TailleTropGrande {
            taille_octets: bytes.len(),
            max_octets: TAILLE_MAX_MEDIA_CONTE,
        });
    }
    // Un SVG peut porter du script : il n'est pas une image reconnue ici, donc refusé.
    match image::guess_format(bytes) {
        Ok(image::ImageFormat::Jpeg | image::ImageFormat::Png | image::ImageFormat::WebP) => {}
        Ok(autre) => {
            return Err(ErreurValidationPhoto::FormatNonAutorise {
                format_detecte: Some(format!("{:?}", autre).to_lowercase()),
            });
        }
        Err(_) => return Err(ErreurValidationPhoto::FormatNonAutorise { format_detecte: None }),
    }
    image::load_from_memory(bytes).map_err(|_| ErreurValidationPhoto::DecodageImpossible)
}

/// Fond d'une scène : opaque, JPEG qualité 80, 2 400 px de large au plus.
/// Toujours réencodé : aucune métadonnée ne survit.
pub fn fond_conte(bytes: &[u8]) -> Result<MediaConte, ErreurValidationPhoto> {
    use image::codecs::jpeg::JpegEncoder;
    let img = decoder_media_conte(bytes)?;
    let (l, _) = img.dimensions();
    let rgb = image::DynamicImage::ImageRgb8(img.to_rgb8());
    let grand = if l > 2400 { rgb.resize(2400, u32::MAX, image::imageops::FilterType::Lanczos3) } else { rgb };
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut Cursor::new(&mut out), 80)
        .encode_image(&grand)
        .map_err(|_| ErreurValidationPhoto::DecodageImpossible)?;
    let (largeur, hauteur) = grand.dimensions();
    Ok(MediaConte { octets: out, extension: "jpg", largeur, hauteur })
}

fn webp_sans_perte(img: image::DynamicImage) -> Result<MediaConte, ErreurValidationPhoto> {
    use image::codecs::webp::WebPEncoder;
    let rgba = img.to_rgba8();
    let (largeur, hauteur) = rgba.dimensions();
    let mut out = Vec::new();
    WebPEncoder::new_lossless(&mut out)
        .encode(rgba.as_raw(), largeur, hauteur, image::ExtendedColorType::Rgba8)
        .map_err(|_| ErreurValidationPhoto::DecodageImpossible)?;
    Ok(MediaConte { octets: out, extension: "webp", largeur, hauteur })
}

/// Plan médian ou avant-plan : transparence gardée, WebP SANS PERTE (les
/// aplats du théâtre d'ombres s'y compressent très bien), 2 400 px de large au plus.
pub fn couche_conte(bytes: &[u8]) -> Result<MediaConte, ErreurValidationPhoto> {
    let img = decoder_media_conte(bytes)?;
    let (l, _) = img.dimensions();
    let img = if l > 2400 { img.resize(2400, u32::MAX, image::imageops::FilterType::Lanczos3) } else { img };
    webp_sans_perte(img)
}

/// Silhouette d'un personnage : transparence gardée, WebP sans perte,
/// 600 px de haut au plus.
pub fn silhouette_conte(bytes: &[u8]) -> Result<MediaConte, ErreurValidationPhoto> {
    let img = decoder_media_conte(bytes)?;
    let (_, h) = img.dimensions();
    let img = if h > 600 { img.resize(u32::MAX, 600, image::imageops::FilterType::Lanczos3) } else { img };
    webp_sans_perte(img)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejette_buffer_trop_grand() {
        let gros = vec![0u8; TAILLE_MAX_OCTETS + 1];
        assert!(matches!(
            valider_photo_contribution(&gros),
            Err(ErreurValidationPhoto::TailleTropGrande { .. })
        ));
    }

    #[test]
    fn rejette_format_inconnu() {
        assert!(matches!(
            valider_photo_contribution(b"pas une image"),
            Err(ErreurValidationPhoto::FormatNonAutorise { .. })
        ));
    }
}
