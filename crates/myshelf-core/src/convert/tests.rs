//! Every format is made here by hand, converted, and read like any other book.

use super::*;
use std::io::Write;

fn put(folder: &str, name: &str, data: &[u8]) -> std::path::PathBuf {
    let path = crate::testing::folder(folder).join(name);
    std::fs::write(&path, data).unwrap();
    path
}
fn zipped(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, data) in files { z.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(data).unwrap(); }
    z.finish().unwrap().into_inner()
}
fn png(shade: u8) -> Vec<u8> {
    let mut out = std::io::Cursor::new(Vec::new());
    image::GrayImage::from_fn(40, 60, |x, y| image::Luma([(x * 5 + y) as u8 ^ shade])).write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}
/// The library's view, and all pages of the EPUB as one text.
fn made(path: &std::path::Path, format: &str) -> (BookInfo, String) {
    let info = info(path, format, true);
    assert_eq!((info.health, info.reason.as_str(), info.format.as_str()), (Health::Ok, "", format));
    let data = convert(path, format).unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(data)).unwrap();
    let mut all = String::new();
    for i in 0..zip.len() { let mut f = zip.by_index(i).unwrap(); if f.name().unwrap().contains("html") { std::io::Read::read_to_string(&mut f, &mut all).unwrap(); } }
    (info, all)
}
fn titles(info: &BookInfo) -> Vec<&str> { info.chapters.iter().map(|c| c.title.as_str()).collect() }

#[test]
fn word() {
    let document = r#"<w:document xmlns:w="w" xmlns:a="a" xmlns:r="r"><w:body>
<w:p><w:pPr><w:pStyle w:val="H1"/></w:pPr><w:r><w:t>First Light</w:t></w:r></w:p>
<w:p><w:r><w:t xml:space="preserve">One &lt;two&gt; </w:t></w:r><w:r><w:rPr><w:b/><w:i w:val="0"/></w:rPr><w:t>strong</w:t></w:r><w:del><w:r><w:t>gone</w:t></w:r></w:del><w:r><w:footnoteReference w:id="2"/></w:r></w:p>
<w:p><w:r><w:drawing><a:blip r:embed="p1"/></w:drawing></w:r></w:p>
<w:tbl><w:tr><w:tc><w:p><w:r><w:t>cell</w:t></w:r></w:p></w:tc></w:tr></w:tbl>
<w:p><w:r><w:t>Chapter 2</w:t></w:r></w:p><w:p><w:r><w:t>বাংলা লেখা এখানে।</w:t></w:r></w:p></w:body></w:document>"#;
    let picture = png(0);
    let path = put("convert-docx", "a.docx", &zipped(&[
        ("word/document.xml", document.as_bytes()),
        ("word/styles.xml", br#"<w:styles xmlns:w="w"><w:style w:styleId="H1"><w:name w:val="heading 1"/></w:style></w:styles>"#),
        ("word/_rels/document.xml.rels", br#"<Relationships><Relationship Id="p1" Target="media/a.png"/></Relationships>"#),
        ("word/footnotes.xml", br#"<w:footnotes xmlns:w="w"><w:footnote w:id="2"><w:p><w:r><w:t>the note</w:t></w:r></w:p></w:footnote></w:footnotes>"#),
        ("word/media/a.png", &picture),
        ("docProps/core.xml", br#"<cp:coreProperties xmlns:dc="d" xmlns:cp="c"><dc:title>The Light</dc:title><dc:creator>Ada Moon</dc:creator></cp:coreProperties>"#),
    ]));
    let (info, all) = made(&path, "docx");
    assert_eq!((info.title.as_str(), titles(&info), info.images), ("The Light", vec!["First Light", "Chapter 2"], 1));
    assert_eq!(info.authors, ["Ada Moon"]);
    assert!(all.contains("One &lt;two&gt; <b>strong</b><sup>[1]</sup>") && all.contains("1. the note") && all.contains("<td><p>cell</p></td>") && !all.contains("gone"), "{all}");
    assert!(info.parts.iter().any(|p| p.text.contains("বাংলা লেখা")), "{:?}", info.parts);
}

#[test]
fn open_document() {
    let content = r#"<office:document-content xmlns:office="o" xmlns:text="t" xmlns:style="s" xmlns:fo="f" xmlns:draw="d" xmlns:xlink="x"><office:automatic-styles><style:style style:name="T1"><style:text-properties fo:font-style="italic"/></style:style></office:automatic-styles><office:body><office:text>
<text:h text:outline-level="1">Morning</text:h><text:p>A<text:s text:c="2"/>b <text:span text:style-name="T1">soft</text:span><text:note><text:note-citation>1</text:note-citation><text:note-body><text:p>said so</text:p></text:note-body></text:note></text:p>
<text:list><text:list-item><text:p>point</text:p></text:list-item></text:list><text:p><draw:frame><draw:image xlink:href="Pictures/a.png"/></draw:frame></text:p><text:h text:outline-level="2">Evening</text:h><text:p>End.</text:p></office:text></office:body></office:document-content>"#;
    let path = put("convert-odt", "My File.odt", &zipped(&[("content.xml", content.as_bytes()), ("Pictures/a.png", &png(9))]));
    let (info, all) = made(&path, "odt");
    assert_eq!((info.title.as_str(), titles(&info), info.images), ("My File", vec!["Morning", "Evening"], 1));
    assert!(all.contains("A\u{a0}\u{a0}b <i>soft</i><sup>[1]</sup>") && all.contains("1. said so") && all.contains("<p>point</p>"), "{all}");
}

#[test]
fn rich_text() {
    let hex: String = png(3).iter().map(|b| format!("{b:02x}")).collect();
    let text = format!(r"{{\rtf1\ansi\ansicpg1252\uc1{{\fonttbl{{\f0 Hidden Font;}}}}{{\stylesheet{{\s1 heading 1;}}}}{{\info{{\title Rain}}{{\author Bo Li}}}}
\pard\s1 Clouds\par\pard Caf\'e9 {{\b dark}} \u2453?\u2494?\u2482?\u2494?\emdash x\par{{\*\shppict{{\pict\pngblip {hex}}}}}\par{{\*\secret not shown}}Chapter 2\par More.}}");
    let (info, all) = made(&put("convert-rtf", "r.rtf", text.as_bytes()), "rtf");
    assert_eq!((info.title.as_str(), titles(&info), info.images), ("Rain", vec!["Clouds", "Chapter 2"], 1));
    assert_eq!(info.authors, ["Bo Li"]);
    assert!(all.contains("Café <b>dark</b> কালা—x"), "{all}");
    assert!(!all.contains("Hidden") && !all.contains("not shown"));
}

#[test]
fn old_word() {
    // Two pieces: one byte per letter, then two.
    let (first, second) = ("Chapter 1\rIt was \u{13}HYPERLINK x\u{14}late\u{15}.\r", "Chapter 2\rরাত হলো।\r");
    let second16: Vec<u8> = second.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let mut main = vec![0u8; 1024];
    let (a, b) = (main.len(), main.len() + first.len());
    main.extend(first.bytes());
    main.extend(&second16);
    let (n1, n2) = (first.len() as u32, second.encode_utf16().count() as u32);
    main[0..4].copy_from_slice(&[0xec, 0xa5, 0xc1, 0]);
    main[0x0b] = 2;
    main[0x4c..0x50].copy_from_slice(&(n1 + n2).to_le_bytes());
    let mut list = vec![1, 2, 0, 9, 9, 2];
    list.extend(28u32.to_le_bytes());
    for cp in [0, n1, n1 + n2] { list.extend(cp.to_le_bytes()) }
    for place in [(a as u32 * 2) | 0x4000_0000, b as u32] { list.extend([0, 0]); list.extend(place.to_le_bytes()); list.extend([0, 0]) }
    main[0x1a2..0x1a6].copy_from_slice(&4u32.to_le_bytes());
    main[0x1a6..0x1aa].copy_from_slice(&(list.len() as u32).to_le_bytes());
    let path = crate::testing::folder("convert-doc").join("old.doc");
    let mut file = cfb::create(&path).unwrap();
    file.create_stream("/WordDocument").unwrap().write_all(&main).unwrap();
    file.create_stream("/1Table").unwrap().write_all(&[&[0; 4][..], &list].concat()).unwrap();
    file.flush().unwrap();
    drop(file);
    assert_eq!(crate::reader::sniff(&path).unwrap(), "doc");
    let (info, all) = made(&path, "doc");
    assert_eq!((info.title.as_str(), titles(&info)), ("old", vec!["Chapter 1", "Chapter 2"]));
    assert!(all.contains("<p>It was late.</p>") && all.contains("রাত হলো।") && !all.contains("HYPERLINK"), "{all}");
}

#[test]
fn text_files() {
    let wrapped = "Chapter 1\n\nThe river was wide and the boat was small, so that everyone had to\nsit still until the other side came into sight at last, near noon.\n\nA second paragraph that is also long enough to be broken in the file\nby the program that saved it many years ago for a narrow screen.\n\nChapter 2\n\n3 apples lay there.\n";
    let (info, all) = made(&put("convert-txt", "Boat.txt", wrapped.as_bytes()), "txt");
    assert_eq!(titles(&info), ["Chapter 1", "Chapter 2"]);
    assert!(all.contains("had to sit still until") && all.contains("<p>3 apples lay there.</p>"), "{all}");
    let bangla = "অধ্যায় ১\nসে এলো।\nঅধ্যায় ২\nসে গেল।";
    let (info, _) = made(&put("convert-txt", "b.txt", bangla.as_bytes()), "txt");
    assert_eq!(info.chapters.iter().map(|c| c.number).collect::<Vec<_>>(), [Some(1), Some(2)]);
    let old = encoding_rs::GBK.encode("第一章 开始\n他慢慢地走过了那座很长很长的石桥，然后在河边停了下来。\n第二章 结束\n天黑了，大家都回家去了。").0.into_owned();
    let (_, all) = made(&put("convert-txt", "c.txt", &old), "txt");
    assert!(all.contains("石桥"), "{all}");
}

#[test]
fn markdown_and_web_pages() {
    let folder = crate::testing::folder("convert-md");
    std::fs::write(folder.join("p.png"), png(1)).unwrap();
    std::fs::write(folder.join("n.md"), "---\ntitle: \"Notes\"\nauthor: Me\n---\n# Start\n\nHi *there* <script>bad()</script>\n\n![x](p.png) ![y](../../secret.png)\n\n## Next `one`\n\n- a\n- b\n").unwrap();
    let (info, all) = made(&folder.join("n.md"), "md");
    assert_eq!((info.title.as_str(), titles(&info), info.images), ("Notes", vec!["Start", "Next one"], 1));
    assert!(all.contains("<em>there</em>") && !all.contains("<script") && all.contains("<li>a</li>"), "{all}");
    let page = encoding_rs::WINDOWS_1252.encode("<html><head><meta charset=\"windows-1252\"><title>Café</title></head><body><p>été</p><img src='p.png'></body></html>").0.into_owned();
    std::fs::write(folder.join("w.html"), page).unwrap();
    let (info, all) = made(&folder.join("w.html"), "html");
    assert_eq!((info.title.as_str(), info.images), ("Café", 1));
    assert!(all.contains("été") && all.contains("charset=\"utf-8\"") && all.contains("src='../images/1.png'"), "{all}");
}

#[test]
fn the_first_chapter_is_not_the_title_of_a_markdown_book() {
    let title = |text: &str| made(&put("convert-md-title", "n.md", text.as_bytes()), "md").0.title;
    assert_eq!(title("# The Lamp\n\n## Chapter 1\n\na\n\n## Chapter 2\n\nb\n"), "The Lamp");
    assert_eq!(title("# Chapter 1\n\na\n\n# Chapter 2\n\nb\n"), "n", "then the file name counts");
    assert_eq!(title("# Dawn\n\na\n\n# Dusk\n\nb\n"), "n", "several of them are chapters");
    assert_eq!(title("# Chapter 1\n\nonly one\n"), "n");
    assert_eq!(title("# 1984\n\n## One\n\na\n"), "1984");
}

#[test]
fn headings_of_a_web_page_are_its_chapters() {
    let page = "<html><head><title>Lamp</title><style>h1 { color: red }</style></head><body><h1 class='t'>The Lamp</h1><!-- <h2>Old</h2> --><h2>One &amp; only</h2><p>a</p><H2 id='second'>Two</H2><p>b</p><script>x = '<h2>No</h2>'</script></body></html>";
    let (info, all) = made(&put("convert-headings", "lamp.html", page.as_bytes()), "html");
    assert_eq!(titles(&info), ["One & only", "Two"], "a single h1 is the name of the book");
    assert_eq!(info.chapters.iter().map(|c| c.place.as_str()).collect::<Vec<_>>(), ["text/1.html#myshelf-1", "text/1.html#second"]);
    assert!(all.contains("<h2 id=\"myshelf-1\">One") && all.contains("<!-- <h2>Old</h2> -->"), "{all}");
    let (info, _) = made(&put("convert-headings", "three.html", b"<h1>Chapter 1</h1>a<h1>Chapter 2</h1>b<h1>Chapter 3</h1>c"), "html");
    assert_eq!(titles(&info), ["Chapter 1", "Chapter 2", "Chapter 3"]);
}

#[test]
fn fiction_book() {
    let code = "iVBORw0KGgo=";
    let book = format!(r##"<?xml version="1.0" encoding="utf-8"?><FictionBook xmlns:l="l"><description><title-info><author><first-name>Ira</first-name><last-name>Sol</last-name></author><book-title>Sands</book-title><lang>en</lang><sequence name="Dunes" number="2"/><coverpage><image l:href="#c"/></coverpage></title-info></description>
<body><section><title><p>Part One</p></title><section><title><p>Chapter 1</p><p>Heat</p></title><p>It is <emphasis>hot</emphasis>.</p><empty-line/></section><section><title><p>Chapter 2</p></title><poem><stanza><v>line</v></stanza></poem></section></section></body><binary id="c" content-type="image/png">{code}</binary></FictionBook>"##);
    for (name, data) in [("a.fb2", book.clone().into_bytes()), ("b.fb2.zip", zipped(&[("x/b.fb2", book.as_bytes())]))] {
        let path = put("convert-fb2", name, &data);
        assert_eq!(crate::reader::sniff(&path).unwrap(), "fb2");
        let (info, all) = made(&path, "fb2");
        assert_eq!((info.title.as_str(), info.series.as_str(), info.series_index), ("Sands", "Dunes", Some(2.0)));
        assert_eq!(info.authors, ["Ira Sol"]);
        assert!(titles(&info).ends_with(&["Chapter 1 Heat", "Chapter 2"]), "{:?}", titles(&info));
        assert!(all.contains("<em>hot</em>") && all.contains("<p>line</p>"));
    }
}

#[test]
fn comics_in_a_rar() {
    for version in [rars::ArchiveVersion::Rar29, rars::ArchiveVersion::Rar50] {
        let mut b = rars::Builder::new(version).compression_level(Some(3));
        for n in [10, 2, 1] { b.add_bytes(format!("pages/p{n}.png").into_bytes(), png(n), None, None).unwrap() }
        b.add_bytes(b"../../evil.txt".to_vec(), b"no".to_vec(), None, None).or_else(|_| b.add_bytes(b"note.txt".to_vec(), b"no".to_vec(), None, None)).unwrap();
        let path = crate::testing::folder("convert-cbr").join("c.cbr");
        b.write_to_path(&path, None).unwrap();
        assert_eq!(crate::reader::sniff(&path).unwrap(), "cbr");
        let info = info(&path, "cbr", false);
        assert_eq!((info.health, info.pages, info.has_cover), (Health::Ok, Some(3), true), "{}", info.reason);
        let data = convert(&path, "cbr").unwrap();
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(data)).unwrap();
        let mut first = Vec::new();
        std::io::Read::read_to_end(&mut zip.by_name("00002.png").unwrap(), &mut first).unwrap();
        assert_eq!((zip.len(), first), (3, png(2)));
    }
    let path = put("convert-cbz", "c.cbz", &zipped(&[("2.png", &png(2)), ("1.png", &png(1))]));
    assert_eq!(info(&path, "cbz", false).pages, Some(2));
}

#[test]
fn djvu() {
    use djvu_rs::djvu_encode::PageEncoder;
    use djvu_rs::text::{Rect, TextLayer, TextZone, TextZoneKind};
    let mut page = djvu_rs::Pixmap::white(200, 300);
    for y in 100..140 { for x in 20..180 { page.set_rgb(x, y, 0, 0, 0) } }
    let word = |x, text: &str| TextZone { kind: TextZoneKind::Word, rect: Rect { x, y: 100, width: 70, height: 20 }, text: text.into(), children: vec![] };
    let zone = TextZone { kind: TextZoneKind::Page, rect: Rect { x: 0, y: 0, width: 200, height: 300 }, text: String::new(), children: (0..20).map(|i| word(20 + i, if i % 2 == 0 { "Quiet" } else { "harbour" })).collect() };
    let data = PageEncoder::from_pixmap(&page).with_dpi(100).with_text_layer(TextLayer { text: "Quiet harbour".into(), zones: vec![zone] }).encode().unwrap();
    let path = put("convert-djvu", "h.djvu", &data);
    assert_eq!(crate::reader::sniff(&path).unwrap(), "djvu");
    let info = info(&path, "djvu", true);
    assert_eq!((info.health, info.pages, info.words, info.has_cover, info.scanned), (Health::Ok, Some(1), 2, true, false), "{}", info.reason);
    let pdf = put("convert-djvu-pdf", "h.pdf", &convert(&path, "djvu").unwrap());
    let read = crate::pdf_book::read(&pdf, std::time::Duration::from_secs(10), true);
    assert_eq!((read.health, read.pages), (Health::Ok, Some(1)));
    assert!(!read.parts.is_empty() && read.parts[0].text.contains("Quiet\nharbour"), "{:?} {}", read.parts, String::from_utf8_lossy(&std::fs::read(&pdf).unwrap()).chars().filter(|c| !c.is_control() || *c == '\n').take(3000).collect::<String>());
}

/// Needs a CHM file, which this program cannot make. Windows has some.
/// cargo test --release chm -- --ignored
#[test]
#[ignore = "needs a help file of Windows"]
fn help_file_of_windows() {
    let path = std::path::Path::new(r"C:\Windows\Help\mui\0409\odbcjet.chm");
    let (info, all) = made(path, "chm");
    println!("{} pages: {:?}", info.chapters.len(), &titles(&info)[..5.min(info.chapters.len())]);
    assert!(info.chapters.len() > 5 && info.words > 500 && all.to_lowercase().contains("<body"));
}

#[test]
fn damaged_files_give_a_message() {
    for (name, format) in [("a.docx", "docx"), ("a.odt", "odt"), ("a.rtf", "rtf"), ("a.doc", "doc"), ("a.chm", "chm"), ("a.fb2", "fb2"), ("a.cbr", "cbr"), ("a.djvu", "djvu"), ("a.cbz", "cbz")] {
        for data in [&b""[..], b"nonsense nonsense nonsense", b"PK\x03\x04\0\0\0", b"Rar!\x1a\x07\x00xxxxxxxxxxxxxxxx", b"AT&TFORM\0\0\0\x10DJVUINFO", b"ITSF\x03\0\0\0\x60\0\0\0"] {
            let info = info(&put("convert-bad", name, data), format, true);
            assert!(info.health == Health::Damaged && !info.reason.is_empty(), "{format} {data:?} {info:?}");
        }
    }
}
