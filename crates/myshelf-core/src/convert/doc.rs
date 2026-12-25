//! Word 97 to 2003. Only the words are taken out: no pictures, no bold.

use super::draft::{escape, Draft};
use std::io::Read;
use std::path::Path;

pub fn read(path: &Path) -> Result<Draft, String> {
    let bad = || "The file is damaged".to_string();
    let file = std::fs::File::open(path).map_err(|e| format!("The file cannot be opened: {e}"))?;
    let mut parts = cfb::CompoundFile::open(file).map_err(|_| bad())?;
    let mut load = |name: &str| -> Option<Vec<u8>> { let mut d = Vec::new(); parts.open_stream(name).ok()?.take(super::UNPACKED).read_to_end(&mut d).ok()?; Some(d) };
    let main = load("/WordDocument").ok_or("This is not a Word document")?;
    let u16_at = |d: &[u8], at: usize| d.get(at..at + 2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    let u32_at = |d: &[u8], at: usize| d.get(at..at.checked_add(4)?).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    if u16_at(&main, 0) != Some(0xa5ec) || u16_at(&main, 2).unwrap_or(0) < 0xc1 { return Err("This Word file is older than Word 97. Open it in LibreOffice (free) and save it as DOCX.".into()) }
    let flags = u16_at(&main, 0x0a).ok_or_else(bad)?;
    if flags & 0x100 != 0 { return Err("This document has a password".into()) }
    let table = load(if flags & 0x200 != 0 { "/1Table" } else { "/0Table" }).ok_or_else(bad)?;
    // A letter needs a byte at least. Pieces that lie over each other could make far more of them.
    let letters = (u32_at(&main, 0x4c).ok_or_else(bad)? as usize).min(main.len()).min(super::TEXT);
    let (from, size) = (u32_at(&main, 0x1a2).ok_or_else(bad)? as usize, u32_at(&main, 0x1a6).ok_or_else(bad)? as usize);
    let list = table.get(from..from.checked_add(size).ok_or_else(bad)?).ok_or_else(bad)?;
    // The text lies in pieces. The list of pieces comes after some lists of formats.
    let mut at = 0;
    while list.get(at) == Some(&1) { at += 3 + u16_at(list, at + 1).ok_or_else(bad)? as usize }
    if list.get(at) != Some(&2) { return Err(bad()) }
    let pieces = list.get(at + 5..).ok_or_else(bad)?;
    let size = (u32_at(list, at + 1).ok_or_else(bad)? as usize).min(pieces.len());
    let count = size.saturating_sub(4) / 12;
    let mut text = String::new();
    let mut done = 0;
    for i in 0..count {
        let (start, end) = (u32_at(pieces, i * 4).ok_or_else(bad)? as usize, u32_at(pieces, i * 4 + 4).ok_or_else(bad)? as usize);
        let place = u32_at(pieces, (count + 1) * 4 + i * 8 + 2).ok_or_else(bad)?;
        let long = end.saturating_sub(start).min(letters.saturating_sub(done));
        done += long;
        let at = (place & 0x3fff_ffff) as usize;
        if place & 0x4000_0000 != 0 {
            let data = main.get(at / 2..(at / 2 + long).min(main.len())).ok_or_else(bad)?;
            text.push_str(&encoding_rs::WINDOWS_1252.decode_without_bom_handling(data).0);
        } else {
            let data = main.get(at..(at + long * 2).min(main.len())).ok_or_else(bad)?;
            text.push_str(&encoding_rs::UTF_16LE.decode_without_bom_handling(data).0);
        }
    }
    let mut out = Draft::default();
    let mut line = String::new();
    // Between 13 and 14 is the hidden order of a field, such as a page number.
    let mut hidden = 0u32;
    for c in text.chars() {
        match c {
            '\u{13}' => hidden += 1,
            '\u{14}' | '\u{15}' => { if hidden > 0 && (c == '\u{14}' || c == '\u{15}') { hidden -= 1 } }
            _ if hidden > 0 => {}
            '\r' | '\u{7}' | '\u{c}' => { let l = std::mem::take(&mut line); out.paragraph(&l, &escape(&l)) }
            '\u{b}' => line.push(' '),
            '\u{1e}' => line.push('\u{2011}'),
            c if c < ' ' && c != '\t' => {}
            '\u{1f}' => {}
            c => line.push(c),
        }
    }
    if !line.is_empty() { out.paragraph(&line, &escape(&line)) }
    Ok(out)
}
