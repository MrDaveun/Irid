use image::imageops::FilterType;
use image::DynamicImage;

const DEFAULT_COLS: u32 = 100;
const CHAR_ASPECT: f32 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResizeQuality {
    Low,
    Medium,
    High,
    UltraHigh,
}

impl From<ResizeQuality> for FilterType {
    fn from(q: ResizeQuality) -> Self {
        match q {
            ResizeQuality::Low => FilterType::Nearest,
            ResizeQuality::Medium => FilterType::Triangle,
            ResizeQuality::High => FilterType::CatmullRom,
            ResizeQuality::UltraHigh => FilterType::Lanczos3,
        }
    }
}

pub fn resize(img: &DynamicImage, x: u32, y: u32, quality: ResizeQuality) -> DynamicImage {
    img.resize_exact(x, y, quality.into())
}

pub fn resize_default(img: &DynamicImage) -> DynamicImage {
    let (w, h) = (img.width(), img.height());
    let cols = DEFAULT_COLS.min(w);
    let rows = ((cols as f32) * (h as f32 / w as f32) * CHAR_ASPECT)
        .round()
        .max(1.0) as u32;
    resize(img, cols, rows, ResizeQuality::Medium)
}
