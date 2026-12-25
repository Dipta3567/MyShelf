//! Video and sound inside a PDF: finds them, and copies one out so that the app can play it.
//! The PDF itself is only read. Nothing in it is started: no Flash, no scripts, no web addresses.

use crate::pdf_book::{collect_pages, dict_of, follow, get, get_dict, number, stream_data, text_string, SmallCache};
use pdf::file::FileOptions;
use pdf::object::{ParseOptions, Resolve};
use pdf::primitive::{Dictionary, Primitive};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// One player on a page.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Medium {
    /// The page of the file, counted from 0.
    pub page: usize,
    /// Left, bottom, right, top on the page.
    pub area: [f32; 4],
    pub name: String,
    /// "video", "audio" or "flash" (which no program can play safely any more).
    pub kind: String,
    /// The ending for the copied file, such as "mp4".
    pub ending: String,
    /// "inside" the PDF, a file "beside" it, or "missing".
    pub place: String,
}

const VIDEO: &[&str] = &["mp4", "m4v", "mov", "webm", "ogv", "mkv", "3gp", "avi", "wmv", "mpg", "mpeg", "flv", "f4v"];
const AUDIO: &[&str] = &["mp3", "m4a", "aac", "wav", "ogg", "oga", "opus", "flac", "wma", "aif", "aiff", "au"];

fn ending_of(name: &str) -> String {
    let ending = name.rsplit_once('.').map_or("", |x| x.1).to_lowercase();
    if ending.len() <= 5 && ending.chars().all(|c| c.is_ascii_alphanumeric()) { ending } else { String::new() }
}

fn ending_of_type(mime: &str) -> &'static str {
    match mime.trim().to_lowercase().as_str() {
        "video/mp4" | "video/x-m4v" => "mp4", "video/quicktime" => "mov", "video/webm" => "webm", "video/ogg" => "ogv",
        "video/x-msvideo" | "video/avi" => "avi", "video/x-ms-wmv" => "wmv", "video/mpeg" => "mpg", "video/x-flv" => "flv",
        "audio/mpeg" | "audio/mp3" => "mp3", "audio/mp4" | "audio/x-m4a" | "audio/aac" => "m4a", "audio/wav" | "audio/x-wav" | "audio/wave" => "wav",
        "audio/ogg" => "ogg", "audio/x-aiff" | "audio/aiff" => "aiff", "audio/basic" => "au",
        "application/x-shockwave-flash" => "swf",
        _ => "",
    }
}

fn kind_of_ending(ending: &str) -> Option<&'static str> {
    if VIDEO.contains(&ending) { Some("video") } else if AUDIO.contains(&ending) { Some("audio") } else if ending == "swf" { Some("flash") } else { None }
}

/// What the first bytes say. This wins over a name.
fn ending_of_data(d: &[u8]) -> &'static str {
    let at = |from: usize, what: &[u8]| d.get(from..from + what.len()) == Some(what);
    match () {
        _ if at(4, b"ftypqt") || at(4, b"moov") || at(4, b"mdat") => "mov",
        _ if at(4, b"ftypM4A") => "m4a",
        _ if at(4, b"ftyp") => "mp4",
        _ if at(0, &[0x1a, 0x45, 0xdf, 0xa3]) => "webm",
        _ if at(0, b"RIFF") && at(8, b"WAVE") => "wav",
        _ if at(0, b"RIFF") && at(8, b"AVI ") => "avi",
        _ if at(0, b"OggS") => "ogg",
        _ if at(0, b"ID3") || d.len() > 1 && d[0] == 0xff && d[1] & 0xe6 == 0xe2 => "mp3",
        _ if at(0, b"fLaC") => "flac",
        _ if at(0, b"FLV") => "flv",
        _ if at(0, b"FWS") || at(0, b"CWS") || at(0, b"ZWS") => "swf",
        _ if at(0, &[0x30, 0x26, 0xb2, 0x75]) => "wmv",
        _ => "",
    }
}

enum Source { Inside(Primitive), File(String), Sound(Primitive) }
struct Found { source: Source, name: String, ending: String }

fn name_at(d: &Dictionary, key: &str, r: &impl Resolve) -> String {
    match get(d, key, r) { Some(Primitive::Name(n)) => n.to_string(), Some(p) => text_string(&p), None => String::new() }
}

/// A "file specification": the data inside the PDF, or the name of another file.
fn file_of(p: &Primitive, mime: &str, r: &impl Resolve) -> Option<Found> {
    let p = follow(p, r)?;
    if let Primitive::String(_) = p { return named(text_string(&p), mime) }
    let d = dict_of(p)?;
    let name = ["UF", "F"].iter().map(|k| name_at(&d, k, r)).find(|n| !n.is_empty()).unwrap_or_default();
    if let Some(inside) = get_dict(&d, "EF", r) {
        let stream = ["F", "UF"].iter().find_map(|k| inside.get(k).cloned())?;
        let own = match follow(&stream, r) { Some(Primitive::Stream(s)) => name_at(&s.info, "Subtype", r), _ => String::new() };
        let ending = [ending_of(&name), ending_of_type(mime).into(), ending_of_type(&own).into()].into_iter().find(|e| kind_of_ending(e).is_some()).unwrap_or_default();
        return Some(Found { source: Source::Inside(stream), name, ending });
    }
    // An address on the web is never opened.
    if matches!(get(&d, "FS", r), Some(Primitive::Name(n)) if n == "URL") || name.contains("://") { return None }
    named(name, mime)
}

fn named(name: String, mime: &str) -> Option<Found> {
    // Only the last part of the name counts: a PDF must not point to other folders.
    let bare = name.rsplit(['/', '\\', ':']).next().unwrap_or("").to_string();
    let ending = [ending_of(&bare), ending_of_type(mime).into()].into_iter().find(|e| kind_of_ending(e).is_some())?;
    (!bare.is_empty()).then_some(Found { source: Source::File(bare.clone()), name: bare, ending })
}

fn names(node: &Dictionary, r: &impl Resolve, out: &mut Vec<Primitive>, depth: u8) {
    if depth > 8 || out.len() > 200 { return }
    if let Some(Primitive::Array(list)) = get(node, "Names", r) { out.extend(list.chunks(2).filter_map(|p| p.get(1).cloned())) }
    if let Some(Primitive::Array(kids)) = get(node, "Kids", r) {
        for kid in kids.iter().take(200) { if let Some(d) = follow(kid, r).and_then(dict_of) { names(&d, r, out, depth + 1) } }
    }
}

fn rendition(d: &Dictionary, r: &impl Resolve, depth: u8) -> Option<Found> {
    if depth > 4 { return None }
    if let Some(Primitive::Array(choices)) = get(d, "R", r) {
        return choices.iter().take(20).find_map(|c| rendition(&dict_of(follow(c, r)?)?, r, depth + 1));
    }
    let mut clip = get_dict(d, "C", r)?;
    // A "section" of another clip: take the whole clip.
    for _ in 0..4 {
        if name_at(&clip, "S", r) != "MCS" { break }
        clip = get_dict(&clip, "D", r)?;
    }
    file_of(clip.get("D")?, &name_at(&clip, "CT", r), r)
}

/// The best thing to play that belongs to this part of the page.
fn find(d: &Dictionary, r: &impl Resolve) -> Option<Found> {
    match name_at(d, "Subtype", r).as_str() {
        "RichMedia" => {
            let content = get_dict(d, "RichMediaContent", r)?;
            let mut assets = Vec::new();
            if let Some(tree) = get_dict(&content, "Assets", r) { names(&tree, r, &mut assets, 0) }
            let mut found: Vec<Found> = assets.iter().filter_map(|a| file_of(a, "", r)).collect();
            // Often a Flash player lies beside the video that it would have played.
            found.sort_by_key(|f| match kind_of_ending(&f.ending) { Some("video") => 0, Some("audio") => 1, Some(_) => 2, None => 3 });
            found.into_iter().next().filter(|f| !f.ending.is_empty())
        }
        "Screen" => {
            let mut action = get_dict(d, "A", r);
            if action.is_none() { action = get_dict(d, "AA", r).and_then(|more| ["PV", "PO", "D", "U"].iter().find_map(|k| get_dict(&more, k, r))) }
            rendition(&get_dict(&action?, "R", r)?, r, 0)
        }
        "Movie" => file_of(get_dict(d, "Movie", r)?.get("F")?, "", r),
        "Sound" => Some(Found { source: Source::Sound(d.get("Sound")?.clone()), name: String::new(), ending: "wav".into() }),
        "FileAttachment" => file_of(d.get("FS")?, "", r).filter(|f| matches!(f.source, Source::Inside(_)) && !f.ending.is_empty()),
        _ => None,
    }
}

/// For the library's "with video" and "with sound" marks.
pub(crate) fn kind_of(d: &Dictionary, r: &impl Resolve) -> Option<&'static str> {
    match find(d, r) {
        Some(f) => kind_of_ending(&f.ending).or(Some("video")),
        // Something to play, but in a form that this reader does not know.
        None => (name_at(d, "Subtype", r) == "RichMedia").then_some("video"),
    }
}

/// Raw sound samples, as the PDF standard describes them, as a WAV file.
fn wav(info: &Dictionary, mut data: Vec<u8>, r: &impl Resolve) -> Option<Vec<u8>> {
    let whole = |k: &str, default: u32| get(info, k, r).as_ref().and_then(number).map_or(default, |n| n as u32);
    let (rate, channels, bits) = (whole("R", 0), whole("C", 1), whole("B", 8));
    let encoding = name_at(info, "E", r);
    if !(1000..=400_000).contains(&rate) || !(1..=8).contains(&channels) { return None }
    let format: u16 = match (encoding.as_str(), bits) {
        ("" | "Raw", 8) => 1,
        ("Signed", 8) => { for b in &mut data { *b = b.wrapping_add(128) } 1 }
        ("Signed" | "Raw" | "", 16) => {
            for p in data.chunks_exact_mut(2) {
                p.swap(0, 1);
                if encoding != "Signed" { p[1] = p[1].wrapping_add(128) }
            }
            1
        }
        ("ALaw", 8) => 6,
        ("muLaw", 8) => 7,
        _ => return None,
    };
    let block = channels * bits / 8;
    let mut out = Vec::with_capacity(data.len() + 44);
    out.extend(b"RIFF");
    out.extend((data.len() as u32 + 36).to_le_bytes());
    out.extend(b"WAVEfmt \x10\0\0\0");
    out.extend(format.to_le_bytes());
    out.extend((channels as u16).to_le_bytes());
    out.extend(rate.to_le_bytes());
    out.extend((rate * block).to_le_bytes());
    out.extend((block as u16).to_le_bytes());
    out.extend((bits as u16).to_le_bytes());
    out.extend(b"data");
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    Some(out)
}

#[derive(Serialize, Deserialize)]
pub struct Job {
    pub path: PathBuf,
    pub password: String,
    /// The number in the list, and the file to write (its ending is added). None makes the list.
    pub copy: Option<(usize, PathBuf)>,
    /// Saves the pictures of one page instead.
    #[serde(default)]
    pub pictures: Option<crate::pdf_pictures::Order>,
}

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct Answer { pub media: Vec<Medium>, pub file: Option<PathBuf>, #[serde(default)] pub files: Vec<PathBuf>, /** Pictures in a form that cannot be saved. */ #[serde(default)] pub failed: usize, pub problem: Option<String> }

/// Runs in the separate reader process on Windows.
pub fn run(job: &Job) -> Answer {
    std::panic::catch_unwind(|| work(job)).unwrap_or_else(|_| Err("The PDF is badly damaged".into())).unwrap_or_else(|problem| Answer { problem: Some(problem), ..Default::default() })
}

fn work(job: &Job) -> Result<Answer, String> {
    let source = std::fs::File::open(crate::disk::long(&job.path)).map_err(|e| format!("The file cannot be opened: {e}"))?;
    // SAFETY: the map is only read. If the drive disappears, only this reader process stops.
    let map = unsafe { memmap2::Mmap::map(&source) }.map_err(|e| format!("The file cannot be read: {e}"))?;
    let file = FileOptions::uncached().password(job.password.as_bytes()).parse_options(ParseOptions::tolerant()).cache(SmallCache::new(4000), SmallCache::new(2)).load(map).map_err(|e| e.to_string())?;
    let r = file.resolver();
    let root = r.resolve(file.trailer.root.get_ref().get_inner()).ok().and_then(dict_of).ok_or("The PDF has no contents")?;
    let mut pages = Vec::new();
    if let Some(tree) = root.get("Pages") { collect_pages(tree, &r, &Dictionary::default(), &mut pages, &mut HashSet::new(), 0) }
    if let Some(order) = &job.pictures {
        let (_, _, resources) = pages.get(order.page).ok_or("This page is not in the PDF")?;
        let (files, failed) = crate::pdf_pictures::save(resources, order, &r)?;
        return Ok(Answer { files, failed, ..Default::default() });
    }
    let folder = job.path.parent().unwrap_or(Path::new("."));
    let mut media = Vec::new();
    for (page, (_, d, _)) in pages.iter().enumerate() {
        let Some(Primitive::Array(list)) = get(d, "Annots", &r) else { continue };
        for a in list.iter().take(500) {
            let Some(note) = follow(a, &r).and_then(dict_of) else { continue };
            let Some(found) = find(&note, &r) else { continue };
            let Some(Primitive::Array(corners)) = get(&note, "Rect", &r) else { continue };
            let c: Vec<f32> = corners.iter().filter_map(|p| follow(p, &r).as_ref().and_then(number)).collect();
            if c.len() != 4 { continue }
            let beside = folder.join(&found.name);
            if let Some((_, target)) = job.copy.as_ref().filter(|(wanted, _)| *wanted == media.len()) {
                return copy(found, &beside, target, &r);
            }
            media.push(Medium {
                page,
                area: [c[0].min(c[2]), c[1].min(c[3]), c[0].max(c[2]), c[1].max(c[3])],
                kind: kind_of_ending(&found.ending).unwrap_or("video").into(),
                place: match found.source { Source::File(_) => if beside.is_file() { "beside" } else { "missing" }, _ => "inside" }.into(),
                name: found.name,
                ending: found.ending,
            });
            if media.len() >= 2000 { return Ok(Answer { media, ..Default::default() }) }
        }
    }
    if job.copy.is_some() { return Err("This is no longer in the PDF".into()) }
    Ok(Answer { media, ..Default::default() })
}

fn copy(found: Found, beside: &Path, target: &Path, r: &impl Resolve) -> Result<Answer, String> {
    let broken = || "The video or sound in this PDF is damaged".to_string();
    let data = match found.source {
        // Plays from where it is. Nothing is copied.
        Source::File(name) => return if beside.is_file() { Ok(Answer { file: Some(beside.into()), ..Default::default() }) } else { Err(format!("The file {name} is not beside the PDF")) },
        Source::Inside(p) => follow(&p, r).and_then(|p| stream_data(p, r)).ok_or_else(broken)?,
        Source::Sound(p) => {
            let Some(Primitive::Stream(s)) = follow(&p, r) else { return Err(broken()) };
            let info = s.info.clone();
            wav(&info, stream_data(Primitive::Stream(s), r).ok_or_else(broken)?, r).ok_or("This kind of sound cannot be played")?
        }
    };
    if data.is_empty() { return Err(broken()) }
    let ending = match ending_of_data(&data) { "" => found.ending, sure => sure.into() };
    if ending == "swf" { return Err("This is a Flash film. Flash has ended, and no program plays it safely.".into()) }
    let file = target.with_extension(if ending.is_empty() { "bin" } else { &ending });
    std::fs::write(&file, data).map_err(|e| format!("The copy could not be written: {e}"))?;
    Ok(Answer { file: Some(file), ..Default::default() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> PathBuf { Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/readest-app/src/__tests__/fixtures/myshelf").join(name) }
    fn list(name: &str) -> Vec<Medium> {
        let answer = run(&Job { path: fixture(name), password: String::new(), copy: None, pictures: None });
        assert_eq!(answer.problem, None);
        answer.media
    }

    #[test]
    fn finds_every_kind_of_player() {
        let all = list("media.pdf");
        let short: Vec<_> = all.iter().map(|m| (m.page, m.kind.as_str(), m.name.as_str(), m.place.as_str())).collect();
        assert_eq!(short, [
            (0, "video", "river.webm", "inside"), (0, "audio", "", "inside"),
            (1, "video", "clip.webm", "inside"), (1, "flash", "old.swf", "inside"),
            (2, "video", "gone.mp4", "missing"), (2, "audio", "bell.wav", "inside"),
        ]);
        assert_eq!(all[0].area, [100.0, 500.0, 420.0, 680.0]);
    }

    #[test]
    fn copies_one_out_and_leaves_the_pdf_alone() {
        let folder = crate::testing::folder("pdf-media");
        let before = std::fs::read(fixture("media.pdf")).unwrap();
        let take = |n: usize| run(&Job { path: fixture("media.pdf"), password: String::new(), copy: Some((n, folder.join(format!("m{n}")))), pictures: None });
        let video = std::fs::read(take(0).file.unwrap()).unwrap();
        assert!(video.starts_with(&[0x1a, 0x45, 0xdf, 0xa3]));
        let sound = take(1).file.unwrap();
        assert_eq!(sound.extension().unwrap(), "wav");
        let sound = std::fs::read(sound).unwrap();
        assert_eq!((&sound[..4], &sound[8..12], u32::from_le_bytes(sound[24..28].try_into().unwrap())), (&b"RIFF"[..], &b"WAVE"[..], 8000));
        assert!(take(3).problem.unwrap().contains("Flash"));
        assert!(take(4).problem.unwrap().contains("gone.mp4"));
        assert!(take(99).problem.is_some());
        assert_eq!(std::fs::read(fixture("media.pdf")).unwrap(), before);
    }

    #[test]
    fn a_pdf_cannot_point_to_other_folders_or_the_web() {
        assert_eq!(named("../../secret/film.mp4".into(), "").unwrap().name, "film.mp4");
        assert_eq!(named("C:\\Users\\me\\film.mp4".into(), "").unwrap().name, "film.mp4");
        assert!(named("notes.txt".into(), "").is_none());
        assert!(named("..".into(), "video/mp4").is_none_or(|f| !f.name.is_empty()));
    }

    #[test]
    fn opens_with_the_password_only() {
        assert!(run(&Job { path: fixture("password.pdf"), password: "sea".into(), copy: None, pictures: None }).problem.is_some());
        assert_eq!(run(&Job { path: fixture("password.pdf"), password: "river".into(), copy: None, pictures: None }).problem, None);
    }
}
