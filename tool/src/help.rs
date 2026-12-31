//! `cargo carb help`: what there is, how it is written and what it is for, told by the very sources that an app is built from.
//! So there is no second place where it could say something else: whoever changes a word has changed what is told of it.
use crate::{Error, WORDS, files, folder, from, new, pack::{self, Entry, Method}, slashes, text, tools};
use std::{collections::BTreeMap, fmt::Write, path::Path};

/// The sources that all of it is told from: those in the folder of carb as they are now; or, where a builder came without that
/// folder, those it was packed with, which are of the same version as itself.
pub struct Book(BTreeMap<String, String>);
impl Book {
    pub fn of(root: &Path) -> Result<Book, Error> {
        let mut all = BTreeMap::new();
        for dir in ["crates", "examples/polygon/src", "examples/polygon/parts"] {
            for f in files(&root.join(dir))? {
                let name = slashes(f.strip_prefix(root).unwrap_or(&f));
                // of a crate what it is built of, and not what it is tried with
                if dir != "crates" || name.ends_with("/Cargo.toml") || name.ends_with(".rs") && name.split('/').nth(2) == Some("src") { all.insert(name, text(&f)?.replace("\r\n", "\n")); }
            }
        }
        Ok(Book(all))
    }
    pub fn here() -> Result<Book, Error> {
        if let Some(root) = folder() { return Book::of(root) }
        let all = pack::open(crate::book::BOOK).ok_or_else(|| Error::Failed("this `cargo carb` was packed without its book".into()))?;
        Ok(Book(all.into_iter().map(|e| (e.name, String::from_utf8_lossy(&e.data).into_owned())).collect()))
    }
    /// As it goes with a builder; cargo packs it with everything else.
    pub fn packed(&self) -> Result<Vec<u8>, Error> { pack::write(self.0.iter().map(|(name, s)| Entry { name: name.clone(), data: s.clone().into(), method: Method::Store }).collect()).map_err(Error::Failed) }
    pub fn has(&self, name: &str) -> bool { self.0.contains_key(name) }
    fn text(&self, name: &str) -> Result<&str, Error> { self.0.get(name).map(String::as_str).ok_or_else(|| Error::Failed(format!("{name} is not in the book"))) }
    pub fn under<'a>(&'a self, dir: &'a str) -> impl Iterator<Item = (&'a str, &'a str)> { self.0.iter().map(|(n, s)| (n.as_str(), s.as_str())).filter(move |f| f.0.starts_with(dir)) }
}

/// A public word of a crate.
#[derive(Clone, Debug)]
pub struct Item {
    pub kind: &'static str, pub name: String, /** as it is written, up to its body */ pub says: String, pub docs: String,
    /** what a method, a field or a choice belongs to: its name, and what stands before `{` there */ pub of: Option<(String, String)>,
    /** the word of `features` without which it is not there */ pub needs: Option<String>,
    pub file: String, pub line: usize,
    /** an app has a use for it: a crate of carb may give on from another what that one has for shells alone */ told: bool,
}
/// A crate that an app may name.
pub struct Crate { pub name: String, pub docs: String, pub items: Vec<Item>, /** by which word of `features` at `carb` the app has it, if it is one of its parts */ pub word: Option<String> }
impl Crate {
    /// As the app says it: `carb::camera`.
    pub fn said(&self) -> String { self.word.as_ref().map_or(self.name.clone(), |w| format!("carb::{w}")) }
}
/// A word of `features` at `carb`: what it is for, and the crate that it brings, if it is a part.
pub struct Word { pub word: String, pub says: String, pub part: Option<String> }
/// All of them, in the order in which they stand in the `Cargo.toml` of `carb`. There is no other list of what carb has.
pub fn front(book: &Book) -> Result<Vec<Word>, Error> {
    let (mut out, mut says) = (Vec::new(), String::new());
    for l in book.text("crates/carb/Cargo.toml")?.split("\n[features]\n").nth(1).unwrap_or("").lines().take_while(|l| !l.starts_with('[')) {
        if let Some(l) = l.strip_prefix("# ") { if !l.starts_with("---") { says = l.to_owned() } }
        else if let Some((word, brings)) = l.split_once(" = ") { out.push(Word { word: word.to_owned(), says: std::mem::take(&mut says), part: brings.split('"').find_map(|b| Some(b.strip_prefix("dep:")?.to_owned())) }) }
    }
    Ok(out)
}

/// The text of a source, and how far it is read.
struct Scan<'a> { all: &'a str, at: usize, file: &'a str }
/// What stood before an item.
#[derive(Default)]
struct Before { docs: String, marks: Vec<String>, open: bool }
impl Before {
    fn has(&self, mark: &str) -> bool { self.marks.iter().any(|m| m.replace(' ', "") == mark) }
    fn needs(&self) -> Option<String> { self.marks.iter().find_map(|m| Some(m.replace(' ', "").strip_prefix("cfg(feature=\"")?.split_once('"')?.0.to_owned())) }
}
/// What a file gives: its words, whether each is open to the file that names it, and the files and names it gives on.
#[derive(Default)]
struct Found { docs: String, items: Vec<Item>, mods: Vec<(String, bool, Option<String>, Option<String>)>, uses: Vec<(Use, Option<String>, bool)> }
/// `from::name as called`, one of what a `use` names. `from`: the first of its places; `name`: `*`, all.
struct Use { from: String, name: String, called: String }
fn leaves(says: &str, from: &str, out: &mut Vec<Use>) {
    let says = says.trim();
    if let Some((before, group)) = says.split_once('{') {
        let (mut deep, mut at, group) = (0, 0, group.strip_suffix('}').unwrap_or(group));
        let mut one = |s: &str| if !s.trim().is_empty() { leaves(s, &format!("{from}{before}"), out) };
        for (i, c) in group.char_indices() { match c { '{' => deep += 1, '}' => deep -= 1, ',' if deep == 0 => { one(&group[at..i]); at = i + 1 } _ => {} } }
        return one(&group[at..])
    }
    let all = format!("{from}{says}");
    let (path, called) = all.split_once(" as ").unwrap_or((&all, ""));
    let mut path: Vec<&str> = path.split("::").map(str::trim).filter(|p| !["crate", "self"].contains(p)).collect();
    let name = path.pop().unwrap_or("").to_owned();
    out.push(Use { from: path.first().unwrap_or(&"").to_string(), called: if called.is_empty() { name.clone() } else { called.trim().to_owned() }, name })
}
impl Use {
    /// What of these it gives on, called as it calls it.
    fn of<'a>(&'a self, items: &'a [Item], needs: Option<&'a String>, told: bool) -> impl Iterator<Item = Item> + 'a {
        items.iter().filter(|i| { let top = i.of.as_ref().map_or(&i.name, |o| &o.0); self.name == "*" || self.name == *top }).map(move |i| {
            let mut i = i.clone();
            if i.needs.is_none() { i.needs = needs.cloned() }
            if self.called != self.name { if let Some(o) = &mut i.of { o.0.clone_from(&self.called) } else { i.says = i.says.replacen(&i.name, &self.called, 1); i.name.clone_from(&self.called) } }
            i.told = told;
            i
        })
    }
}

impl<'a> Scan<'a> {
    fn rest(&self) -> &'a str { self.all.get(self.at..).unwrap_or("") }
    fn next(&self) -> Option<char> { self.rest().chars().next() }
    fn eats(&mut self, s: &str) -> bool { let is = self.rest().starts_with(s); if is { self.at += s.len() } is }
    fn to(&mut self, end: &str) -> &'a str { let r = self.rest(); let n = r.find(end).unwrap_or(r.len()); self.at += (n + end.len()).min(r.len()); &r[..n] }
    fn word(&mut self) -> &'a str { let r = self.rest(); let n = r.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(r.len()); self.at += n; &r[..n] }
    /// One step further: a text, a remark, a group in its brackets, a name or a sign, whole.
    fn step(&mut self) {
        let r = self.rest();
        if r.starts_with("//") { self.to("\n"); return }
        if r.starts_with("/*") { self.to("*/"); return }
        for raw in ["r", "br", "cr"] {
            if let Some(q) = r.strip_prefix(raw) {
                let n = q.len() - q.trim_start_matches('#').len();
                if q[n..].starts_with('"') { self.at += raw.len() + n + 1; self.to(&format!("\"{}", "#".repeat(n))); return }
            }
        }
        match self.next() {
            Some('"') => { self.at += 1; while let Some(c) = self.next() { self.at += c.len_utf8(); match c { '\\' => self.at += self.next().map_or(0, char::len_utf8), '"' => break, _ => {} } } }
            // a sign, or the name of a life
            Some('\'') => { let mut c = r[1..].chars(); match (c.next(), c.next()) { (Some('\\'), _) => { self.at += 3; self.to("'"); } (Some(a), Some('\'')) => self.at += 2 + a.len_utf8(), _ => self.at += 1 } }
            Some('(' | '[' | '{') => { self.at += 1; while !matches!(self.next(), None | Some(')' | ']' | '}')) { self.step() } self.at += 1 }
            Some(c) if c.is_alphanumeric() || c == '_' => { self.word(); }
            Some(c) => self.at += c.len_utf8(),
            None => {}
        }
    }
    /// What is told of the next thing, and whether it is open to all.
    fn before(&mut self, own: &mut String) -> Before {
        let mut b = Before::default();
        loop {
            let r = self.rest();
            let line = |s: &mut Self, n: usize, docs: &mut String| { s.at += n; let l = s.to("\n"); docs.push_str(l.strip_prefix(' ').unwrap_or(l).trim_end()); docs.push('\n') };
            if r.starts_with(char::is_whitespace) { self.at += r.len() - r.trim_start().len() }
            else if r.starts_with("//!") { line(self, 3, own) }
            else if r.starts_with("///") && !r.starts_with("////") { line(self, 3, &mut b.docs) }
            else if r.starts_with("/**") && !r.starts_with("/***") { self.at += 3; b.docs.push_str(self.to("*/").trim()); b.docs.push('\n') }
            else if r.starts_with("//") || r.starts_with("/*") { self.step() }
            else if r.starts_with("#[") || r.starts_with("#![") { let from = self.at + r.find('[').unwrap_or(0); self.at = from; self.step(); b.marks.push(self.all.get(from + 1..self.at - 1).unwrap_or("").trim().to_owned()) }
            else if r.starts_with("pub(") { self.at += 3; self.step() }
            else if r.starts_with("pub ") { self.at += 4; b.open = true }
            else { return b }
        }
    }
    /// As it is written, without remarks, on one line.
    fn plain(&self, from: usize) -> String {
        let (mut s, mut out) = (Scan { all: self.all.get(..self.at).unwrap_or(""), at: from, file: self.file }, String::new());
        while let Some(c) = s.next() {
            let at = s.at;
            let remark = s.rest().starts_with("//") || s.rest().starts_with("/*");
            if matches!(c, '(' | '[' | '{') { s.at += 1 } else { s.step() }
            if !remark { out.push_str(s.all.get(at..s.at).unwrap_or("")) }
        }
        out.split_whitespace().collect::<Vec<_>>().join(" ")
    }
    /// Up to one of these signs, which is not taken.
    fn head(&mut self, ends: &[char]) -> String {
        let (from, mut deep) = (self.at, 0i32);
        while let Some(c) = self.next() {
            // `<` and `>` hold a comma of a type; `->` and `=>` are no brackets
            if c == '<' { deep += 1 }
            if c == '>' && !matches!(self.all.as_bytes().get(self.at.wrapping_sub(1)), Some(b'-' | b'=')) { deep -= 1 }
            if ends.contains(&c) && (!matches!(c, ',' | '(' | '=') || deep <= 0) || c == '}' { break }
            self.step()
        }
        self.plain(from)
    }
    fn line(&self) -> usize { 1 + self.all.get(..self.at).unwrap_or("").matches('\n').count() }

    /// All items up to a closing bracket. `of`: whose they are.
    fn items(&mut self, of: Option<&(String, String)>, open: bool, needs: Option<&String>, out: &mut Found) {
        loop {
            let b = { let mut own = String::new(); let b = self.before(&mut own); out.docs += &own; b };
            if matches!(self.next(), None | Some('}')) { return }
            let (from, line) = (self.at, self.line());
            let needs = b.needs().or_else(|| needs.cloned());
            let hidden = b.has("doc(hidden)") || b.has("cfg(test)") || b.has("test");
            // the kind is the first word that names one; `const` may stand before a function as well
            let mut s = Scan { all: self.all, at: self.at, file: self.file };
            let kind = loop {
                while s.next().is_some_and(char::is_whitespace) || s.next() == Some('"') { s.step() }
                match s.word() {
                    "" => break "",
                    "const" if s.rest().trim_start().trim_start_matches(|c: char| c.is_alphanumeric() || c == '_').starts_with(':') => break "const",
                    w => if let Some(k) = ["fn", "struct", "enum", "trait", "impl", "mod", "use", "static", "type", "macro_rules", "union"].into_iter().find(|k| *k == w) { break k },
                }
            };
            while s.next().is_some_and(|c| c.is_whitespace() || c == '!') { s.at += 1 }
            let name = s.word().to_owned();
            let mut put = |says: String, kind| if !hidden && (b.open || open) { out.items.push(Item { kind, name: name.clone(), says, docs: b.docs.trim_end().to_owned(), of: of.cloned(), needs: needs.clone(), file: self.file.to_owned(), line, told: true }) };
            match kind {
                "fn" => { let says = self.head(&['{', ';']); put(says, kind); self.step() }
                "const" | "static" | "type" => { let says = self.head(&['=', ';']); put(says, kind); self.head(&[';']); self.step() }
                "macro_rules" => { if b.marks.iter().any(|m| m.starts_with("macro_export")) { self.head(&['{', '(']); let inside = { let from = self.at; self.step(); self.all.get(from..self.at).unwrap_or("").to_owned() }; let takes = inside.trim_start_matches(['{', '(']).split_once("=>").map_or(String::new(), |p| p.0.split_whitespace().collect::<Vec<_>>().join(" ")); if !hidden { out.items.push(Item { kind: "macro", says: format!("{name}! {takes}"), name, docs: b.docs.trim_end().to_owned(), of: None, needs, file: self.file.to_owned(), line, told: true }) } } else { self.head(&['{', '(']); self.step() } }
                "use" => { let says = self.head(&[';']); self.step(); if b.open { let mut all = Vec::new(); leaves(says.trim_start_matches("use "), "", &mut all); out.uses.extend(all.into_iter().map(|u| (u, needs.clone(), !hidden))) } }
                "mod" => {
                    self.head(&['{', ';']);
                    let shown = b.open && !hidden;
                    if self.eats(";") { if !hidden || b.open { out.mods.push((name, shown, b.marks.iter().find_map(|m| Some(m.strip_prefix("path = \"")?.trim_end_matches('"').to_owned())), needs)) } }
                    else { self.at += 1; let mut inner = Found::default(); self.items(None, false, needs.as_ref(), &mut inner); self.at += 1; if shown { out.items.extend(inner.items) } }
                }
                "struct" | "union" | "enum" => {
                    let says = self.head(&['{', ';', '(']);
                    let round = self.next() == Some('(');
                    let says = if round { let from = self.at; self.step(); let rest = self.plain(from); self.head(&[';']); if rest.contains("pub ") { format!("{says}{rest}") } else { says } } else { says };
                    let me = (name.clone(), says.clone());
                    put(says, kind);
                    if self.eats(";") || !self.eats("{") { continue }
                    loop {
                        let f = self.before(&mut String::new());
                        if matches!(self.next(), None | Some('}')) { break }
                        let line = self.line();
                        let says = self.head(&[',']);
                        self.eats(",");
                        if !hidden && (b.open || open) && (f.open || kind == "enum") && !f.has("doc(hidden)") {
                            let name = says.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or("").to_owned();
                            out.items.push(Item { kind: if kind == "enum" { "choice" } else { "field" }, name, says, docs: f.docs.trim_end().to_owned(), of: Some(me.clone()), needs: f.needs().or_else(|| needs.clone()), file: self.file.to_owned(), line, told: true })
                        }
                    }
                    self.at += 1
                }
                "trait" => {
                    let says = self.head(&['{', ';']);
                    let me = (name.clone(), says.clone());
                    put(says, kind);
                    if self.eats("{") { self.items(Some(&me), (b.open || open) && !hidden, needs.as_ref(), out); self.at += 1 } else { self.step() }
                }
                "impl" => {
                    let says = self.head(&['{', ';']);
                    // what stands behind the generics of the `impl` itself
                    let mut deep = 0;
                    let whose = says.char_indices().skip(4).find(|(i, c)| { match c { '<' => deep += 1, '>' if !says[..*i].ends_with(['-', '=']) => { deep -= 1; return false } _ => {} } deep == 0 && !c.is_whitespace() }).map_or("", |(i, _)| &says[i..]);
                    if !self.eats("{") { self.step(); continue }
                    if hidden || says.contains(" for ") && !whose.starts_with("for<") { while !matches!(self.next(), None | Some('}')) { self.step() } }
                    else { let whose = whose.split(" where ").next().unwrap_or(whose).trim(); let me = (whose.split('<').next().and_then(|p| p.rsplit("::").next()).unwrap_or("").to_owned(), whose.to_owned()); self.items(Some(&me), false, needs.as_ref(), out) }
                    self.at += 1
                }
                // what a macro has in its braces stands there as it would without it
                _ if self.rest().split(['(', ';', '}']).next().is_some_and(|h| h.split_once('!').is_some_and(|(_, h)| h.trim_start().starts_with('{'))) => { self.to("{"); self.items(None, false, needs.as_ref(), out); self.at += 1 }
                _ => {
                    if self.at == from { self.head(&['{', '(', '[', ';']); self.step(); self.eats(";"); }
                    if self.at == from { self.at += 1 }
                }
            }
        }
    }
}

/// A file of a crate and all it names, with what of each is open to whoever names the crate.
fn read(book: &Book, file: &str) -> Result<Found, Error> {
    let mut out = Found::default();
    let mut s = Scan { all: book.text(file)?, at: 0, file };
    while s.next().is_some() { s.items(None, false, None, &mut out); s.at += 1 }
    let (above, name) = file.rsplit_once('/').unwrap_or(("", file));
    let dir = if ["lib.rs", "mod.rs"].contains(&name) { above } else { file.trim_end_matches(".rs") };
    let mut inside: Vec<(String, Vec<Item>)> = Vec::new();
    for (name, shown, path, needs) in std::mem::take(&mut out.mods) {
        let at = match &path { Some(p) => format!("{above}/{p}"), None => { let f = format!("{dir}/{name}.rs"); if book.has(&f) { f } else { format!("{dir}/{name}/mod.rs") } } };
        if !book.has(&at) { continue }
        let mut found = read(book, &at)?;
        for i in &mut found.items { if i.needs.is_none() { i.needs.clone_from(&needs) } }
        if shown { out.items.extend(found.items) } else { inside.push((name, found.items)) }
        if shown { out.uses.extend(found.uses) }
    }
    // what a file gives on from one that is shut: by its name, or all of it
    let mut left = Vec::new();
    for (u, needs, told) in std::mem::take(&mut out.uses) {
        match inside.iter().find(|(n, _)| *n == u.from) { Some((_, items)) => out.items.extend(u.of(items, needs.as_ref(), told)), None => left.push((u, needs, told)) }
    }
    out.uses = left;
    // a word may have some of its methods in another file than its own, and a macro belongs to the crate wherever it stands
    let tops: Vec<(String, Option<String>)> = out.items.iter().filter(|i| i.of.is_none()).map(|i| (i.name.clone(), i.needs.clone())).collect();
    for (_, items) in inside { for mut i in items { if i.kind == "macro" { out.items.push(i) } else if let Some((_, needs)) = i.of.as_ref().and_then(|o| tops.iter().find(|t| t.0 == o.0)) && !out.items.iter().any(|x| x.file == i.file && x.line == i.line && x.name == i.name) { if i.needs.is_none() { i.needs.clone_from(needs) } out.items.push(i) } } }
    Ok(out)
}

/// A crate of carb, with what it gives on from another one.
pub fn open(book: &Book, name: &str) -> Result<Crate, Error> {
    let Found { docs, mut items, uses, .. } = read(book, &format!("crates/{name}/src/lib.rs"))?;
    for (u, needs, told) in uses {
        // the crates of carb call its core by the name that an app calls all of it
        let other = if u.from == "carb" { "carb-core".into() } else { u.from.replace('_', "-") };
        if other.starts_with("carb") && book.has(&format!("crates/{other}/src/lib.rs")) { items.extend(u.of(&open(book, &other)?.items, needs.as_ref(), told)) }
    }
    items.retain(|i| i.told);
    // the line of an app is one, whatever shell of whatever system it is from
    let mut lines = Vec::new();
    items.retain(|i| i.kind != "macro" || !["main", "program"].contains(&i.name.as_str()) || !lines.contains(&i.name) && { lines.push(i.name.clone()); true });
    // a method of what nobody can name is nobody's
    let top: Vec<String> = items.iter().filter(|i| i.of.is_none()).map(|i| i.name.clone()).collect();
    items.retain(|i| i.of.as_ref().is_none_or(|o| top.contains(&o.0)));
    let word = front(book)?.into_iter().find(|w| w.part.as_deref() == Some(name)).map(|w| w.word);
    Ok(Crate { name: name.to_owned(), docs, items, word })
}
/// Those that an app may name; the others are named by these.
pub fn all(book: &Book) -> Result<Vec<Crate>, Error> {
    let names = book.under("crates/").filter_map(|f| f.0.strip_prefix("crates/")?.strip_suffix("/src/lib.rs"));
    names.filter(|n| !INNER.contains(n)).map(|n| open(book, n)).collect()
}
/// What stands under all of it and is named by nobody outside; the core and the shell are given on by `carb`.
pub const INNER: [&str; 7] = ["carb-bake", "carb-core", "carb-desk", "carb-kernels", "carb-posix", "carb-proof", "carb-shell"];
/// The ways to the systems, for a part of one's own.
pub const SEAMS: [&str; 4] = ["carb-android", "carb-web", "carb-windows", "carb-linux"];

/// The first sentence of what is told of something.
fn first(docs: &str) -> String {
    let one = docs.lines().take_while(|l| !l.trim().is_empty() && !l.starts_with("```")).collect::<Vec<_>>().join(" ");
    let end = one.match_indices(['.', '!', '?']).map(|(i, _)| i + 1).find(|&i| one[i..].starts_with(' ') && !one[..i].ends_with("e.g.") && one[i..].trim_start().chars().next().is_some_and(|c| c.is_uppercase() || c == '`')).unwrap_or(one.len());
    one[..end].trim().to_owned()
}
fn indent(s: &str, by: &str) -> String { s.lines().map(|l| if l.is_empty() { "\n".into() } else { format!("{by}{l}\n") }).collect() }

/// Where the polygon, which shows all of it, uses a word: the shortest lines that do.
fn shown(book: &Book, i: &Item) -> Vec<String> {
    let marks = match (&i.of, i.kind) {
        (Some(_), "fn") => vec![format!(".{}(", i.name), format!("::{}(", i.name)],
        (Some(o), "choice" | "const") => vec![format!("{}::{}", o.0, i.name)],
        (Some(_), _) => vec![format!(".{}", i.name), format!("{}:", i.name)],
        (None, "macro") => vec![format!("{}!", i.name)],
        (None, "fn") => vec![format!("{}(", i.name)],
        _ => vec![format!("{}::", i.name), format!("{} {{", i.name)],
    };
    let mut out = Vec::new();
    for (f, s) in book.under("examples/polygon/src/") {
        for (n, l) in s.lines().enumerate() {
            let t = l.trim();
            let here = |m: &String| t.match_indices(m.as_str()).any(|(at, _)| m.starts_with(['.', ':']) || !t[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_'));
            if t.len() < 400 && !t.starts_with("//") && !t.starts_with("use ") && !t.contains(&format!("fn {}", i.name)) && marks.iter().any(here) { out.push((t.len(), format!("{t}   // {f}:{}", n + 1))) }
        }
    }
    out.sort();
    out.truncate(3);
    out.into_iter().map(|p| p.1).collect()
}

fn line(i: &Item) -> String {
    let needs = i.needs.as_ref().map_or(String::new(), |n| format!("  [feature `{n}`]"));
    let says = first(&i.docs);
    format!("{}{needs}{}{says}\n", i.says, if says.is_empty() { "" } else { "\n        " })
}
/// Of one word all there is to know.
fn whole(book: &Book, c: &Crate, i: &Item) -> String {
    let mut out = format!("{}{}\n    in `{}`{}\n", i.says, if i.kind == "choice" { ",".into() } else { String::new() }, c.said(), i.of.as_ref().map_or(String::new(), |o| format!(", of {}", o.1)));
    if let Some(n) = i.needs.as_ref().or(c.word.as_ref()) { let _ = writeln!(out, "    only with `features = [\"{n}\"]` at `{}` in the Cargo.toml of the app", if c.word.is_some() { "carb" } else { &c.name }); }
    out += &indent(&i.docs, "    ");
    let of: Vec<_> = if i.of.is_none() { c.items.iter().filter(|m| m.of.as_ref().is_some_and(|o| o.0 == i.name)).collect() } else { Vec::new() };
    let mut group = "";
    for m in of {
        let g = &m.of.as_ref().map_or("", |o| o.1.as_str());
        if m.kind == "fn" && *g != group && *g != i.name { group = g; let _ = writeln!(out, "\n  {g}"); }
        out += &format!("    {}", line(m));
    }
    let seen = shown(book, i);
    if !seen.is_empty() { out += "\n  so the polygon says it:\n"; for l in seen { let _ = writeln!(out, "    {l}"); } }
    out + "\n"
}
/// What a part answers on a machine that has nothing of the kind.
pub const NONE: &str = "Where there is none: ";
pub fn none(docs: &str) -> Option<String> { let s = docs.split(NONE).nth(1)?; Some(s.lines().take_while(|l| !l.trim().is_empty()).collect::<Vec<_>>().join(" ")) }
/// So much one can read at once, a person or a machine.
pub const PAGE: usize = 8_000;
/// Of a crate what it is for, how an app takes it, and its words: all that is told of each, or a line, if there are so many.
fn part(book: &Book, c: &Crate) -> Result<String, Error> {
    let line = match &c.word { Some(w) => format!("carb = {{ path = \"crates/carb\", features = [\"{w}\"] }}"), None => format!("{0} = {{ path = \"crates/{0}\" }}", c.name) };
    let mut out = format!("{}\n\n{}\nIn the Cargo.toml of the app:\n    {}", c.said(), indent(&c.docs, "    "), from(&line));
    // of a part its words are among those of `carb`, where the app names them
    if c.word.is_none() && let Some(f) = book.text(&format!("crates/{}/Cargo.toml", c.name))?.split("\n[features]\n").nth(1).map(|s| s.split("\n[").next().unwrap_or("")) { let _ = writeln!(out, "Its `features`, nothing of which is there before it is named:\n{}", indent(f.trim_end(), "    ")); }
    out.push('\n');
    let words = |all: bool| {
        let one = |i: &Item, by: &str| {
            let needs = i.needs.as_ref().map_or(String::new(), |n| format!("  [feature `{n}`]"));
            format!("{by}{}{needs}\n{}", i.says, indent(&if all { i.docs.clone() } else { first(&i.docs) }, &format!("{by}        ")))
        };
        let mut out = String::new();
        for i in c.items.iter().filter(|i| i.of.is_none()) {
            out += &one(i, "");
            for m in c.items.iter().filter(|m| (m.kind == "fn" || all && m.kind != "const") && m.of.as_ref().is_some_and(|o| o.0 == i.name)) { out += &one(m, "    ") }
        }
        out
    };
    let all = words(true);
    if out.len() + all.len() <= PAGE { out += &all } else { out += &words(false); let _ = writeln!(out, "\nOf each there is more: `cargo carb help {}::WORD`.", c.said()); }
    Ok(out)
}
/// What a person says to `cargo carb`: the word, what it is in a line, and all of it.
pub const SAID: [(&str, &str, &str); 8] = [
    ("new FOLDER", "a first app of your own, in a project of its own", "Makes the folder, with a small app that already runs, its icon, its letters and its tests. It may lie anywhere but in a folder of carb.
    cargo run              opens it on this computer
    cargo test             holds it to the laws of carb
    cargo carb all         makes the files to install or send"),
    ("android [APP]", "the app for a phone", "Makes `dist/<app>-arm64.apk`: a phone with Android 11 or later opens it and offers to install it; by a cable: `adb install -r FILE`.
It is signed with a key of this computer, for trying out. Whoever gives it to people signs it with a key of their own, made once, when
the first build for Android has brought the tools:

    {jdk}/bin/keytool -genkeypair -storetype PKCS12 -keystore my.p12 -alias my -keyalg RSA -keysize 2048 -validity 10950

and says where that lies, and its password, to the terminal: CARB_KEY=…/my.p12 and CARB_KEY_PASSWORD=…; `cargo carb android` then takes it, and
makes `dist/<app>-arm64.aab` as well: what Google Play wants in place of an `.apk`. Keep that file and its password for as long as the app
lives, and never among its sources: a phone takes a new version only from whoever has signed the one before."),
    ("web [APP]", "the app as one page", "Makes `dist/<app>.html`: one file with all in it, and a small script beside it if the app has notices. It opens from the disk, or from any place that serves files."),
    ("windows [APP]", "the app for Windows", "Makes `dist/<app>.exe`: one program, with nothing to install."),
    ("linux [APP]", "the app for Linux", "Makes `dist/<app>-linux`: one program for every Linux on x86-64, by Wayland or X11."),
    ("all [APP]", "all four of them", "The same as `android`, `web`, `windows` and `linux` one after another."),
    ("fetch", "brings the tools for Android now", "A build brings them by itself when they are missing. What they are, from where and with what fingerprint stands in `tools.lock` among the sources of `cargo-carb`."),
    ("help [WORD]", "this; or all of a command, a topic, a part or any word of the code", "`help camera`, `help spread`, `help Role`, `help Out::num`. A word that is no name is looked for in what is told of the others: `help frosted`."),
];
const BUILDS: &str = "
    APP            a folder of `apps/` or `examples/`; there is no need to name the only one, or the one you are in
    --speed        what is worth more; without it as the app says (`aim`), and that is the smallest file
    --size
    --out FOLDER   where to; without it `dist`
    --x86          android: for a processor of a PC, `<app>-x86.apk`
    --profile      android: the names of functions stay in, and `simpleperf` may look inside
";
const TOPICS: [(&str, &str); 7] = [
    ("app", "an app whole, from the first line to the last"),
    ("screen", "what a screen is made of: rows, texts, lists, windows, and what can be said of each"),
    ("form", "buttons, switches, circles, lists to choose from; and how to write an element of your own"),
    ("parts", "what of the system an app can take: the camera, notices, files, sound, a widget and all the others"),
    ("own", "what carb has no word for: a part of your own, with Java, a script or calls of the system"),
    ("toml", "what an app says of itself in its `Cargo.toml`"),
    ("files", "what lies in the folder of an app: its picture, letters, languages, laws"),
];
/// What lies in the folder of an app.
pub const FILES: [(&str, &str); 11] = [
    ("Cargo.toml", "its name, what of carb it takes, and what it says of itself (`cargo carb help toml`)"),
    ("build.rs", "one line, which makes the letters and the words ready before the app is compiled"),
    ("src/lib.rs", "the app; its last line is `carb::main!(start);`"),
    ("src/main.rs", "one line, which makes a program of it"),
    ("icon.svg", "its picture everywhere: on the phone, in the bar, on the page. As wide as it is high; what fills all of it is the ground, whose corners each system rounds as it likes"),
    ("fonts/", "the letters: a TrueType file for each face that `Cargo.toml` names, `fonts = { TEXT = \"Roboto-Regular.ttf\" }`. The app carries only those that it writes"),
    ("fonts/set.txt", "the letters that a person may type or that come from elsewhere, apart by spaces: a range `A-Z a-z 0-9`, or as they are `.,!?`; without them such a letter is an empty box"),
    ("lang/", "its words, a file for each language, `lang/en.toml`: `cargo carb help words`"),
    ("kept.txt", "every number that the app has ever put on a disk, so that none gets another meaning: the law `keeps` writes what is to stand here"),
    ("tests/laws.rs", "the laws of carb, tried on this app with random fingers: `cargo test`"),
    ("dist/", "what `cargo carb all` has made: an `.apk` for each kind of phone, an `.exe`, a program for Linux, a page `.html`. A page is one file with all in it; beside it lies a small script `.js` only if the app has notices, for a browser takes that from nowhere else"),
];
/// What fits on a screen, and the way to all the rest.
pub fn short() -> String {
    let mut out = String::from("carb: apps in plain Rust, one source for Android, the web, Windows and Linux.\n\n");
    for (word, line, _) in SAID { let _ = writeln!(out, "  cargo carb {word:<14} {line}"); }
    out += "\n  cargo carb help and one of these:\n";
    for (word, line) in TOPICS { let _ = writeln!(out, "    {word:<8} {line}"); }
    out + "\n  cargo run opens the app you stand in, cargo test holds it to the laws of carb.\n"
}
/// The files of a part that shows how one is made.
pub const OWN: [&str; 8] = ["Cargo.toml", "src/lib.rs", "src/none.rs", "src/android.rs", "android/Zone.java", "src/web.rs", "web.js", "src/windows.rs"];
/// One of them, as it stands in a project that takes this carb.
pub fn own(book: &Book, file: &str) -> Result<String, Error> { let s = book.text(&format!("examples/polygon/parts/zone/{file}"))?; Ok(if file == "Cargo.toml" { from(s) } else { s.to_owned() }) }
fn topic(book: &Book, w: &str) -> Result<Option<String>, Error> {
    if let Some((word, line, whole)) = SAID.iter().find(|s| s.0.split(' ').next() == Some(w)) {
        let builds = word.ends_with("[APP]");
        let whole = if whole.contains("{jdk}") { let jdk = slashes(&tools::place("jdk")?); whole.replace("{jdk}", &if jdk.contains(' ') { format!("\"{jdk}\"") } else { jdk }) } else { (*whole).to_owned() };
        return Ok(Some(format!("cargo carb {word}{}\n    {line}\n\n{whole}\n{}", if builds { " [OPTION…]" } else { "" }, if builds { BUILDS } else { "" })))
    }
    let mut out = String::new();
    match w {
        "app" => { out += "The app that `cargo carb new` begins with, `src/lib.rs`:\n\n"; out += &indent(new::APP, "    "); }
        "screen" => {
            let core = open(book, "carb")?;
            for (whose, how, says) in [("Build", "u.", "What stands on a screen:"), ("Made", ".", "What is said of it, behind it, one after another:"), ("Out", "t.", "What a text is written with:"), ("Canvas", "c.", "What a picture of your own is drawn with (`draw`):")] {
                let _ = writeln!(out, "{says}\n");
                for i in core.items.iter().filter(|i| i.kind == "fn" && i.of.as_ref().is_some_and(|o| o.0 == whose)) { let _ = writeln!(out, "    {how}{}{}  {}", i.name, i.needs.as_ref().map_or(String::new(), |n| format!(" [{n}]")), first(&i.docs)); }
                out.push('\n')
            }
            out += "What has a word in [ ] behind it is there when the app names that word in the `features` of `carb`; it weighs nothing before.
What an element is made with is a plain `fn`: it is given the state, and remembers nothing else. Those that end in `_with` take a closure, which may: the
number of the thing it was made for, `move |p, _| p.day == n`.\n"
        }
        "parts" => {
            out += "Each is a word of `features` at `carb` in the Cargo.toml of the app, `features = [\"camera\", \"notice\"]`, and there it is `carb::camera`. An app that does
not name one has nothing of it, no byte and no permission.
No machine has all of them, and nothing fails where one is missing: the part says so, by the word after \"None:\", and what is on the screen instead is a `when`:

    u.when(|p, _| p.torch.is_on().is_none(), |u| { u.text(|_, _, t| { t.str(\"No light here\"); }); });

";
            for c in all(book)?.iter().filter(|c| c.word.is_some()) {
                let _ = writeln!(out, "    {}  {}{}", c.word.as_deref().unwrap_or(""), first(&c.docs), none(&c.docs).map_or(String::new(), |w| format!(" None: {}", first(&w))));
            }
        }
        "own" => {
            out += "\
What is on the screen needs none of this: an element is a function of the app (`cargo carb help form`), a picture is `draw`.
What the system has and no part of carb brings, a part of your own does: a crate in your project, say `parts/zone`, made as those of
carb are. The app stays under `forbid(unsafe_code)`, without Java and the same on every system; the part has a file for each system it knows,
and `none.rs` for the others. It cannot change how the window, the frames or the disk of the app work: that is carb itself.\n\n";
            for f in OWN { let _ = writeln!(out, "parts/zone/{f}\n\n{}", indent(&own(book, f)?, "    ")); }
            out += "What a part has from carb for each system:\n\n";
            for name in SEAMS {
                let c = open(book, name)?;
                let _ = writeln!(out, "{name}");
                // the line of an app, `main!`, is that of `carb`
                for i in c.items.iter().filter(|i| !["field", "choice"].contains(&i.kind) && i.name != "main") { let _ = writeln!(out, "    {}{}{}  {}", i.of.as_ref().map_or(String::new(), |o| format!("{}::", o.0)), i.name, i.needs.as_ref().map_or(String::new(), |n| format!(" [{n}]")), first(&i.docs)); }
                out.push('\n')
            }
        }
        "toml" | "Cargo.toml" => {
            out += "What an app says of itself in its `Cargo.toml`:\n\n[package.metadata.carb]\n";
            for (k, says) in WORDS { let _ = writeln!(out, "    {k}  {says}"); }
            out += "What a part asks for it says itself: `cargo carb help widget`.\n"
        }
        "files" => for (f, says) in FILES { let _ = writeln!(out, "{f}\n    {says}"); },
        _ => return Ok(None),
    }
    Ok(Some(out))
}
/// One line for a word: where it is, and what it says of itself.
fn brief(c: &Crate, i: &Item) -> String { format!("    {}::{}{}  {}\n", c.said(), i.of.as_ref().map_or(String::new(), |o| format!("{}::", o.0)), i.name, first(&i.docs)) }
/// So many of one name are told of whole; of more there is a line for each.
const FEW: usize = 6;

pub fn help(book: &Book, word: Option<&str>) -> Result<String, Error> {
    let Some(w) = word else { return Ok(short()) };
    if let Some(s) = topic(book, w)? { return Ok(s) }
    let all = all(book)?;
    // words of `Cargo.toml` and files, which are no words of Rust
    let mut out = String::new();
    for (k, says) in WORDS { if k == w { let _ = writeln!(out, "{k} = …   in [package.metadata.carb] of the Cargo.toml of the app\n    {says}\n"); } }
    for (f, says) in FILES { if [f, f.trim_end_matches('/')].contains(&w) || f.ends_with(&format!("/{w}")) { let _ = writeln!(out, "{f}   in the folder of the app\n    {says}\n"); } }
    let crate_of = |w: &str| { let w = w.strip_prefix("carb::").unwrap_or(w).replace('_', "-"); all.iter().find(|c| c.name == w || c.name.strip_prefix("carb-") == Some(&w)) };
    let whose = crate_of(w);
    if let Some(c) = whose { out += &part(book, c)? }
    for n in front(book)? { if n.word == w && n.part.is_none() { let _ = writeln!(out, "`{w}`, a word of `features` at `carb` in the Cargo.toml of the app\n    {}\n", n.says); } }
    let only = w.ends_with('!');
    let w = w.trim_end_matches(['!', '(', ')']).trim_start_matches('.');
    let (of, name) = w.rsplit_once("::").map_or((None, w), |(o, n)| (Some(o), n));
    // the line of an app is told of where the app takes it from
    let each = || all.iter().flat_map(|c| c.items.iter().map(move |i| (c, i))).filter(|(c, i)| i.name != "main" || i.kind != "macro" || !SEAMS.contains(&c.name.as_str()));
    let within = |c: &Crate, i: &Item, o: &str| o.split("::").all(|p| i.of.as_ref().is_some_and(|x| x.0 == p) || crate_of(p).is_some_and(|x| x.name == c.name) || p == "carb" && o != p && c.word.is_some());
    let fits = |c: &Crate, i: &Item, same: fn(&str, &str) -> bool| same(&i.name, name) && of.is_none_or(|o| within(c, i, o)) && (!only || i.kind == "macro") && whose.is_none_or(|x| x.name != c.name);
    for same in [|a: &str, b: &str| a == b, |a: &str, b: &str| a.eq_ignore_ascii_case(b)] {
        let is: Vec<_> = each().filter(|(c, i)| fits(c, i, same)).collect();
        if is.is_empty() { continue }
        if whose.is_some() || is.len() > FEW { let _ = writeln!(out, "{} called `{name}`; `cargo carb help carb::form::button` tells of one:\n", if whose.is_some() { "Elsewhere these are" } else { "These are" }); for (c, i) in is { out += &brief(c, i) } }
        else { for (c, i) in is { out += &whole(book, c, i) } }
        return Ok(out)
    }
    if !out.is_empty() { return Ok(out) }
    // no such word: where is it spoken of?
    let low = w.to_lowercase();
    for c in &all { if c.docs.to_lowercase().contains(&low) { let _ = writeln!(out, "    {}  {}", c.said(), first(&c.docs)); } }
    for (c, i) in each().filter(|(_, i)| i.docs.to_lowercase().contains(&low) || i.name.to_lowercase().contains(&low)).take(40) { out += &brief(c, i) }
    for (f, says) in FILES.iter().chain(&WORDS) { if says.to_lowercase().contains(&low) { let _ = writeln!(out, "    {f}  {says}"); } }
    if out.is_empty() { Err(Error::Failed(format!("nothing is called `{w}` and nothing speaks of it; `cargo carb help` tells where to begin"))) } else { Ok(format!("Nothing is called `{w}`, but these speak of it:\n\n{out}")) }
}
