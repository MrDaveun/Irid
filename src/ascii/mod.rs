use image::DynamicImage;

const RAMP: &[u8] = b".:-=+*#%@";

pub fn to_ascii(img: &DynamicImage) -> Vec<String> {
    let gray = img.to_luma8();
    let (w, h) = gray.dimensions();
    (0..h)
        .map(|y| {
            (0..w)
                .map(|x| {
                    let luma = gray.get_pixel(x, y)[0] as usize;
                    RAMP[luma * (RAMP.len() - 1) / 255] as char
                })
                .collect()
        })
        .collect()
}
