//! TOML as people write it by hand: `Cargo.toml` and the files of the languages. A build script of an app takes nothing foreign
//! along, so it is read here; that it reads what others read, the tests of the tool say (`toml_is_read_as_others_read_it`).
use std::collections::BTreeMap;

#[derive(Clone, PartialEq, Debug)]
pub enum Value { Text(String), Table(Table), /** a number, a list, a date: nobody here asks for them */ Other }
#[derive(Clone, PartialEq, Debug)]
pub struct Entry { pub key: String, /** counted from 1 */ pub line: usize, pub value: Value }
/// In the order in which it was written.
pub type Table = Vec<Entry>;

pub fn get<'t>(t: &'t [Entry], key: &str) -> Option<&'t Value> { t.iter().find(|e| e.key == key).map(|e| &e.value) }
/// The table at the end of this way; what is not there is empty.
pub fn table<'t>(t: &'t [Entry], way: &[&str]) -> &'t [Entry] { way.iter().fold(t, |t, k| match get(t, k) { Some(Value::Table(t)) => t, _ => &[] }) }

type Bad = (usize, String);
struct Reader<'s> { left: &'s str, line: usize }
/// What has made a table: a value in `{}`, words with points under this heading, a heading of its own, one of a table in it.
#[derive(PartialEq)]
enum By { Itself, Points(usize), Heading, Within }
type Made = BTreeMap<Vec<String>, By>;
/// Where it is not to be understood: the line, and why.
pub fn read(s: &str) -> Result<Table, Bad> {
    let (mut r, mut all, mut at, mut lists, mut made) = (Reader { left: s, line: 1 }, Table::new(), Vec::new(), 0, Made::new());
    loop {
        r.gap(true);
        if r.left.is_empty() { return Ok(all) }
        let line = r.line;
        if r.takes("[") {
            let list = r.takes("[");
            at = r.key()?;
            if !r.takes(if list { "]]" } else { "]" }) { return Err((line, "a `[` without its `]`".into())) }
            // each of a list of tables is one of its own
            if list { lists += 1; at.insert(0, format!("[{lists}]")) }
            head(&mut all, &at, line, &mut made)?;
            lists += 1;
        } else {
            let key = r.key()?;
            if !r.takes("=") { return Err((line, "a word, and no `=` after it".into())) }
            let v = r.value()?;
            put(&mut all, (&at, lists), &key, line, v, &mut made)?;
        }
        r.gap(false);
        if !r.left.is_empty() && !r.left.starts_with(['\n', '\r']) { return Err((r.line, format!("what is `{}` here?", r.left.lines().next().unwrap_or("").trim_end()))) }
    }
}
fn twice<T>(line: usize, k: &str) -> Result<T, Bad> { Err((line, format!("`{k}` is said twice"))) }
/// The table at the end of the way, made where it is not.
fn go<'t>(mut t: &'t mut Table, way: &[String], line: usize) -> Result<&'t mut Table, Bad> {
    for k in way {
        let i = t.iter().position(|e| e.key == *k).unwrap_or_else(|| { t.push(Entry { key: k.clone(), line, value: Value::Table(Table::new()) }); t.len() - 1 });
        let Value::Table(next) = &mut t[i].value else { return twice(line, k) };
        t = next
    }
    Ok(t)
}
fn head(t: &mut Table, way: &[String], line: usize, made: &mut Made) -> Result<(), Bad> {
    for n in 1..=way.len() {
        let (by, last) = (made.get(&way[..n]), n == way.len());
        if by == Some(&By::Itself) || last && !matches!(by, None | Some(By::Within)) { return twice(line, &way[n - 1]) }
        if last || by.is_none() { made.insert(way[..n].to_vec(), if last { By::Heading } else { By::Within }); }
    }
    go(t, way, line).map(|_| ())
}
/// `under`: the heading above it, and its number.
fn put(t: &mut Table, under: (&[String], usize), key: &[String], line: usize, value: Value, made: &mut Made) -> Result<(), Bad> {
    let (all, Some((last, way))) = ([under.0, key].concat(), key.split_last()) else { return Ok(()) };
    for n in 1..=way.len() { if *made.entry(all[..under.0.len() + n].to_vec()).or_insert(By::Points(under.1)) != By::Points(under.1) { return twice(line, &way[n - 1]) } }
    let t = go(t, &all[..all.len() - 1], line)?;
    if t.iter().any(|e| e.key == *last) { return twice(line, last) }
    if let Value::Table(_) = value { made.insert(all, By::Itself); }
    t.push(Entry { key: last.clone(), line, value });
    Ok(())
}
impl<'s> Reader<'s> {
    fn bad<T>(&self, what: &str) -> Result<T, Bad> { Err((self.line, what.into())) }
    fn next(&mut self) -> Option<char> { let c = self.left.chars().next()?; self.left = &self.left[c.len_utf8()..]; self.line += (c == '\n') as usize; Some(c) }
    fn takes(&mut self, s: &str) -> bool { if let Some(left) = self.left.strip_prefix(s) { self.left = left; true } else { false } }
    /// Spaces and remarks, and new lines where there may be some.
    fn gap(&mut self, lines: bool) {
        while let Some(c) = self.left.chars().next() {
            match c {
                ' ' | '\t' => {}
                '\n' | '\r' if lines => {}
                '#' => { while !self.left.is_empty() && !self.left.starts_with('\n') { self.next(); } continue }
                _ => break,
            }
            self.next();
        }
    }
    /// `a`, `a-b`, `"a b"`, and several with points between them. What stands around it is taken too.
    fn key(&mut self) -> Result<Vec<String>, Bad> {
        let mut all = Vec::new();
        loop {
            self.gap(false);
            if ["\"\"\"", "'''"].iter().any(|q| self.left.starts_with(q)) { return self.bad("a word of one line is to begin here") }
            all.push(if self.left.starts_with(['"', '\'']) { self.string()? } else {
                let n = self.left.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-')).unwrap_or(self.left.len());
                let (k, left) = self.left.split_at(n);
                if k.is_empty() { return self.bad("here a word is to begin a line: `word = \"text\"`; other letters than a-z stand in quotes") }
                self.left = left;
                k.to_owned()
            });
            self.gap(false);
            if !self.takes(".") { return Ok(all) }
        }
    }
    fn value(&mut self) -> Result<Value, Bad> {
        self.gap(false);
        match self.left.chars().next() {
            Some('"' | '\'') => self.string().map(Value::Text),
            Some('[') => { self.next(); self.many("]", |r| r.value().map(|_| ()))?; Ok(Value::Other) }
            Some('{') => {
                self.next();
                let (mut t, mut made) = (Table::new(), Made::new());
                self.many("}", |r| {
                    let (line, key) = (r.line, r.key()?);
                    if !r.takes("=") { return r.bad("a word, and no `=` after it") }
                    let v = r.value()?;
                    put(&mut t, (&[], 0), &key, line, v, &mut made)
                })?;
                Ok(Value::Table(t))
            }
            _ => {
                let n = self.left.find([',', ']', '}', '#', '\n', '\r']).unwrap_or(self.left.len());
                let (v, left) = self.left.split_at(n);
                self.left = left;
                let v = v.trim();
                if v == "true" || v == "false" || v.starts_with(|c: char| c.is_ascii_digit() || c == '+' || c == '-') || v == "inf" || v == "nan" { Ok(Value::Other) } else { self.bad("a text stands in quotes: `word = \"text\"`") }
            }
        }
    }
    /// What stands in brackets, with commas between and maybe one after the last.
    fn many(&mut self, end: &str, mut one: impl FnMut(&mut Self) -> Result<(), Bad>) -> Result<(), Bad> {
        let from = self.line;
        loop {
            self.gap(true);
            if self.takes(end) { return Ok(()) }
            if !self.left.is_empty() { one(self)? }
            self.gap(true);
            if self.takes(end) { return Ok(()) }
            if !self.takes(",") { return if self.left.is_empty() { Err((from, format!("a bracket without its `{end}`"))) } else { self.bad(&format!("here a `,` or a `{end}` is to be")) } }
        }
    }
    fn string(&mut self) -> Result<String, Bad> {
        let (from, long) = (self.line, ["\"\"\"", "'''"].into_iter().find(|q| self.takes(q)));
        let end = long.unwrap_or_else(|| if self.takes("\"") { "\"" } else { self.next(); "'" });
        // what begins on the next line begins there
        if long.is_some() && !self.takes("\r\n") { self.takes("\n"); }
        let mut s = String::new();
        loop {
            if self.takes(end) {
                // of four or five quotes the first ones are part of the text
                if long.is_some() { while self.left.starts_with(&end[..1]) { s.push_str(&end[..1]); self.next(); } }
                return Ok(s)
            }
            let Some(c) = self.next().filter(|c| long.is_some() || *c != '\n') else { return Err((from, format!("a text without its {end} at the end"))) };
            if c != '\\' || end.starts_with('\'') { s.push(c); continue }
            let code = |r: &mut Self, n: usize| { let v = r.left.get(..n).and_then(|h| char::from_u32(u32::from_str_radix(h, 16).ok()?)); if v.is_some() { r.left = &r.left[n..] } v };
            let c = match self.next() {
                Some('n') => '\n', Some('t') => '\t', Some('r') => '\r', Some('b') => '\u{8}', Some('f') => '\u{c}', Some('e') => '\u{1b}', Some(c @ ('"' | '\\')) => c,
                Some('x') => code(self, 2).unwrap_or('\0'), Some('u') => code(self, 4).unwrap_or('\0'), Some('U') => code(self, 8).unwrap_or('\0'),
                // the line goes on where the next one has its first letter
                Some(c) if long.is_some() && c.is_whitespace() => { self.left = self.left.trim_start_matches([' ', '\t']); if c != '\n' && !self.left.starts_with(['\n', '\r']) { return self.bad("after `\\` the line is to end") } self.gap_in_text(); continue }
                _ => return self.bad("`\\` stands before n, t, \", \\ or u and four digits only; for itself it is written twice"),
            };
            if c == '\0' { return self.bad("no letter has this number") }
            s.push(c)
        }
    }
    fn gap_in_text(&mut self) { while self.left.starts_with(char::is_whitespace) { self.next(); } }
}
#[test]
fn what_is_wrong_is_said_with_its_line() {
    let bad = |s: &str| read(s).err().unwrap_or((0, "nothing".into()));
    for (s, line, says) in [
        ("a = 1\nb \"x\"", 2, "no `=`"), ("a = \"x", 1, "without its \""), ("\na = \"x\nb = 1", 2, "without its \""), ("a = привет", 1, "stands in quotes"), ("ключ = \"a\"", 1, "other letters than a-z"),
        ("a = { b = \"1\"\nc = 2 }", 2, "a `,` or a `}`"), ("a = { b = \"1\",\n", 1, "without its `}`"), ("a = \"1\"\na = \"2\"", 2, "`a` is said twice"), ("a = \"1\" b", 1, "what is `b` here"), ("a = \"\\q\"", 1, "for itself it is written twice"),
        ("[a", 1, "without its `]`"), ("a = 1\n[a]", 2, "said twice"), ("a = \"\\ud800\"", 1, "no letter has this number"),
        ("\"\"\"a\"\"\" = \"b\"", 1, "a word of one line is to begin here"), ("a = { b \"1\" }", 1, "a word, and no `=` after it"), ("a = \"\"\"\nb\n", 1, "without its \"\"\""), ("a = \"\\uzzzz\"", 1, "no letter has this number"), ("a = \"\\x4\"", 1, "no letter has this number"),
    ] { let (l, e) = bad(s); assert!(l == line && e.contains(says), "{s:?}: {l}: {e}") }
}
