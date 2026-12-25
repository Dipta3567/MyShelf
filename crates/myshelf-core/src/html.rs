//! Plain text from (X)HTML, without a full HTML parser. Books often contain broken
//! HTML, so this never fails: it reads tags as they come and ignores what it does not know.

#[derive(Debug, Default)]
pub struct Page {
    pub text: String,
    /// h1 to h3: level, byte position in `text`, heading text.
    pub headings: Vec<(u8, usize, String)>,
    /// id="..." to byte position, for contents entries such as "text.xhtml#ch5".
    pub anchors: Vec<(String, usize)>,
    pub images: Vec<String>,
    pub title: String,
    pub has_audio: bool,
    pub has_video: bool,
}

fn entity(name: &str) -> Option<char> {
    if let Some(number) = name.strip_prefix('#') {
        let code = match number.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok()?,
            None => number.parse().ok()?,
        };
        return char::from_u32(code);
    }
    Some(match name {
        "amp" => '&', "lt" => '<', "gt" => '>', "quot" => '"', "apos" => '\'', "nbsp" => ' ',
        "mdash" => '—', "ndash" => '–', "hellip" => '…', "lsquo" => '‘', "rsquo" => '’',
        "ldquo" => '“', "rdquo" => '”', "eacute" => 'é', "copy" => '©', "shy" => '\u{ad}',
        _ => return None,
    })
}

pub fn decode_entities(text: &str) -> String {
    if !text.contains('&') { return text.to_string() }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest.char_indices().take(12).find(|(_, c)| *c == ';').map(|(i, _)| i);
        match end.and_then(|e| entity(&rest[1..e]).map(|c| (c, e))) {
            Some((c, e)) => { out.push(c); rest = &rest[e + 1..] }
            None => { out.push('&'); rest = &rest[1..] }
        }
    }
    out + rest
}

fn attribute(tag: &str, wanted: &str) -> Option<String> {
    let bytes = tag.as_bytes();
    let mut from = 0;
    while let Some(at) = tag[from..].find(wanted) {
        let start = from + at;
        let mut i = start + wanted.len();
        from = i;
        if start == 0 || !bytes[start - 1].is_ascii_whitespace() { continue }
        while bytes.get(i).is_some_and(u8::is_ascii_whitespace) { i += 1 }
        if bytes.get(i) != Some(&b'=') { continue }
        i += 1;
        while bytes.get(i).is_some_and(u8::is_ascii_whitespace) { i += 1 }
        let value = match bytes.get(i) {
            Some(q @ (b'"' | b'\'')) => tag[i + 1..].split(*q as char).next()?,
            _ => tag[i..].split([' ', '>', '/', '\n', '\t']).next()?,
        };
        return Some(decode_entities(value));
    }
    None
}

fn push_text(page: &mut String, raw: &str) {
    for c in decode_entities(raw).chars() {
        if c.is_whitespace() {
            if !page.is_empty() && !page.ends_with([' ', '\n']) { page.push(' ') }
        } else if c != '\u{ad}' {
            page.push(c);
        }
    }
}

pub fn read_page(html: &str) -> Page {
    let mut page = Page::default();
    let mut rest = html;
    let mut skip_until: Option<&str> = None;
    let mut heading: Option<(u8, usize)> = None;
    while !rest.is_empty() {
        let Some(open) = rest.find('<') else {
            if skip_until.is_none() { push_text(&mut page.text, rest) }
            break;
        };
        if skip_until.is_none() { push_text(&mut page.text, &rest[..open]) }
        rest = &rest[open..];
        let (end_mark, comment) = if rest.starts_with("<!--") { ("-->", true) } else if rest.starts_with("<![CDATA[") { ("]]>", true) } else { (">", false) };
        let Some(close) = rest.find(end_mark) else { break };
        let tag = &rest[1..close];
        rest = &rest[close + end_mark.len()..];
        if comment || tag.starts_with(['!', '?']) { continue }
        let closing = tag.starts_with('/');
        let name: String = tag.trim_start_matches('/').chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == ':').collect::<String>().to_ascii_lowercase();
        let name = name.rsplit(':').next().unwrap_or("");
        if let Some(wanted) = skip_until {
            if closing && name == wanted { skip_until = None }
            continue;
        }
        if !closing {
            if let Some(id) = attribute(tag, "id").or_else(|| (name == "a").then(|| attribute(tag, "name")).flatten()) {
                if page.anchors.len() < 20_000 { page.anchors.push((id, page.text.len())) }
            }
        }
        match name {
            "script" | "style" | "template" if !closing && !tag.ends_with('/') => {
                skip_until = Some(match name { "script" => "script", "style" => "style", _ => "template" });
            }
            "title" if !closing && page.text.trim().is_empty() => {
                if let Some(end) = rest.find('<') {
                    push_text(&mut page.title, &rest[..end]);
                    rest = &rest[end..];
                }
            }
            "h1" | "h2" | "h3" => {
                let level = name.as_bytes()[1] - b'0';
                if closing {
                    if let Some((l, start)) = heading.take() {
                        let text = page.text[start..].trim().replace('\n', " ");
                        if !text.is_empty() && text.chars().count() < 200 { page.headings.push((l, start, text)) }
                    }
                    page.text.push('\n');
                } else {
                    if !page.text.is_empty() && !page.text.ends_with('\n') { page.text.push('\n') }
                    heading = Some((level, page.text.len()));
                }
            }
            "p" | "div" | "br" | "li" | "tr" | "h4" | "h5" | "h6" | "blockquote" | "section" | "td" | "hr" | "body" | "v" | "subtitle"
                if !page.text.is_empty() && !page.text.ends_with('\n') => page.text.push('\n'),
            "img" | "image" if !closing => {
                if let Some(src) = attribute(tag, "src").or_else(|| attribute(tag, "xlink:href")).or_else(|| attribute(tag, "href")) { page.images.push(src) }
            }
            "audio" if !closing => page.has_audio = true,
            "video" if !closing => page.has_video = true,
            _ => {}
        }
    }
    page
}

/// Words, where every Chinese, Japanese or Korean character counts as one word.
pub fn count_words(text: &str) -> u32 {
    let (mut words, mut inside) = (0u32, false);
    for c in text.chars() {
        let single = matches!(c as u32, 0x3040..=0x30ff | 0x3400..=0x9fff | 0xac00..=0xd7af | 0xf900..=0xfaff | 0x20000..=0x2ffff);
        if single { words += 1; inside = false; continue }
        let letter = c.is_alphanumeric();
        if letter && !inside { words += 1 }
        inside = if c.is_whitespace() { false } else { inside || letter };
    }
    words
}

/// Bytes to text: UTF-8, UTF-16 with a mark, or single bytes as a last resort.
pub fn decode_bytes(bytes: &[u8]) -> String {
    match bytes {
        [0xef, 0xbb, 0xbf, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
        [0xff, 0xfe, rest @ ..] => char::decode_utf16(rest.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]]))).map(|c| c.unwrap_or('\u{fffd}')).collect(),
        [0xfe, 0xff, rest @ ..] => char::decode_utf16(rest.chunks_exact(2).map(|b| u16::from_be_bytes([b[0], b[1]]))).map(|c| c.unwrap_or('\u{fffd}')).collect(),
        _ => match std::str::from_utf8(bytes) {
            Ok(text) => text.to_string(),
            Err(e) if e.error_len().is_none() => String::from_utf8_lossy(bytes).into_owned(),
            Err(_) => bytes.iter().map(|b| *b as char).collect(),
        },
    }
}

/// Like `decode_bytes`, but also guesses old encodings, for files that say nothing about theirs.
pub fn decode_any(bytes: &[u8]) -> String {
    let marked = bytes.starts_with(&[0xef, 0xbb, 0xbf]) || bytes.starts_with(&[0xff, 0xfe]) || bytes.starts_with(&[0xfe, 0xff]);
    if marked || std::str::from_utf8(bytes).is_ok() { return decode_bytes(bytes) }
    let mut guess = chardetng::EncodingDetector::new(chardetng::Iso2022JpDetection::Deny);
    guess.feed(&bytes[..bytes.len().min(1 << 20)], true);
    guess.guess(None, chardetng::Utf8Detection::Allow).decode(bytes).0.into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_text_headings_and_anchors() {
        let p = read_page("<html><head><title>T &amp; x</title><style>p{}</style></head><body><h1 id='c1'>Chapter 1</h1><p>One &lt;two&gt; th<b>ree</b></p><script>bad()</script><p id=\"x\">end</p><img src='a.png'/></body>");
        assert_eq!(p.title, "T & x");
        assert_eq!(p.headings[0].2, "Chapter 1");
        assert!(p.text.contains("One <two> three"), "{}", p.text);
        assert!(!p.text.contains("bad"));
        assert_eq!(&p.text[p.anchors.iter().find(|a| a.0 == "x").unwrap().1..], "end\n");
        assert_eq!(p.images, ["a.png"]);
    }

    #[test]
    fn broken_html_does_not_panic() {
        for bad in ["<", "<h1", "<h1>a", "&#x110000;", "&", "<!--", "<a id=", "<a id='", "</h1>", "<p>é<", "<script>", "<title>x"] { read_page(bad); }
    }

    #[test]
    fn words_in_other_scripts() {
        assert_eq!(count_words("One two-three, don't"), 3);
        assert_eq!(count_words("আমি বাংলায় লিখি।"), 3);
        assert_eq!(count_words("你好世界"), 4);
    }
}
