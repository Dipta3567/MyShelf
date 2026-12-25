//! Fingerprints of text and covers.
//!
//! Text: every group of 8 words gets a hash, and only a small, fixed part of all hashes
//! is kept (those that divide evenly). The same sentence always gives the same hash, so
//! two copies of a novel share many of them, even when one copy has fewer chapters.

use crate::names::fold;
use image::GenericImageView;

const GROUP: usize = 8;
const MAX_MARKS: usize = 128;

fn hash(bytes: &[u8], seed: u64) -> u64 {
    // FNV-1a, followed by mixing. Not for security, only for comparing.
    let mut h = 0xcbf2_9ce4_8422_2325 ^ seed;
    for b in bytes { h = (h ^ *b as u64).wrapping_mul(0x100_0000_01b3) }
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^ (h >> 33)
}

#[derive(Default)]
pub struct TextMarks { kept: Vec<u64> }

impl TextMarks {
    /// Adds the text of one chapter and returns the chapter's own mark.
    pub fn add(&mut self, text: &str) -> i64 {
        let folded = fold(text);
        let words: Vec<u64> = folded.split(' ').filter(|w| !w.is_empty()).map(|w| hash(w.as_bytes(), 0)).collect();
        if words.is_empty() { return 0 }
        let mut smallest = u64::MAX;
        for group in words.windows(GROUP.min(words.len())) {
            let mut h = 0u64;
            for w in group { h = (h.rotate_left(7) ^ w).wrapping_mul(0x9e37_79b9_7f4a_7c15) }
            h ^= h >> 31;
            smallest = smallest.min(h);
            if h % 64 == 0 { self.kept.push(h) }
        }
        if self.kept.len() > 200_000 { self.reduce() }
        (smallest >> 1).max(1) as i64
    }

    fn reduce(&mut self) {
        self.kept.sort_unstable();
        self.kept.dedup();
        self.kept.truncate(MAX_MARKS);
    }

    /// The smallest marks, sorted. "Smallest" is what makes two books comparable.
    pub fn finish(mut self) -> Vec<i64> {
        self.reduce();
        self.kept.iter().map(|h| (h >> 1) as i64).collect()
    }
}

/// 0.0 to 1.0: how much of the shorter text is also in the other one.
pub fn shared_text(a: &[i64], b: &[i64]) -> f64 {
    if a.len() < 6 || b.len() < 6 { return 0.0 }
    // A full list was cut at its largest value. Above that value it says nothing.
    let limit = |v: &[i64]| if v.len() >= MAX_MARKS { v[v.len() - 1] } else { i64::MAX };
    let top = limit(a).min(limit(b));
    let (a, b): (Vec<i64>, Vec<i64>) = (a.iter().copied().filter(|x| *x <= top).collect(), b.iter().copied().filter(|x| *x <= top).collect());
    let smaller = a.len().min(b.len());
    if smaller < 6 { return 0.0 }
    let common = a.iter().filter(|x| b.binary_search(x).is_ok()).count();
    common as f64 / smaller as f64
}

const TILES: u32 = 4;

/// Prepares a cover: a small JPEG for the screen and a fingerprint for comparing.
/// The fingerprint is None for blank or nearly blank covers.
pub fn read_cover(bytes: &[u8]) -> Option<(Vec<u8>, Option<Vec<u8>>)> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(12_000);
    limits.max_image_height = Some(12_000);
    limits.max_alloc = Some(256 * 1024 * 1024);
    reader.limits(limits);
    let picture = reader.decode().ok()?;
    if picture.width() < 16 || picture.height() < 16 { return None }
    let small = if picture.width().max(picture.height()) > 480 { picture.thumbnail(480, 480) } else { picture };
    let rgb = small.to_rgb8();
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 82).encode_image(&rgb).ok()?;
    Some((jpeg, cover_mark(&small)))
}

fn cover_mark(picture: &image::DynamicImage) -> Option<Vec<u8>> {
    let gray = picture.resize_exact(9, 8, image::imageops::FilterType::Triangle).to_luma8();
    let values: Vec<f64> = gray.pixels().map(|p| p.0[0] as f64).collect();
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    let spread = (values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / values.len() as f64).sqrt();
    let tiles = picture.resize_exact(TILES, TILES, image::imageops::FilterType::Triangle);
    let mut bits = 0u64;
    for y in 0..8 {
        for x in 0..8 { bits = bits << 1 | (gray.get_pixel(x, y).0[0] > gray.get_pixel(x + 1, y).0[0]) as u64 }
    }
    let colours: Vec<u8> = tiles.pixels().flat_map(|(_, _, p)| [p.0[0], p.0[1], p.0[2]]).collect();
    let colour_spread = colours.chunks(3).map(|c| c.iter().zip(&colours[..3]).map(|(a, b)| a.abs_diff(*b) as u32).sum::<u32>()).max().unwrap_or(0);
    if spread < 4.0 && colour_spread < 24 { return None }
    Some(bits.to_be_bytes().into_iter().chain(colours).collect())
}

/// 0.0 to 1.0: shapes and colours must both match.
pub fn cover_similarity(a: &[u8], b: &[u8]) -> f64 {
    if a.len() != b.len() || a.len() <= 8 { return 0.0 }
    let bits = |v: &[u8]| u64::from_be_bytes(v[..8].try_into().unwrap_or_default());
    let shape = 1.0 - (bits(a) ^ bits(b)).count_ones() as f64 / 64.0;
    let distance: f64 = a[8..].iter().zip(&b[8..]).map(|(x, y)| x.abs_diff(*y) as f64).sum::<f64>() / (a.len() - 8) as f64;
    shape.min((1.0 - distance / 90.0).max(0.0))
}

/// Saves the cover in two sizes: `name.jpg` (large side 480) and `name-s.jpg` (200).
pub fn save_cover(jpeg: &[u8], target: &std::path::Path) -> Result<(), String> {
    let picture = image::load_from_memory(jpeg).map_err(|e| e.to_string())?;
    let mut small = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut small, 80).encode_image(&picture.thumbnail(200, 200).to_rgb8()).map_err(|e| e.to_string())?;
    std::fs::write(target.with_extension("jpg"), jpeg).map_err(|e| e.to_string())?;
    let name = target.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    std::fs::write(target.with_file_name(format!("{name}-s.jpg")), small).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(from: u32, to: u32, seed: u32) -> String {
        (from..to).map(|i| format!("w{} ", hash(&(i * 31 + seed).to_le_bytes(), 1) % 5000)).collect()
    }

    #[test]
    fn a_shorter_copy_shares_its_text_and_another_book_does_not() {
        let marks = |t: &str| { let mut m = TextMarks::default(); m.add(t); m.finish() };
        let (long, short, other) = (marks(&text(0, 60_000, 0)), marks(&text(0, 20_000, 0)), marks(&text(0, 60_000, 7)));
        assert!(shared_text(&long, &short) > 0.9, "{}", shared_text(&long, &short));
        assert!(shared_text(&long, &other) < 0.05);
    }

    #[test]
    fn covers() {
        let make = |f: fn(u32, u32) -> [u8; 3]| {
            let img = image::RgbImage::from_fn(300, 450, |x, y| image::Rgb(f(x, y)));
            let mut png = Vec::new();
            image::DynamicImage::from(img).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
            read_cover(&png).unwrap().1
        };
        let a = make(|x, y| [(x / 2) as u8, (y / 2) as u8, 40]).unwrap();
        let b = make(|x, y| [255 - (x / 2) as u8, 10, (y / 3) as u8]).unwrap();
        assert!(cover_similarity(&a, &a) == 1.0 && cover_similarity(&a, &b) < 0.7);
        assert_eq!(make(|_, _| [250, 250, 250]), None, "a blank cover has no fingerprint");
        assert!(read_cover(b"not an image").is_none());
    }
}
