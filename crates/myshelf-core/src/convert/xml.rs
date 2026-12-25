//! An XML file as a small tree. Names are without their prefix: "w:p" is "p".

use quick_xml::events::{BytesStart, Event};

pub enum Child { Node(Node), Text(String) }

#[derive(Default)]
pub struct Node { pub name: String, attributes: Vec<(String, String)>, pub children: Vec<Child> }

impl Node {
    pub fn get(&self, name: &str) -> &str { self.attributes.iter().find(|a| a.0 == name).map_or("", |a| a.1.as_str()) }
    pub fn nodes(&self) -> impl Iterator<Item = &Node> { self.children.iter().filter_map(|c| match c { Child::Node(n) => Some(n), Child::Text(_) => None }) }
    pub fn child(&self, name: &str) -> Option<&Node> { self.nodes().find(|n| n.name == name) }
    pub fn at(&self, path: &[&str]) -> Option<&Node> { path.iter().try_fold(self, |n, name| n.child(name)) }
    /// The first one anywhere below.
    pub fn find(&self, name: &str) -> Option<&Node> { self.nodes().find_map(|n| if n.name == name { Some(n) } else { n.find(name) }) }
    pub fn all<'a>(&'a self, name: &str, out: &mut Vec<&'a Node>) { for n in self.nodes() { if n.name == name { out.push(n) } n.all(name, out) } }
    /// The rows of a table, but not those of a table inside it.
    pub fn rows<'a>(&'a self, out: &mut Vec<&'a Node>) { for n in self.nodes() { match n.name.as_str() { "table-row" => out.push(n), "table" => {} _ => n.rows(out) } } }
    pub fn text(&self) -> String {
        let mut out = String::new();
        fn walk(n: &Node, out: &mut String) { for c in &n.children { match c { Child::Text(t) => out.push_str(t), Child::Node(n) => walk(n, out) } } }
        walk(self, &mut out);
        out
    }
}

fn open(tag: &BytesStart) -> Node {
    let local = |n: &[u8]| { let n = String::from_utf8_lossy(n).into_owned(); n.rsplit_once(':').map(|x| x.1.to_string()).unwrap_or(n) };
    Node {
        name: local(tag.name().as_ref()),
        attributes: tag.attributes().with_checks(false).flatten().map(|a| (local(a.key.as_ref()), crate::html::decode_entities(&String::from_utf8_lossy(&a.value)))).collect(),
        children: Vec::new(),
    }
}

/// Damaged files give what could be read. Trees that are deeper than any document give an error.
pub fn tree(xml: &str) -> Result<Node, String> {
    let mut reader = quick_xml::Reader::from_str(xml);
    reader.config_mut().check_end_names = false;
    reader.config_mut().allow_unmatched_ends = true;
    let mut stack = vec![Node::default()];
    fn put(stack: &mut [Node], child: Child) { if let Some(n) = stack.last_mut() { n.children.push(child) } }
    let close = |stack: &mut Vec<Node>| if stack.len() > 1 { if let Some(n) = stack.pop() { put(stack, Child::Node(n)) } };
    let mut count = 0;
    loop {
        let event = reader.read_event();
        if !matches!(event, Ok(Event::End(_))) { count += 1 }
        if count > super::ELEMENTS { return Err(super::TOO_LONG.into()) }
        match event {
            Ok(Event::Start(tag)) => { if stack.len() > 250 { return Err("The file is damaged".into()) } stack.push(open(&tag)) }
            Ok(Event::Empty(tag)) => { let n = open(&tag); put(&mut stack, Child::Node(n)) }
            Ok(Event::End(_)) => close(&mut stack),
            Ok(Event::Text(t)) => put(&mut stack, Child::Text(crate::html::decode_entities(&String::from_utf8_lossy(&t)))),
            Ok(Event::CData(t)) => put(&mut stack, Child::Text(String::from_utf8_lossy(&t).into_owned())),
            Ok(Event::GeneralRef(r)) => put(&mut stack, Child::Text(crate::html::decode_entities(&format!("&{};", String::from_utf8_lossy(&r))))),
            Ok(Event::Eof) | Err(_) => break,
            Ok(_) => {}
        }
    }
    while stack.len() > 1 { close(&mut stack) }
    stack.pop().ok_or_else(|| "The file is damaged".into())
}

/// The parts of a DOCX or ODT file.
pub struct Parts { zip: zip::ZipArchive<std::io::BufReader<std::fs::File>>, left: u64 }

impl Parts {
    pub fn open(path: &std::path::Path) -> Result<Self, String> {
        let file = std::fs::File::open(path).map_err(|e| format!("The file cannot be opened: {e}"))?;
        Ok(Parts { zip: zip::ZipArchive::new(std::io::BufReader::new(file)).map_err(|_| "The file is damaged")?, left: super::UNPACKED })
    }
    pub fn read(&mut self, name: &str) -> Option<Vec<u8>> {
        use std::io::Read;
        let mut data = Vec::new();
        self.zip.by_name(name).ok()?.take(self.left + 1).read_to_end(&mut data).ok()?;
        self.left = self.left.checked_sub(data.len() as u64)?;
        Some(data)
    }
    pub fn tree(&mut self, name: &str) -> Option<Node> { tree(&crate::html::decode_bytes(&self.read(name).filter(|d| d.len() <= super::TEXT)?)).ok() }
}
