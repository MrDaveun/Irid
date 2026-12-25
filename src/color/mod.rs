use image::{DynamicImage, Rgba};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Filter {
    BlackWhite,
    Tint { r: f32, g: f32, b: f32 },
}

pub fn apply(img: &DynamicImage, filter: Filter) -> DynamicImage {
    match filter {
        Filter::BlackWhite => pb(img),
        Filter::Tint { r, g, b } => tint(img, r, g, b),
    }
}

pub fn pb(img: &DynamicImage) -> DynamicImage {
    img.grayscale()
}

pub fn tint(img: &DynamicImage, r_scale: f32, g_scale: f32, b_scale: f32) -> DynamicImage {
    let mut out = img.to_rgba8();
    for pixel in out.pixels_mut() {
        let Rgba([r, g, b, a]) = *pixel;
        *pixel = Rgba([
            (r as f32 * r_scale).clamp(0.0, 255.0) as u8,
            (g as f32 * g_scale).clamp(0.0, 255.0) as u8,
            (b as f32 * b_scale).clamp(0.0, 255.0) as u8,
            a,
        ]);
    }
    DynamicImage::ImageRgba8(out)
}
