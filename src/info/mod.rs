use exif::{Exif, In, Reader, Tag};
use image::ImageReader;
use std::fs::{self, File};
use std::io::{self, BufReader};
use std::path::Path;

/// Which piece of data. The on-screen name belongs to the UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    File,
    Size,
    Format,
    Resolution,
    Camera,
    Lens,
    DateTaken,
    Aperture,
    Exposure,
    Iso,
    FocalLength,
}

const EXIF_TAGS: [(Tag, Field); 7] = [
    (Tag::Model, Field::Camera),
    (Tag::LensModel, Field::Lens),
    (Tag::DateTimeOriginal, Field::DateTaken),
    (Tag::FNumber, Field::Aperture),
    (Tag::ExposureTime, Field::Exposure),
    (Tag::PhotographicSensitivity, Field::Iso),
    (Tag::FocalLength, Field::FocalLength),
];

#[derive(Debug, Default)]
pub struct ImageInfo {
    pub fields: Vec<(Field, String)>,
}

impl ImageInfo {
    /// Fails if the file cannot be read. Missing data is simply left out.
    pub fn load(path: &Path) -> io::Result<Self> {
        let meta = fs::metadata(path)?;
        let exif = read_exif(path);
        let mut fields = Vec::new();

        if let Some(name) = path.file_name() {
            fields.push((Field::File, name.to_string_lossy().into_owned()));
        }

        fields.push((Field::Size, format_size(meta.len())));

        // reads the header only, without decoding the image
        let reader = ImageReader::open(path).and_then(ImageReader::with_guessed_format)?;
        if let Some(format) = reader.format() {
            fields.push((Field::Format, format!("{format:?}")));
        }

        if let Ok((mut w, mut h)) = reader.into_dimensions() {
            if exif.as_ref().is_some_and(is_sideways) {
                std::mem::swap(&mut w, &mut h);
            }
            fields.push((Field::Resolution, format!("{w} x {h} px")));
        }

        if let Some(exif) = &exif {
            for (tag, field) in EXIF_TAGS {
                if let Some(found) = exif.get_field(tag, In::PRIMARY) {
                    let value = found.display_value().with_unit(exif).to_string();
                    let value = value.trim_matches('"').trim();
                    if !value.is_empty() {
                        fields.push((field, value.to_string()));
                    }
                }
            }
        }

        Ok(Self { fields })
    }
}

fn read_exif(path: &Path) -> Option<Exif> {
    let mut buf = BufReader::new(File::open(path).ok()?);
    Reader::new().read_from_container(&mut buf).ok()
}

/// Orientations 5 to 8 rotate the photo by 90°, so width and height swap.
fn is_sideways(exif: &Exif) -> bool {
    exif.get_field(Tag::Orientation, In::PRIMARY)
        .and_then(|f| f.value.get_uint(0))
        .is_some_and(|o| (5..=8).contains(&o))
}

fn format_size(bytes: u64) -> String {
    let kb = bytes as f64 / 1024.0;
    if kb >= 1024.0 {
        format!("{:.2} MB", kb / 1024.0)
    } else {
        format!("{kb:.1} KB")
    }
}
