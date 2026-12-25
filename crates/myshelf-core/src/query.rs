//! Everything the library screen asks for. The database counts and sorts; only the visible rows leave it.

use crate::db::{setting, text, Result};
use crate::names::{author_key, fold};
use rusqlite::functions::FunctionFlags;
use rusqlite::types::Value;
use rusqlite::{params_from_iter, Connection};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// "Chapter 2" before "Chapter 10".
pub fn natural(a: &str, b: &str) -> Ordering {
    let (mut x, mut y) = (a.chars().peekable(), b.chars().peekable());
    let number = |it: &mut std::iter::Peekable<std::str::Chars>| { let mut n = 0u128; while let Some(d) = it.peek().and_then(|c| c.to_digit(10)) { n = n.saturating_mul(10).saturating_add(d as u128); it.next(); } n };
    loop {
        match (x.peek().copied(), y.peek().copied()) {
            (None, None) => return a.cmp(b),
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(c), Some(d)) if c.is_ascii_digit() && d.is_ascii_digit() => match number(&mut x).cmp(&number(&mut y)) { Ordering::Equal => {} other => return other },
            (Some(c), Some(d)) => {
                let same = c == d || c.to_lowercase().eq(d.to_lowercase());
                if !same { return c.to_lowercase().cmp(d.to_lowercase()) }
                x.next(); y.next();
            }
        }
    }
}

/// Adds the sort order and the pattern search to a connection.
pub fn prepare(db: &Connection) -> rusqlite::Result<()> {
    db.create_collation("BYNUMBER", natural)?;
    db.create_scalar_function("matches", 2, FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC, |ctx| {
        let pattern: std::sync::Arc<regex::Regex> = ctx.get_or_create_aux(0, |v| -> std::result::Result<_, Box<dyn std::error::Error + Send + Sync>> {
            Ok(regex::RegexBuilder::new(v.as_str()?).case_insensitive(true).size_limit(1 << 20).build()?)
        })?;
        Ok(pattern.is_match(ctx.get_raw(1).as_str().unwrap_or("")))
    })
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Rule { pub field: String, pub op: String, pub value: serde_json::Value }

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct View {
    /// "", "epub", "pdf" or "other".
    pub tab: String,
    pub search: String,
    pub rules: Vec<Rule>,
    /// One matching rule is enough.
    pub any: bool,
    /// Up to three groupings, for example ["format", "author"].
    pub groups: Vec<String>,
    /// The opened group on each level.
    pub path: Vec<String>,
    /// Several sort keys in order. "-size" means the largest first.
    pub sort: Vec<String>,
    /// One card for all copies of a book, instead of one per file.
    pub stack: bool,
    pub hide_deleted: bool,
    pub show_hidden: bool,
    /// For "similar": 0.7 to 1.
    pub strict: f64,
    pub group_sort: String,
}

pub const GROUPINGS: &[&str] = &["format", "author", "size", "chapters", "parts", "name", "similar", "book", "series", "folder", "location", "status", "mine", "tag", "collection", "subject", "publisher", "language", "pages", "added", "media", "rating", "quality"];

#[derive(Default)]
struct Sql { joins: Vec<String>, wheres: Vec<String>, values: Vec<Value> }

const FROM: &str = "FROM files f JOIN roots r ON r.id = f.root LEFT JOIN contents c ON c.id = f.content LEFT JOIN progress p ON p.content = c.id";

pub fn ranges(db: &Connection, name: &str) -> Vec<f64> {
    let own = setting(db, &format!("ranges_{name}")).and_then(|v| serde_json::from_str::<Vec<f64>>(&v).ok()).filter(|v| !v.is_empty() && v.windows(2).all(|w| w[0] < w[1]));
    own.unwrap_or_else(|| match name { "size" => vec![1.0, 5.0, 20.0, 100.0, 500.0], "chapters" => vec![10.0, 50.0, 200.0, 500.0, 1000.0], _ => vec![50.0, 200.0, 500.0, 1000.0] })
}

fn cases(expression: &str, limits: &[f64], scale: f64, include: bool) -> String {
    let sign = if include { "<=" } else { "<" };
    let parts: String = limits.iter().enumerate().map(|(i, l)| format!(" WHEN {expression} {sign} {} THEN {}", l * scale, i + 1)).collect();
    format!("CASE{parts} ELSE {} END", limits.len() + 1)
}

/// (key, label) of a grouping. The label may be empty: then the screen makes one from the key.
fn grouping(db: &Connection, view: &View, name: &str, sql: &mut Sql) -> Result<(String, String)> {
    let same = |s: &str| (s.to_string(), "''".to_string());
    let tag = |kind: &str, sql: &mut Sql| { sql.joins.push(format!("LEFT JOIN tags t_{kind} ON t_{kind}.content = c.id AND t_{kind}.kind = '{kind}'")); let e = format!("coalesce(t_{kind}.name, '')"); (e.clone(), e) };
    Ok(match name {
        "format" => same("coalesce(nullif(c.format, ''), f.ext)"),
        "author" => {
            sql.joins.push("LEFT JOIN content_authors ca ON ca.content = c.id LEFT JOIN authors a ON a.id = ca.author".into());
            ("coalesce(a.key, '')".into(), "coalesce(max(a.name), '')".into())
        }
        "size" => same(&cases("f.size", &ranges(db, "size"), 1048576.0, false)),
        "chapters" => same(&format!("CASE WHEN coalesce(c.chapters, 0) = 0 THEN 0 ELSE {} END", cases("c.chapters", &ranges(db, "chapters"), 1.0, true))),
        "pages" => same(&format!("CASE WHEN coalesce(c.pages, c.characters / 1500, 0) = 0 THEN 0 ELSE {} END", cases("coalesce(c.pages, c.characters / 1500)", &ranges(db, "pages"), 1.0, true))),
        "parts" => {
            sql.wheres.push("c.id IN (SELECT a FROM matches WHERE level = 'part' AND decision IS NOT 'not' UNION SELECT b FROM matches WHERE level = 'part' AND decision IS NOT 'not')".into());
            ("c.title_key".into(), "min(c.title)".into())
        }
        "name" => ("coalesce(nullif(c.title_key, ''), f.guess_key)".into(), "coalesce(min(nullif(c.title, '')), min(f.guess_title))".into()),
        "similar" => {
            sql.joins.push("JOIN json_each(?) sim ON json_extract(sim.value, '$[0]') = c.id".into());
            sql.values.push(Value::Text(similar(db, if view.strict > 0.0 { view.strict } else { 0.9 })?));
            ("json_extract(sim.value, '$[1]')".into(), "min(c.title)".into())
        }
        "book" => ("coalesce(c.work, -f.id)".into(), "coalesce((SELECT m.title FROM works w JOIN contents m ON m.id = w.main_content WHERE w.id = c.work), min(f.guess_title))".into()),
        "series" => {
            sql.wheres.push("(c.series <> '' OR c.volume IS NOT NULL)".into());
            ("c.series_key".into(), "coalesce(max(nullif(c.series, '')), min(c.title))".into())
        }
        "folder" => ("f.root || ':' || f.folder".into(), "r.path || CASE f.folder WHEN '' THEN '' ELSE '/' || f.folder END".into()),
        "location" => same("CASE WHEN r.state <> 'connected' THEN 'away' WHEN r.removable THEN 'drive' ELSE 'here' END"),
        "status" => same("coalesce(p.status, '')"),
        "mine" => tag("group", sql),
        "tag" | "collection" | "subject" => tag(name, sql),
        "publisher" => { let e = "coalesce(c.publisher, '')"; (e.into(), e.into()) }
        "language" => same("coalesce(c.language, '')"),
        "added" => same("strftime('%Y-%m', f.added / 1000, 'unixepoch', 'localtime')"),
        "media" => same("CASE WHEN c.has_video THEN 'video' WHEN c.has_audio THEN 'audio' ELSE '' END"),
        "rating" => same("coalesce(c.rating, 0)"),
        "quality" => same("coalesce(c.quality, '')"),
        // One of my own columns: "column:Genre".
        _ if name.starts_with("column:") => {
            let start = format!("{}: ", &name[7..]);
            let t = format!("own{}", sql.joins.len());
            sql.joins.push(format!("LEFT JOIN tags {t} ON {t}.content = c.id AND {t}.kind = 'column' AND substr({t}.name, 1, {}) = ?", start.chars().count()));
            let e = format!("coalesce(substr({t}.name, {}), '')", start.chars().count() + 1);
            sql.values.push(Value::Text(start));
            (e.clone(), e)
        }
        _ => return Err(format!("Unknown grouping: {name}")),
    })
}

/// Books whose names and covers are both similar, as [[content, group], ...].
fn similar(db: &Connection, strict: f64) -> Result<String> {
    let mut parent: std::collections::HashMap<i64, i64> = Default::default();
    fn find(p: &mut std::collections::HashMap<i64, i64>, mut x: i64) -> i64 { loop { let up = *p.entry(x).or_insert(x); if up == x { return x } let top = p[&up]; p.insert(x, top); x = top } }
    let mut pairs = db.prepare_cached("SELECT a, b FROM matches WHERE look >= ? AND decision IS NOT 'not'").map_err(text)?;
    for row in pairs.query_map([strict], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))).map_err(text)? {
        let (a, b) = row.map_err(text)?;
        let (x, y) = (find(&mut parent, a), find(&mut parent, b));
        parent.insert(x.max(y), x.min(y));
    }
    let ids: Vec<i64> = parent.keys().copied().collect();
    let list: Vec<(i64, i64)> = ids.into_iter().map(|i| (i, find(&mut parent, i))).collect();
    serde_json::to_string(&list).map_err(text)
}

const STACKED: &str = "f.id = coalesce((SELECT x.id FROM contents k JOIN files x ON x.content = k.id AND x.removed IS NULL JOIN roots rx ON rx.id = x.root LEFT JOIN works w ON w.id = k.work WHERE k.work = c.work ORDER BY x.state = 'present' DESC, rx.state = 'connected' DESC, k.id = w.main_content DESC, rx.removable, x.id LIMIT 1), f.id)";

fn base(db: &Connection, view: &View, levels: usize) -> Result<(Sql, Vec<(String, String)>)> {
    let mut sql = Sql::default();
    let mut keys = Vec::new();
    // Values of joins come first in the text, so groupings are added before conditions.
    for name in view.groups.iter().take(levels) { keys.push(grouping(db, view, name, &mut sql)?) }
    for (i, key) in view.path.iter().enumerate().take(levels) {
        let Some(k) = keys.get(i) else { break };
        // "Novels" also contains "Novels/Fantasy".
        if view.groups[i] == "mine" && !key.is_empty() {
            sql.wheres.push(format!("({} = ? OR substr({}, 1, ?) = ?)", k.0, k.0));
            sql.values.extend([Value::Text(key.clone()), Value::Integer(key.chars().count() as i64 + 1), Value::Text(format!("{key}/"))]);
        } else {
            sql.wheres.push(format!("CAST({} AS TEXT) = ?", k.0));
            sql.values.push(Value::Text(key.clone()));
        }
    }
    sql.wheres.push("f.removed IS NULL".into());
    if view.hide_deleted { sql.wheres.push("f.state = 'present'".into()) }
    if !view.show_hidden { sql.wheres.push("f.hidden = 0".into()) }
    let format = "coalesce(nullif(c.format, ''), f.ext)";
    match view.tab.as_str() { "" => {} "other" => sql.wheres.push(format!("{format} NOT IN ('epub', 'pdf')")), t => { sql.wheres.push(format!("{format} = ?")); sql.values.push(Value::Text(t.into())) } }
    if view.stack { sql.wheres.push(STACKED.into()) }
    if !view.search.trim().is_empty() {
        let (condition, values) = search(&view.search)?;
        sql.wheres.push(condition);
        sql.values.extend(values);
    }
    let mut rules = Vec::new();
    for rule in &view.rules { let (condition, values) = rule_sql(rule)?; rules.push(condition); sql.values.extend(values) }
    if !rules.is_empty() { sql.wheres.push(format!("({})", rules.join(if view.any { " OR " } else { " AND " }))) }
    Ok((sql, keys))
}

fn like(value: &str) -> String { format!("%{}%", value.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")) }

/// The SQL text for a field that is compared as text or as a number.
fn field(name: &str) -> Option<(&'static str, bool)> {
    Some(match name {
        "title" => ("coalesce(nullif(c.title, ''), f.guess_title)", false), "author" => ("coalesce(c.author, f.guess_author)", false), "series" => ("coalesce(c.series, '')", false),
        "format" => ("coalesce(nullif(c.format, ''), f.ext)", false), "language" | "lang" => ("coalesce(c.language, '')", false), "status" => ("coalesce(p.status, '')", false),
        "folder" => ("r.path || '/' || f.folder", false), "file" => ("f.name", false), "publisher" => ("coalesce(c.publisher, '')", false), "published" | "year" => ("coalesce(c.published, '')", false),
        "health" => ("coalesce(c.health, '')", false), "quality" => ("coalesce(c.quality, '')", false), "state" => ("CASE WHEN f.state = 'present' AND r.state <> 'connected' THEN 'away' ELSE f.state END", false), "badge" => ("f.badge", false), "volume" => ("coalesce(c.volume, '')", false),
        "size" => ("f.size / 1048576.0", true), "chapters" => ("coalesce(c.chapters, 0)", true), "pages" => ("coalesce(c.pages, c.characters / 1500, 0)", true), "words" => ("coalesce(c.words, 0)", true), "images" => ("coalesce(c.images, 0)", true),
        "progress" => ("coalesce(p.fraction, 0) * 100", true), "rating" => ("coalesce(c.rating, 0)", true), "favourite" => ("coalesce(c.favourite, 0)", true), "scanned" => ("coalesce(c.scanned, 0)", true), "video" => ("coalesce(c.has_video, 0)", true), "audio" => ("coalesce(c.has_audio, 0)", true),
        "copies" => ("(SELECT count(*) FROM contents k JOIN files x ON x.content = k.id WHERE k.work = c.work AND x.removed IS NULL AND x.state = 'present')", true),
        "added" => ("f.added", true), "opened" => ("coalesce(p.opened, 0)", true), "deleted" => ("coalesce(f.deleted, 0)", true),
        _ => return None,
    })
}
const TAGGED: &str = "EXISTS (SELECT 1 FROM tags t WHERE t.content = c.id AND t.kind = ? AND ";

fn rule_sql(rule: &Rule) -> Result<(String, Vec<Value>)> {
    let word = match &rule.value { serde_json::Value::String(s) => s.clone(), serde_json::Value::Null => String::new(), v => v.to_string() };
    let negative = rule.op == "not" || rule.op == "lacks";
    if let Some(kind) = match rule.field.as_str() { "tag" | "collection" | "subject" => Some(rule.field.as_str()), "group" | "mine" => Some("group"), _ => None } {
        let (test, value) = if rule.op == "contains" { ("t.name LIKE ? ESCAPE '\\')", like(&word)) } else { ("t.name = ? COLLATE NOCASE)", word) };
        return Ok((format!("{}{TAGGED}{test}", if negative { "NOT " } else { "" }), vec![Value::Text(kind.into()), Value::Text(value)]));
    }
    // #genre:opera looks into my column "Genre", and `column` into all of them.
    if rule.field == "column" || rule.field.starts_with('#') {
        // "_" stays a sign for any letter, so #lent_to finds "Lent to".
        let head = rule.field.strip_prefix('#').map(|name| format!("{}: ", name.replace('\\', "\\\\").replace('%', "\\%"))).unwrap_or_default();
        let end = if rule.op == "contains" || rule.op == "lacks" { like(&word) } else { let w = like(&word); w[1..w.len() - 1].to_string() };
        return Ok((format!("{}{TAGGED}t.name LIKE ? ESCAPE '\\')", if negative { "NOT " } else { "" }), vec![Value::Text("column".into()), Value::Text(format!("{head}{end}"))]));
    }
    let (expression, numeric) = field(&rule.field).ok_or_else(|| format!("Unknown field: {}", rule.field))?;
    if numeric {
        let number = || match &rule.value { serde_json::Value::Bool(b) => Ok(*b as i64 as f64), _ => word.trim().replace(',', ".").parse::<f64>().map_err(|_| format!("\"{word}\" is not a number")) };
        return Ok(match rule.op.as_str() {
            "within" => (format!("{expression} >= ?"), vec![Value::Integer(crate::db::now() - (number()? * 86_400_000.0) as i64)]),
            "before" => (format!("{expression} BETWEEN 1 AND ?"), vec![Value::Integer(crate::db::now() - (number()? * 86_400_000.0) as i64)]),
            "more" => (format!("{expression} >= ?"), vec![Value::Real(number()?)]),
            "less" => (format!("{expression} <= ?"), vec![Value::Real(number()?)]),
            "not" => (format!("{expression} <> ?"), vec![Value::Real(number()?)]),
            _ => (format!("{expression} = ?"), vec![Value::Real(number()?)]),
        });
    }
    Ok(match rule.op.as_str() {
        "contains" | "lacks" => (format!("{expression} {}LIKE ? ESCAPE '\\'", if negative { "NOT " } else { "" }), vec![Value::Text(like(&word))]),
        "pattern" => { check_pattern(&word)?; (format!("matches(?, {expression})"), vec![Value::Text(word)]) }
        "not" => (format!("{expression} <> ? COLLATE NOCASE"), vec![Value::Text(word)]),
        _ => (format!("{expression} = ? COLLATE NOCASE"), vec![Value::Text(word)]),
    })
}

fn check_pattern(p: &str) -> Result<()> { regex::RegexBuilder::new(p).size_limit(1 << 20).build().map(|_| ()).map_err(|_| format!("\"{p}\" is not a valid search pattern")) }

#[derive(Debug, Clone, PartialEq)]
enum Token { Open, Close, And, Or, Not, Word { field: String, text: String, exact: bool, pattern: bool } }

fn tokens(input: &str) -> Vec<Token> {
    let mut out = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() { i += 1; continue }
        if c == '(' || c == ')' { out.push(if c == '(' { Token::Open } else { Token::Close }); i += 1; continue }
        if c == '-' && chars.get(i + 1).is_some_and(|n| !n.is_whitespace()) && (i == 0 || chars[i - 1].is_whitespace() || chars[i - 1] == '(') { out.push(Token::Not); i += 1; continue }
        let mut field_name = String::new();
        if let Some(colon) = chars[i..].iter().position(|c| *c == ':').filter(|p| c == '#' && *p > 1 && !chars[i..i + p].iter().any(|c| c.is_whitespace())) {
            field_name = chars[i..i + colon].iter().collect();
            i += colon + 1;
        } else if let Some(colon) = chars[i..].iter().position(|c| !c.is_alphanumeric()).filter(|p| *p > 0 && chars[i + p] == ':') {
            let name: String = chars[i..i + colon].iter().collect::<String>().to_lowercase();
            if field(&name).is_some() || ["tag", "collection", "subject", "group"].contains(&name.as_str()) { field_name = name; i += colon + 1 }
        }
        let (mut word, mut exact, mut pattern) = (String::new(), false, false);
        if chars.get(i).is_some_and(|q| *q == '"' || *q == '/') {
            let quote = chars[i];
            if let Some(end) = chars[i + 1..].iter().position(|c| *c == quote) { word = chars[i + 1..i + 1 + end].iter().collect(); i += end + 2; exact = quote == '"'; pattern = quote == '/' } else { i += 1 }
        }
        if !exact && !pattern { while i < chars.len() && !chars[i].is_whitespace() && chars[i] != '(' && chars[i] != ')' { word.push(chars[i]); i += 1 } }
        match word.as_str() {
            "" => {}
            "and" | "AND" if !exact && field_name.is_empty() => out.push(Token::And),
            "or" | "OR" if !exact && field_name.is_empty() => out.push(Token::Or),
            "not" | "NOT" if !exact && field_name.is_empty() => out.push(Token::Not),
            _ => out.push(Token::Word { field: field_name, text: word, exact, pattern }),
        }
    }
    out
}

/// `dragon author:"J. K. Rowling" -format:pdf or tag:favourite` as SQL.
fn search(input: &str) -> Result<(String, Vec<Value>)> {
    struct Parser { tokens: Vec<Token>, at: usize, values: Vec<Value> }
    impl Parser {
        fn any(&mut self, depth: usize) -> Result<String> {
            let mut parts = vec![self.all(depth)?];
            while self.tokens.get(self.at) == Some(&Token::Or) { self.at += 1; parts.push(self.all(depth)?) }
            Ok(if parts.len() == 1 { parts.remove(0) } else { format!("({})", parts.join(" OR ")) })
        }
        fn all(&mut self, depth: usize) -> Result<String> {
            let mut parts = Vec::new();
            while let Some(t) = self.tokens.get(self.at) {
                match t { Token::Or | Token::Close => break, Token::And => self.at += 1, _ => parts.push(self.one(depth)?) }
            }
            // An unfinished search ("dragon or") finds what is complete so far.
            Ok(if parts.is_empty() { "0".into() } else { format!("({})", parts.join(" AND ")) })
        }
        fn one(&mut self, depth: usize) -> Result<String> {
            if depth > 20 { return Err("The search has too many brackets".into()) }
            let Some(token) = self.tokens.get(self.at).cloned() else { return Ok("1".into()) };
            self.at += 1;
            match token {
                Token::Not => Ok(format!("NOT {}", self.one(depth + 1)?)),
                Token::Close | Token::And | Token::Or => Ok("1".into()),
                Token::Open => { let inner = self.any(depth + 1)?; if self.tokens.get(self.at) == Some(&Token::Close) { self.at += 1 } Ok(inner) }
                Token::Word { field: name, text: word, exact, pattern } => {
                    if pattern {
                        check_pattern(&word)?;
                        let e = if name.is_empty() { "coalesce(nullif(c.title, ''), f.guess_title) || ' ' || coalesce(c.author, '') || ' ' || f.name" } else { field(&name).ok_or("This field cannot be searched by pattern")?.0 };
                        self.values.push(Value::Text(word));
                        return Ok(format!("matches(?, {e})"));
                    }
                    if ["", "title", "author", "series", "file"].contains(&name.as_str()) {
                        // Only letters and digits go into the full-text query, each word in quotes.
                        let words: Vec<String> = word.split(|c: char| !c.is_alphanumeric() && !is_mark(c)).filter(|w| !w.is_empty()).map(|w| format!("\"{w}\"")).collect();
                        if words.is_empty() { return Ok("1".into()) }
                        let query = if exact { format!("\"{}\"", words.join(" ").replace('"', "")) } else { words.iter().map(|w| format!("{w}*")).collect::<Vec<_>>().join(" ") };
                        self.values.push(Value::Text(if name.is_empty() { query } else { format!("{name} : ({query})") }));
                        return Ok("f.id IN (SELECT rowid FROM search WHERE search MATCH ?)".into());
                    }
                    let numeric = field(&name).is_some_and(|f| f.1);
                    let (op, value) = match word.chars().next() { Some('>') => ("more", word[1..].trim_start_matches('=').to_string()), Some('<') => ("less", word[1..].trim_start_matches('=').to_string()), _ => (if exact || numeric || ["format", "language", "lang"].contains(&name.as_str()) { "is" } else { "contains" }, word) };
                    let (sql, values) = rule_sql(&Rule { field: name, op: op.into(), value: value.into() })?;
                    self.values.extend(values);
                    Ok(sql)
                }
            }
        }
    }
    let mut p = Parser { tokens: tokens(input), at: 0, values: vec![] };
    let mut sql = p.any(0)?;
    while p.at < p.tokens.len() { p.at += 1; if p.at < p.tokens.len() { sql = format!("({sql} AND {})", p.any(0)?) } }
    Ok((sql, p.values))
}
/// Vowel signs of Bangla and other scripts are part of the word.
fn is_mark(c: char) -> bool { matches!(c, '\u{0300}'..='\u{036f}' | '\u{0900}'..='\u{0dff}' | '\u{0610}'..='\u{061a}' | '\u{064b}'..='\u{065f}' | '\u{200c}' | '\u{200d}') }

fn order(sort: &[String]) -> String {
    let mut out: Vec<String> = Vec::new();
    for key in sort.iter().take(6) {
        let (name, down) = match key.strip_prefix('-') { Some(k) => (k, " DESC"), None => (key.as_str(), "") };
        out.push(match name {
            "title" => format!("coalesce(nullif(c.title, ''), f.guess_title) COLLATE BYNUMBER{down}"),
            "author" => format!("coalesce(c.author_key, '') = '', c.author_key{down}"),
            "series" => format!("coalesce(c.series_key, '') = '', c.series_key COLLATE BYNUMBER{down}, c.volume_sort{down}"),
            "volume" => format!("c.volume_sort{down}, c.volume COLLATE BYNUMBER{down}"),
            "format" => format!("coalesce(nullif(c.format, ''), f.ext){down}"),
            "pages" => format!("coalesce(c.pages, c.characters / 1500){down}"), "words" => format!("c.words{down}"), "chapters" => format!("c.chapters{down}"), "first" => format!("c.first_chapter{down}"),
            "size" => format!("f.size{down}"), "added" => format!("f.added{down}"), "opened" => format!("p.opened{down}"), "published" => format!("coalesce(c.published, '') = '', c.published{down}"),
            "progress" => format!("coalesce(p.fraction, 0){down}"), "left" => format!("c.words * (1 - coalesce(p.fraction, 0)){down}"), "rating" => format!("c.rating{down}"), "file" => format!("f.name COLLATE BYNUMBER{down}"), "modified" => format!("f.modified{down}"), "deleted" => format!("f.deleted{down}"),
            "mine" => "coalesce((SELECT cast(t.name AS REAL) FROM tags t WHERE t.content = c.id AND t.kind = 'place'), 1e18)".into(),
            _ => continue,
        });
    }
    out.push("coalesce(nullif(c.title, ''), f.guess_title) COLLATE BYNUMBER, f.id".into());
    out.join(", ")
}

#[derive(Debug, Serialize)]
pub struct Group { pub key: String, pub label: String, pub files: i64, pub books: i64, pub epub: i64, pub pdf: i64, pub size: i64, 
    /// Up to four books: number and when I chose my own cover (0: never).
    pub covers: Vec<(i64, i64)>, pub note: String, pub score: Option<f64> }
#[derive(Debug, Serialize)]
pub struct Page<T> { pub total: i64, pub files: i64, pub rows: Vec<T> }

/// The groups on the next level of the view, without loading their books.
pub fn groups(db: &Connection, view: &View, offset: i64, limit: i64) -> Result<Page<Group>> {
    let level = view.path.len();
    if level >= view.groups.len() || level > 2 { return Err("There is no further grouping".into()) }
    let (sql, keys) = base(db, view, level + 1)?;
    let (key, label) = &keys[level];
    let name = view.groups[level].as_str();
    let format = "coalesce(nullif(c.format, ''), f.ext)";
    let having = if ["similar", "parts"].contains(&name) { " HAVING count(DISTINCT f.id) > 1" } else { "" };
    let inner = format!("SELECT CAST({key} AS TEXT) k, {label} l, count(DISTINCT f.id) n, count(DISTINCT coalesce(c.work, -f.id)) b, count(DISTINCT CASE WHEN {format} = 'epub' THEN f.id END) e, count(DISTINCT CASE WHEN {format} = 'pdf' THEN f.id END) d, sum(f.size) s, max(f.added) t, {key} o {FROM} {} WHERE {} GROUP BY {key}{having}", sql.joins.join(" "), sql.wheres.join(" AND "));
    let order = match view.group_sort.as_str() {
        "count" => "n DESC, l COLLATE BYNUMBER", "size" => "s DESC", "added" => "t DESC",
        _ if ["size", "chapters", "pages"].contains(&name) => "o",
        _ if ["added", "rating"].contains(&name) => "o DESC",
        // Books without the value (no author, no tag) go last.
        _ => "k = '', l COLLATE BYNUMBER, k COLLATE BYNUMBER",
    };
    let mut values = sql.values.clone();
    values.extend([Value::Integer(limit.clamp(1, 500)), Value::Integer(offset.max(0))]);
    let (mut total, mut files) = (0, 0);
    let mut rows: Vec<Group> = db.prepare(&format!("SELECT *, count(*) OVER (), sum(n) OVER () FROM ({inner}) ORDER BY {order} LIMIT ? OFFSET ?")).map_err(text)?
        .query_map(params_from_iter(&values), |r| {
            (total, files) = (r.get(9)?, r.get(10)?);
            Ok(Group { key: r.get(0)?, label: r.get(1)?, files: r.get(2)?, books: r.get(3)?, epub: r.get(4)?, pdf: r.get(5)?, size: r.get(6)?, covers: vec![], note: String::new(), score: None })
        }).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    // Up to four covers for each visible group, all in one question.
    let wanted = serde_json::to_string(&rows.iter().map(|g| &g.key).collect::<Vec<_>>()).map_err(text)?;
    values = sql.values;
    values.push(Value::Text(wanted));
    let mut covers: std::collections::HashMap<String, Vec<(i64, i64)>> = Default::default();
    for row in db.prepare(&format!("SELECT k, i, coalesce((SELECT o.at FROM own_covers o WHERE o.content = i), 0) FROM (SELECT k, i, row_number() OVER (PARTITION BY k ORDER BY i) n FROM (SELECT DISTINCT CAST({key} AS TEXT) k, c.id i {FROM} {} WHERE {} AND (c.has_cover = 1 OR EXISTS (SELECT 1 FROM own_covers o WHERE o.content = c.id))) WHERE k IN (SELECT value FROM json_each(?))) WHERE n <= 4", sql.joins.join(" "), sql.wheres.join(" AND "))).map_err(text)?
        .query_map(params_from_iter(&values), |r| Ok((r.get::<_, String>(0)?, (r.get(1)?, r.get(2)?)))).map_err(text)? { let (k, id) = row.map_err(text)?; covers.entry(k).or_default().push(id) }
    for group in &mut rows {
        let mut inside = view.clone();
        inside.path.push(group.key.clone());
        group.covers = covers.remove(&group.key).unwrap_or_default();
        // "+1 PDF" while only EPUB is shown.
        if !view.tab.is_empty() && ["book", "name", "similar"].contains(&name) {
            inside.tab.clear();
            let (sql, _) = base(db, &inside, level + 1)?;
            (group.epub, group.pdf) = db.prepare(&format!("SELECT count(DISTINCT CASE WHEN {format} = 'epub' THEN f.id END), count(DISTINCT CASE WHEN {format} = 'pdf' THEN f.id END) {FROM} {} WHERE {}", sql.joins.join(" "), sql.wheres.join(" AND "))).map_err(text)?.query_row(params_from_iter(&sql.values), |r| Ok((r.get(0)?, r.get(1)?))).map_err(text)?;
        }
        match name {
            "series" => group.note = missing_volumes(db, &group.key)?,
            "parts" => group.note = missing_parts(db, &group.key)?,
            "name" if group.books > 1 => group.note = "different".into(),
            "similar" => group.score = db.query_row("SELECT min(look) FROM matches WHERE look >= ?2 AND decision IS NOT 'not' AND a IN (SELECT id FROM contents WHERE id = ?1 UNION SELECT b FROM matches WHERE a = ?1 AND look >= ?2)", rusqlite::params![group.key.parse::<i64>().unwrap_or(0), if view.strict > 0.0 { view.strict } else { 0.9 }], |r| r.get(0)).map_err(text)?,
            _ => {}
        }
    }
    Ok(Page { total, files, rows })
}

fn gaps(have: &[(i64, i64)]) -> String {
    let mut next = 1;
    let mut out = Vec::new();
    for (from, to) in have { if *from > next { out.push(if *from - 1 == next { next.to_string() } else { format!("{next}–{}", from - 1) }) } next = next.max(to + 1) }
    out.join(", ")
}
fn missing_volumes(db: &Connection, key: &str) -> Result<String> {
    let have: Vec<(i64, i64)> = db.prepare_cached("SELECT DISTINCT CAST(volume_sort AS INTEGER) FROM contents WHERE series_key = ? AND volume_sort >= 1 ORDER BY 1").map_err(text)?.query_map([key], |r| r.get::<_, i64>(0).map(|v| (v, v))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    Ok(gaps(&have))
}
fn missing_parts(db: &Connection, key: &str) -> Result<String> {
    let have: Vec<(i64, i64)> = db.prepare_cached("SELECT first_chapter, last_chapter FROM contents WHERE title_key = ? AND first_chapter IS NOT NULL ORDER BY 1, 2").map_err(text)?.query_map([key], |r| Ok((r.get(0)?, r.get(1)?))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    Ok(gaps(&have))
}

#[derive(Debug, Clone, Serialize)]
pub struct Row {
    pub file: i64, pub content: Option<i64>, pub work: Option<i64>, pub title: String, pub guessed: bool, pub author: String, pub series: String, pub volume: Option<String>, pub format: String, pub language: String,
    pub name: String, pub folder: String, pub size: i64, pub added: i64, pub pages: Option<i64>, pub estimated_pages: i64, pub words: i64, pub chapters: i64, pub first: Option<i64>, pub last: Option<i64>, pub images: i64, pub scanned: bool, pub media: bool,
    /// "present", "deleted", "away" (drive not connected) or "online".
    pub state: String, pub deleted: Option<i64>, pub removable: bool, pub badge: String, pub health: String, pub problem: String, pub has_cover: bool,
    pub fraction: f64, pub chapter: Option<i64>, pub read: i64, pub status: String, pub opened: Option<i64>, pub favourite: bool, pub rating: Option<i64>, pub quality: String,
    /// Files in the same group, files with exactly the same bytes, and matches I have not confirmed yet.
    pub copies: i64, pub identical: i64, pub possible: i64, pub hidden: bool, pub book_key: Option<String>,
    /// When I chose my own picture for the cover. 0: never.
    pub own_cover: i64,
}

const COLUMNS: &str = "f.id, c.id, c.work, coalesce(nullif(c.title, ''), f.guess_title), coalesce(c.title_guessed, 1), coalesce(c.author, f.guess_author), coalesce(c.series, ''), c.volume, coalesce(nullif(c.format, ''), f.ext), coalesce(c.language, ''),
    f.name, r.path || CASE f.folder WHEN '' THEN '' ELSE '/' || f.folder END, f.size, f.added, c.pages, coalesce((c.characters + 1499) / 1500, 0), coalesce(c.words, 0), coalesce(c.chapters, 0), c.first_chapter, c.last_chapter, coalesce(c.images, 0), coalesce(c.scanned, 0), coalesce(c.has_audio OR c.has_video, 0),
    CASE WHEN f.state = 'deleted' THEN 'deleted' WHEN r.state <> 'connected' THEN 'away' WHEN f.online_only THEN 'online' ELSE 'present' END, f.deleted, r.removable, f.badge, coalesce(c.health, 'waiting'), coalesce(nullif(f.problem, ''), c.reason, ''), coalesce(c.has_cover, 0),
    coalesce(p.fraction, 0), p.chapter, (SELECT count(*) FROM chapter_reads x WHERE x.content = c.id AND x.read = 1), coalesce(p.status, ''), p.opened, coalesce(c.favourite, 0), c.rating, coalesce(c.quality, ''),
    (SELECT count(*) FROM contents k JOIN files x ON x.content = k.id WHERE k.work = c.work AND x.removed IS NULL), (SELECT count(*) FROM files x WHERE x.content = c.id AND x.removed IS NULL),
    (SELECT count(*) FROM matches m WHERE m.level = 'possible' AND m.decision IS NULL AND (m.a = c.id OR m.b = c.id)), f.hidden, c.book_key, coalesce((SELECT o.at FROM own_covers o WHERE o.content = c.id), 0)";

fn row(r: &rusqlite::Row) -> rusqlite::Result<Row> {
    Ok(Row {
        file: r.get(0)?, content: r.get(1)?, work: r.get(2)?, title: r.get(3)?, guessed: r.get(4)?, author: r.get(5)?, series: r.get(6)?, volume: r.get(7)?, format: r.get(8)?, language: r.get(9)?, name: r.get(10)?, folder: r.get(11)?, size: r.get(12)?, added: r.get(13)?,
        pages: r.get(14)?, estimated_pages: r.get(15)?, words: r.get(16)?, chapters: r.get(17)?, first: r.get(18)?, last: r.get(19)?, images: r.get(20)?, scanned: r.get(21)?, media: r.get(22)?, state: r.get(23)?, deleted: r.get(24)?, removable: r.get(25)?, badge: r.get(26)?, health: r.get(27)?, problem: r.get(28)?, has_cover: r.get(29)?,
        fraction: r.get(30)?, chapter: r.get(31)?, read: r.get(32)?, status: r.get(33)?, opened: r.get(34)?, favourite: r.get(35)?, rating: r.get(36)?, quality: r.get(37)?, copies: r.get(38)?, identical: r.get(39)?, possible: r.get(40)?, hidden: r.get(41)?, book_key: r.get(42)?, own_cover: r.get(43)?,
    })
}

pub fn rows(db: &Connection, view: &View, offset: i64, limit: i64) -> Result<Page<Row>> {
    let (sql, _) = base(db, view, view.path.len())?;
    let (joins, wheres) = (sql.joins.join(" "), sql.wheres.join(" AND "));
    let total = db.prepare(&format!("SELECT count(DISTINCT f.id) {FROM} {joins} WHERE {wheres}")).map_err(text)?.query_row(params_from_iter(&sql.values), |r| r.get(0)).map_err(text)?;
    let mut values = sql.values;
    values.extend([Value::Integer(limit.clamp(1, 500)), Value::Integer(offset.max(0))]);
    // First only the numbers of the visible files, then their details.
    let ids: Vec<i64> = db.prepare(&format!("SELECT f.id {FROM} {joins} WHERE {wheres} GROUP BY f.id ORDER BY {} LIMIT ? OFFSET ?", order(&view.sort))).map_err(text)?.query_map(params_from_iter(&values), |r| r.get(0)).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    Ok(Page { total, files: total, rows: files(db, &ids)? })
}

/// Details of single files, in the given order.
pub fn files(db: &Connection, ids: &[i64]) -> Result<Vec<Row>> {
    let mut find = db.prepare_cached(&format!("SELECT {COLUMNS} {FROM} WHERE f.id = ?")).map_err(text)?;
    let mut out = Vec::with_capacity(ids.len());
    for id in ids { for r in find.query_map([id], row).map_err(text)? { out.push(r.map_err(text)?) } }
    Ok(out)
}

/// All file numbers of a view, for "select all".
pub fn all_ids(db: &Connection, view: &View) -> Result<Vec<i64>> {
    let (sql, _) = base(db, view, view.path.len())?;
    let list = db.prepare(&format!("SELECT DISTINCT f.id {FROM} {} WHERE {}", sql.joins.join(" "), sql.wheres.join(" AND "))).map_err(text)?.query_map(params_from_iter(&sql.values), |r| r.get(0)).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text);
    list
}

pub fn files_of_work(db: &Connection, work: i64) -> Result<Vec<Row>> {
    let ids: Vec<i64> = db.prepare_cached("SELECT f.id FROM files f JOIN contents c ON c.id = f.content JOIN works w ON w.id = c.work WHERE c.work = ? AND f.removed IS NULL ORDER BY c.id = w.main_content DESC, c.chapters DESC, c.words DESC, f.id").map_err(text)?.query_map([work], |r| r.get(0)).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    files(db, &ids)
}

#[derive(Debug, Serialize)]
pub struct Tabs { pub all: i64, pub epub: i64, pub pdf: i64, pub other: i64, pub size: i64, pub waiting: i64, pub problems: i64, pub deleted: i64, pub unseen: i64, pub possible: i64 }
pub fn tabs(db: &Connection) -> Result<Tabs> {
    let one = |sql: &str| db.prepare_cached(sql).map_err(text)?.query_row([], |r| r.get::<_, i64>(0)).map_err(text);
    let format = |f: &str| one(&format!("SELECT count(*) FROM files f LEFT JOIN contents c ON c.id = f.content WHERE f.removed IS NULL AND f.hidden = 0 AND coalesce(nullif(c.format, ''), f.ext) {f}"));
    Ok(Tabs {
        all: format("<> '?'")?, epub: format("= 'epub'")?, pdf: format("= 'pdf'")?, other: format("NOT IN ('epub', 'pdf')")?, size: one("SELECT coalesce(sum(size), 0) FROM files WHERE state = 'present' AND removed IS NULL")?,
        waiting: one("SELECT count(*) FROM files WHERE state = 'present' AND online_only = 0 AND (content IS NULL OR stale = 1)")?,
        problems: one("SELECT count(*) FROM files f LEFT JOIN contents c ON c.id = f.content WHERE f.removed IS NULL AND (f.problem <> '' OR c.health <> 'ok')")?,
        deleted: one("SELECT count(*) FROM files WHERE state = 'deleted' AND removed IS NULL")?, unseen: one("SELECT count(*) FROM changes WHERE seen = 0 AND kind <> 'scanned'")?,
        possible: one("SELECT count(*) FROM matches WHERE level = 'possible' AND decision IS NULL")?,
    })
}

/// Suggestions while typing in tag, author or group fields.
pub fn names(db: &Connection, kind: &str) -> Result<Vec<(String, i64)>> {
    let list = db.prepare_cached("SELECT name, count(*) FROM tags WHERE kind = ? GROUP BY name ORDER BY name COLLATE NOCASE LIMIT 2000").map_err(text)?.query_map([kind], |r| Ok((r.get(0)?, r.get(1)?))).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text);
    list
}

/// Two spellings that the app did not recognise as one author.
pub fn merge_authors(db: &mut Connection, from: &str, to: &str) -> Result<()> {
    let (a, b) = (author_key(from), author_key(to));
    if a.is_empty() || b.is_empty() || a == b { return Err("Choose two different authors".into()) }
    let contents: Vec<i64> = db.prepare("SELECT ca.content FROM content_authors ca JOIN authors a ON a.id = ca.author WHERE a.key = ?").map_err(text)?.query_map([&a], |r| r.get(0)).map_err(text)?.collect::<rusqlite::Result<_>>().map_err(text)?;
    let step = db.transaction().map_err(text)?;
    for id in contents {
        let names: String = step.query_row("SELECT author FROM contents WHERE id = ?", [id], |r| r.get(0)).map_err(text)?;
        let new: Vec<String> = crate::names::split_authors(&names).into_iter().map(|n| if author_key(&n) == a { to.to_string() } else { n }).collect();
        crate::store::edit(&step, id, serde_json::json!({ "author": new.join("; ") }).as_object().ok_or("unexpected")?)?;
    }
    step.commit().map_err(text)
}

pub fn fold_title(value: &str) -> String { fold(value) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn natural_order() {
        let mut list = vec!["Chapter 10", "chapter 2", "Chapter 1", "খণ্ড 2", "Alpha"];
        list.sort_by(|a, b| natural(a, b));
        assert_eq!(list, ["Alpha", "Chapter 1", "chapter 2", "Chapter 10", "খণ্ড 2"]);
    }

    #[test]
    fn searches_become_safe_sql() {
        let (sql, values) = search("dragon author:\"J. K.\" -format:pdf or size:>20").unwrap();
        assert!(sql.contains(" OR ") && sql.contains("NOT "), "{sql}");
        assert_eq!(values.len(), 4);
        // Text from me never becomes part of the SQL.
        for evil in ["'; DROP TABLE files; --", "\"\"\"", "title:\"a' OR 1=1\"", "((((", ")))", "- - or and not", "/[/", "x:y", "*", "author:"] {
            if let Ok((sql, _)) = search(evil) { assert!(!sql.contains("DROP") && !sql.contains("1=1"), "{sql}") }
        }
    }

    #[test]
    fn gaps_are_named() {
        assert_eq!(gaps(&[(1, 100), (201, 300), (302, 302)]), "101–200, 301");
        assert_eq!(gaps(&[(1, 1), (2, 2)]), "");
    }
}
