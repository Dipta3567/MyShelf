//! Saves the pictures of one PDF page as they are in the file, not as they look on the screen.
//! A JPEG comes out byte for byte. Other pictures become PNG, which loses nothing.

use crate::pdf_book::{dict_of, follow, get, get_dict, number, stream_data};
use image::{DynamicImage, GrayImage, RgbImage};
use pdf::enc::{decode, StreamFilter};
use pdf::object::{PlainRef, Resolve, Stream};
use pdf::primitive::{Dictionary, PdfStream, Primitive};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::io::Write;
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone)]
pub struct Order { pub page: usize, pub folder: PathBuf, /** The start of the file names. */ pub name: String }

const MOST: usize = 500;
/// 100 million points: larger than any real scan.
const POINTS: u64 = 100_000_000;

/// Returns the files, and how many pictures could not be saved.
pub fn save(resources: &Dictionary, order: &Order, r: &impl Resolve) -> Result<(Vec<PathBuf>, usize), String> {
    let mut streams = Vec::new();
    collect(resources, r, &mut streams, &mut HashSet::new(), 0);
    let (mut files, mut failed) = (Vec::new(), 0);
    for stream in streams {
        match picture(stream, r) {
            Some((ending, data)) => files.push(write(order, files.len() + 1, ending, &data)?),
            None => failed += 1,
        }
    }
    Ok((files, failed))
}

fn collect(resources: &Dictionary, r: &impl Resolve, out: &mut Vec<PdfStream>, seen: &mut HashSet<PlainRef>, depth: u8) {
    let Some(objects) = get_dict(resources, "XObject", r) else { return };
    for (_, p) in objects.iter() {
        if out.len() >= MOST { return }
        if let Primitive::Reference(id) = p { if !seen.insert(*id) { continue } }
        let Some(Primitive::Stream(s)) = follow(p, r) else { continue };
        match get(&s.info, "Subtype", r) {
            Some(Primitive::Name(n)) if n == "Image" => {
                // Rules, dots and shadows are made of tiny pictures. Nobody wants to save those.
                if side(&s.info, "Width", r) >= 16 && side(&s.info, "Height", r) >= 16 { out.push(s) }
            }
            Some(Primitive::Name(n)) if n == "Form" && depth < 4 => if let Some(own) = get_dict(&s.info, "Resources", r) { collect(&own, r, out, seen, depth + 1) },
            _ => {}
        }
    }
}

fn side(d: &Dictionary, key: &str, r: &impl Resolve) -> u32 { get(d, key, r).as_ref().and_then(number).map_or(0, |n| n as u32) }

fn picture(s: PdfStream, r: &impl Resolve) -> Option<(&'static str, Vec<u8>)> {
    let info = s.info.clone();
    let filters = Stream::<()>::from_stream(s.clone(), r).ok()?.info.filters.clone();
    let mut data = s.raw_data(r).ok()?.to_vec();
    for filter in &filters {
        match filter {
            StreamFilter::DCTDecode(_) => return Some(("jpg", data)),
            StreamFilter::JPXDecode => return Some(("jp2", data)),
            other => data = decode(&data, other).ok()?,
        }
    }
    let shown = points(&info, &data, r)?;
    let mask = get(&info, "SMask", r).and_then(|m| match m { Primitive::Stream(m) => { let i = m.info.clone(); points(&i, &stream_data(Primitive::Stream(m), r)?, r) } _ => None });
    let shown = match mask {
        // Some parts are see-through.
        Some(mask) if mask.width() == shown.width() && mask.height() == shown.height() => {
            let (mut out, mask) = (shown.to_rgba8(), mask.to_luma8());
            for (p, m) in out.pixels_mut().zip(mask.pixels()) { p[3] = m[0] }
            DynamicImage::ImageRgba8(out)
        }
        _ => shown,
    };
    let mut png = std::io::Cursor::new(Vec::new());
    shown.write_to(&mut png, image::ImageFormat::Png).ok()?;
    Some(("png", png.into_inner()))
}

enum Colours { Plain(usize), Table(usize, Vec<u8>) }

fn colours(space: Option<Primitive>, r: &impl Resolve, depth: u8) -> Option<Colours> {
    match space {
        None => Some(Colours::Plain(1)),
        Some(Primitive::Name(n)) => match n.as_str() { "DeviceGray" | "CalGray" | "G" => Some(Colours::Plain(1)), "DeviceRGB" | "CalRGB" | "RGB" => Some(Colours::Plain(3)), "DeviceCMYK" | "CMYK" => Some(Colours::Plain(4)), _ => None },
        Some(Primitive::Array(a)) if depth < 3 => {
            let Some(Primitive::Name(kind)) = a.first().and_then(|p| follow(p, r)) else { return None };
            match kind.as_str() {
                "ICCBased" => match side(&a.get(1).and_then(|p| follow(p, r)).and_then(dict_of)?, "N", r) { n @ (1 | 3 | 4) => Some(Colours::Plain(n as usize)), _ => None },
                "Indexed" | "I" => {
                    let Colours::Plain(n) = colours(a.get(1).and_then(|p| follow(p, r)), r, depth + 1)? else { return None };
                    let table = match a.get(3).and_then(|p| follow(p, r))? { Primitive::String(s) => s.as_bytes().to_vec(), p => stream_data(p, r)? };
                    Some(Colours::Table(n, table))
                }
                _ => colours(Some(Primitive::Name(kind)), r, depth + 1),
            }
        }
        _ => None,
    }
}

fn points(info: &Dictionary, data: &[u8], r: &impl Resolve) -> Option<DynamicImage> {
    let (w, h) = (side(info, "Width", r), side(info, "Height", r));
    if w == 0 || h == 0 || w as u64 * h as u64 > POINTS { return None }
    let stencil = matches!(get(info, "ImageMask", r), Some(Primitive::Boolean(true)));
    let bits = if stencil { 1 } else { side(info, "BitsPerComponent", r) as usize };
    if ![1, 2, 4, 8, 16].contains(&bits) { return None }
    let space = if stencil { Colours::Plain(1) } else { colours(get(info, "ColorSpace", r), r, 0)? };
    let parts = match &space { Colours::Plain(n) => *n, Colours::Table(..) => 1 };
    // "Decode [1 0]" means that dark and light are exchanged.
    let swap = matches!(get(info, "Decode", r), Some(Primitive::Array(a)) if a.first().and_then(number) > a.get(1).and_then(number)) && matches!(space, Colours::Plain(_));
    let line = (w as usize * parts * bits).div_ceil(8);
    if data.len() < line * h as usize { return None }
    let value = |row: &[u8], i: usize| -> u8 {
        match bits { 8 => row[i], 16 => row[i * 2], _ => { let at = i * bits; (row[at / 8] >> (8 - bits - at % 8)) & ((1 << bits) - 1) } }
    };
    let (mut grey, mut colour) = (Vec::new(), Vec::new());
    let mut put = |c: &[u8]| match *c {
        [g] => grey.push(g),
        [red, green, blue] => colour.extend([red, green, blue]),
        [c, m, y, k] => colour.extend([c, m, y].map(|x| ((255 - x as u32) * (255 - k as u32) / 255) as u8)),
        _ => {}
    };
    let most = if bits < 8 { (1u16 << bits) - 1 } else { 255 };
    for row in data.chunks(line).take(h as usize) {
        for x in 0..w as usize {
            match &space {
                Colours::Table(n, table) => { let at = value(row, x) as usize * n; put(table.get(at..at + n)?) }
                Colours::Plain(n) => {
                    let mut c = [0u8; 4];
                    for (i, c) in c.iter_mut().take(*n).enumerate() { *c = (value(row, x * n + i) as u16 * 255 / most) as u8; if swap { *c = 255 - *c } }
                    put(&c[..*n]);
                }
            }
        }
    }
    if colour.is_empty() { GrayImage::from_raw(w, h, grey).map(DynamicImage::ImageLuma8) } else { RgbImage::from_raw(w, h, colour).map(DynamicImage::ImageRgb8) }
}

/// Never writes over a file.
fn write(order: &Order, number: usize, ending: &str, data: &[u8]) -> Result<PathBuf, String> {
    let name = if crate::files::valid_name(&order.name).is_ok() { order.name.as_str() } else { "PDF" };
    for again in 1..10_000 {
        let more = if again > 1 { format!(" ({again})") } else { String::new() };
        let path = order.folder.join(format!("{name}, page {}, {number}{more}.{ending}", order.page + 1));
        match std::fs::File::create_new(crate::disk::long(&path)) {
            Ok(mut file) => { file.write_all(data).map_err(|e| format!("The picture could not be written: {e}"))?; return Ok(path) }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("The picture could not be written: {e}")),
        }
    }
    Err("There are too many files with this name".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pdf_media::{run, Job};

    /// A page with a JPEG, a small-palette picture and a picture inside a form.
    fn pdf(jpeg: &[u8]) -> Vec<u8> {
        let mut out = b"%PDF-1.4\n".to_vec();
        let mut places = Vec::new();
        let mut add = |head: &str, data: Option<&[u8]>| {
            places.push(out.len());
            out.extend(format!("{} 0 obj\n<<{head}", places.len()).bytes());
            match data { Some(d) => { out.extend(format!("/Length {}>>\nstream\n", d.len()).bytes()); out.extend(d); out.extend(b"\nendstream\nendobj\n") } None => out.extend(b">>\nendobj\n") }
        };
        add("/Type/Catalog/Pages 2 0 R", None);
        add("/Type/Pages/Kids[3 0 R]/Count 1", None);
        add("/Type/Page/Parent 2 0 R/MediaBox[0 0 200 200]/Resources<</XObject<</A 4 0 R/B 5 0 R/C 6 0 R/D 8 0 R>>>>", None);
        add("/Type/XObject/Subtype/Image/Width 20/Height 20/ColorSpace/DeviceRGB/BitsPerComponent 8/Filter/DCTDecode", Some(jpeg));
        add("/Type/XObject/Subtype/Image/Width 16/Height 16/ColorSpace[/Indexed/DeviceRGB 1<0000FFFF0000>]/BitsPerComponent 1", Some(&[0x7f, 0xff].repeat(16)));
        add("/Type/XObject/Subtype/Form/BBox[0 0 9 9]/Resources<</XObject<</E 7 0 R>>>>", Some(b"/E Do"));
        add("/Type/XObject/Subtype/Image/Width 16/Height 16/ColorSpace/DeviceCMYK/BitsPerComponent 8", Some(&[0, 0, 0, 255].repeat(256)));
        add("/Type/XObject/Subtype/Image/Width 2/Height 2/ColorSpace/DeviceGray/BitsPerComponent 8", Some(&[0; 4]));
        let at = out.len();
        out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", places.len() + 1).bytes());
        for p in &places { out.extend(format!("{p:010} 00000 n \n").bytes()) }
        out.extend(format!("trailer\n<</Size {}/Root 1 0 R>>\nstartxref\n{at}\n%%EOF", places.len() + 1).bytes());
        out
    }

    #[test]
    fn pictures_come_out_as_they_are_in_the_file() {
        let folder = crate::testing::folder("pdf-pictures");
        let mut jpeg = std::io::Cursor::new(Vec::new());
        RgbImage::from_pixel(20, 20, image::Rgb([200, 30, 30])).write_to(&mut jpeg, image::ImageFormat::Jpeg).unwrap();
        let path = folder.join("book.pdf");
        std::fs::write(&path, pdf(jpeg.get_ref())).unwrap();
        let take = |page| run(&Job { path: path.clone(), password: String::new(), copy: None, pictures: Some(Order { page, folder: folder.clone(), name: "My book".into() }) });
        let first = take(0);
        assert_eq!((first.problem.as_deref(), first.failed, first.files.len()), (None, 0, 3), "the 2 x 2 dot is left out");
        let read = |ending: &str| first.files.iter().filter(|f| f.extension().unwrap() == ending).map(|f| std::fs::read(f).unwrap()).collect::<Vec<_>>();
        assert_eq!(read("jpg"), [jpeg.into_inner()], "byte for byte");
        let mut seen: Vec<_> = read("png").iter().map(|d| { let i = image::load_from_memory(d).unwrap().to_rgb8(); (i.get_pixel(0, 0).0, i.get_pixel(1, 0).0) }).collect();
        seen.sort();
        assert_eq!(seen, [([0, 0, 0], [0, 0, 0]), ([0, 0, 255], [255, 0, 0])]);
        assert_eq!(take(0).files.iter().filter(|f| first.files.contains(f)).count(), 0, "a second time writes new files");
        assert!(take(7).problem.is_some());
        assert!(first.files.iter().all(|f| f.parent() == Some(std::path::Path::new(&folder))));
    }
}
