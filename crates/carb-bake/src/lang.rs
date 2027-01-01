//! The words of an app in all its languages: `lang/ru.toml`, `lang/en.toml`, one file for each. How they are written, and what comes
//! out of them, `carb::words` says.
use crate::{files, text, toml::{self, Entry, Value}};
use std::{collections::BTreeMap, fmt::Write, path::Path};

/// How a language counts whole things: which forms its words have, and when. As in CLDR, the common book of all systems; that it is
/// so, the browsers were asked.
pub struct Counts { pub tags: &'static str, pub forms: &'static [Form], /** the form for millions may be left out: it is the last one then */ pub millions: bool }
/// Its name, when it is meant if no one before it is, and the same as code.
pub struct Form { pub name: &'static str, pub is: fn(u32) -> bool, code: &'static str }
macro_rules! counts { ($n:ident: $($tags:literal $($millions:ident)? { $($name:literal if $is:expr),* })*) => { &[$(Counts { tags: $tags, millions: false $(|| { stringify!($millions); true })?, forms: &[$(Form { name: $name, is: |$n: u32| { let _ = $n; $is }, code: stringify!($is) }),*] }),*] } }
pub const COUNTS: &[Counts] = counts! { n:
    "ja zh yue ko vi th id ms jv su lo my km bo dz ig yo wo sg to" { "other" if true }
    "en de nl sv da nb no nn fi et el hu bg tr az uz kk ky tk ka eu gl sq mn sw af eo fo fy ku ks lb ml mr ne om or os pap ps rm sd so ta te ur vo xh yi ug ee ha nr ny sn ss st tn ts ve ia io kl nd sc ast ckb dv gsw" { "one" if n == 1, "other" if true }
    "fr" millions { "one" if n < 2, "many" if n != 0 && n % 1_000_000 == 0, "other" if true }
    "es it ca scn pt-PT" millions { "one" if n == 1, "many" if n != 0 && n % 1_000_000 == 0, "other" if true }
    "pt" millions { "one" if n < 2, "many" if n != 0 && n % 1_000_000 == 0, "other" if true }
    "hy hi bn fa am gu kn as zu ff kab ak ln mg nso pa ti wa bho guw doi pcm" { "one" if n < 2, "other" if true }
    "ru uk be" { "one" if n % 10 == 1 && n % 100 != 11, "few" if n % 10 > 1 && n % 10 < 5 && n % 100 / 10 != 1, "many" if true }
    "pl" { "one" if n == 1, "few" if n % 10 > 1 && n % 10 < 5 && n % 100 / 10 != 1, "many" if true }
    "sr hr bs" { "one" if n % 10 == 1 && n % 100 != 11, "few" if n % 10 > 1 && n % 10 < 5 && n % 100 / 10 != 1, "other" if true }
    "cs sk" { "one" if n == 1, "few" if n > 1 && n < 5, "other" if true }
    "sl" { "one" if n % 100 == 1, "two" if n % 100 == 2, "few" if n % 100 == 3 || n % 100 == 4, "other" if true }
    "lt" { "one" if n % 10 == 1 && n % 100 != 11, "few" if n % 10 > 1 && n % 100 / 10 != 1, "other" if true }
    "lv" { "zero" if n % 10 == 0 || n % 100 / 10 == 1, "one" if n % 10 == 1, "other" if true }
    "ro mo" { "one" if n == 1, "few" if n == 0 || n % 100 > 0 && n % 100 < 20, "other" if true }
    "mk is" { "one" if n % 10 == 1 && n % 100 != 11, "other" if true }
    "he" { "one" if n == 1, "two" if n == 2, "other" if true }
    "ar" { "zero" if n == 0, "one" if n == 1, "two" if n == 2, "few" if n % 100 > 2 && n % 100 < 11, "many" if n % 100 > 10, "other" if true }
    "cy" { "zero" if n == 0, "one" if n == 1, "two" if n == 2, "few" if n == 3, "many" if n == 6, "other" if true }
    "ga" { "one" if n == 1, "two" if n == 2, "few" if n > 2 && n < 7, "many" if n > 6 && n < 11, "other" if true }
    "gd" { "one" if n == 1 || n == 11, "two" if n == 2 || n == 12, "few" if n > 2 && n < 20, "other" if true }
    "mt" { "one" if n == 1, "two" if n == 2, "few" if n == 0 || n % 100 > 2 && n % 100 < 11, "many" if n % 100 > 10 && n % 100 < 20, "other" if true }
    "fil tl" { "one" if n % 10 != 4 && n % 10 != 6 && n % 10 != 9, "other" if true }
    "si" { "one" if n < 2, "other" if true }
};
/// All names of forms, in the order in which every language has them.
const FORMS: [&str; 6] = ["zero", "one", "two", "few", "many", "other"];
/// The flag of a language that says none, by the name of its file: the country that most people think of.
const FLAGS: &str = "am-am ar-ae az-az be-by bg-bg bn-bd cs-cz da-dk de-de el-gr en-us en-GB-gb es-es et-ee fa-ir fi-fi fr-fr he-il hi-in hr-hr hu-hu hy-am id-id it-it ja-jp ka-ge kk-kz ko-kr ky-kg lt-lt lv-lv mn-mn nb-no nl-nl no-no pl-pl pt-pt pt-BR-br ro-ro ru-ru sk-sk sr-rs sv-se tg-tj th-th tk-tm tr-tr uk-ua uz-uz vi-vn zh-cn";
/// How else systems and browsers call a language.
const ALSO: [(&str, &str); 6] = [("nb", "no nn"), ("no", "nb nn"), ("he", "iw"), ("id", "in"), ("fil", "tl"), ("zh-Hant", "zh-TW zh-HK zh-MO")];
/// Every flag there is (`carb::words::flags`).
const COUNTRIES: &str = "ae am az bd bg br by cn cz de dk ee es fi fr gb ge gr hr hu id il in ir it jp kg kr kz lt lv mn nl no pl pt ro rs ru se sk th tj tm tr ua us uz vn";

/// A text in pieces; every second one, from the second on, is the name of what the app puts there.
struct Said { line: usize, bits: Vec<String> }
enum Tree { Is(Said), /** by a number or by a word, each with its line */ By(Vec<(String, usize, Tree)>) }
struct File { tag: String, name: String, flag: Option<String>, words: Vec<(String, usize, Tree)> }
/// What a word is in all languages together. `puts`: what the app gives, but for the number; `which`: the words it chooses by, as they are first said.
#[derive(Default)]
struct Word { counts: bool, which: Vec<String>, has_n: bool, puts: Vec<String>, /** who said each of `puts` */ by: Vec<(usize, usize)> }

pub fn counts(tag: &str) -> Option<&'static Counts> { let of = |t: &str| COUNTS.iter().find(|c| c.tags.split(' ').any(|k| k == t)); of(tag).or_else(|| of(tag.split('-').next().unwrap_or(""))) }
/// Rust for all languages in the folder, and every letter they write. `first`: the language that is spoken when nobody has asked for one
/// that is there; it may stay unsaid while there is but one.
pub fn bake(dir: &Path, first: Option<&str>) -> Result<(String, String), Vec<String>> {
    let mut all = Vec::new();
    for f in files(dir).map_err(|e| vec![e])? { if let Some(tag) = f.file_name().and_then(|n| n.to_str()?.strip_suffix(".toml")) { all.push((tag.to_owned(), text(&f).map_err(|e| vec![e])?)) } }
    of(&all, first)
}
/// The same of files that are here already: how each is called, and what is in it.
pub fn of(said: &[(String, String)], first: Option<&str>) -> Result<(String, String), Vec<String>> {
    let (mut all, mut bad) = (Vec::new(), Vec::new());
    for (tag, s) in said { match toml::read(s) { Ok(t) => all.push(file(tag, t, &mut bad)), Err((line, e)) => bad.push(format!("lang/{tag}.toml:{line}: {e}")) } }
    if !bad.is_empty() { return Err(bad) }
    let has = || all.iter().map(|f| f.tag.as_str()).collect::<Vec<_>>().join(", ");
    match first {
        Some(l) if !all.iter().any(|f| f.tag == l) => return Err(vec![format!("Cargo.toml: `language = \"{l}\"`, and there is no `lang/{l}.toml`: there is {}", has())]),
        None if all.len() != 1 => return Err(vec![if all.is_empty() { "lang: there is no language in it: `ru.toml`, `en.toml`".into() } else { format!("Cargo.toml: which language is spoken where the person's own is not there? [package.metadata.carb] language = one of: {}", has()) }]),
        _ => {}
    }
    // the first one says what there is, and in what order
    all.sort_by_key(|f| (first.is_some_and(|l| l != f.tag), f.tag.clone()));
    let words = all.first().map(|f| f.words.iter().map(|w| w.0.clone()).collect::<Vec<_>>()).unwrap_or_default();
    let rust = rust(&all, &words, &mut bad);
    if !bad.is_empty() { return Err(bad) }
    let mut letters: String = all.iter().map(|f| f.name.as_str()).collect();
    for f in &all { for (_, _, t) in &f.words { each(t, &mut |s| letters.extend(s.bits.iter().step_by(2).map(String::as_str))) } }
    Ok((rust, letters))
}
fn each<'t>(t: &'t Tree, f: &mut dyn FnMut(&'t Said)) { match t { Tree::Is(s) => f(s), Tree::By(all) => for (_, _, t) in all { each(t, f) } } }
fn is_word(s: &str) -> bool { s.starts_with(|c: char| c.is_ascii_lowercase()) && s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') }
/// Those that a function cannot be called by.
const RUST: &str = "as async await break const continue crate dyn else enum extern false fn for gen if impl in let loop match mod move mut pub ref return self static struct super trait true type use where while abstract become box do final macro override priv try typeof unsized virtual yield";
fn file(tag: &str, t: toml::Table, bad: &mut Vec<String>) -> File {
    let mut f = File { tag: tag.into(), name: String::new(), flag: None, words: Vec::new() };
    let mut says = |line: usize, what: String| bad.push(format!("lang/{tag}.toml:{line}: {what}"));
    let mut parts = tag.split('-');
    let is_tag = parts.next().is_some_and(|p| (2..4).contains(&p.len()) && p.chars().all(|c| c.is_ascii_lowercase())) && parts.all(|p| (2..5).contains(&p.len()) && p.chars().all(|c| c.is_ascii_alphanumeric()));
    if !is_tag { says(1, "a language is called as everywhere: `ru`, `en`, `pt-BR`, `zh-Hant`".into()) }
    for Entry { key, line, value } in t {
        match (key.as_str(), value) {
            ("name", Value::Text(s)) => f.name = s,
            ("flag", Value::Text(s)) => { if !s.ends_with(".svg") && !COUNTRIES.split(' ').any(|c| c == s) { says(line, format!("there is no flag `{s}`; there are {COUNTRIES}, and an own one is a file beside this: `flag = \"own.svg\"`")) } f.flag = Some(s) }
            ("name" | "flag", _) => says(line, format!("`{key}` is about the language itself, and one text: `name = \"English\"`")),
            (k, _) if !is_word(k) || RUST.split(' ').any(|r| r == k) || k == concat!("un", "safe") => says(line, format!("`{k}` will be the name of a function, and cannot be: a-z, 0-9 and _, and no word of Rust")),
            (_, v) => if let Some(t) = tree(v, line, 0, &mut says) { f.words.push((key, line, t)) }
        }
    }
    if f.name.is_empty() { says(1, "how do its own people call the language? `name = \"English\"`".into()) }
    let of = |tag: &str| FLAGS.split(' ').filter_map(|f| f.rsplit_once('-')).find(|f| f.0 == tag);
    let country = of(tag).or_else(|| of(tag.split('-').next()?));
    f.flag = f.flag.or(country.map(|c| c.1.to_owned()));
    f
}
fn tree(v: Value, line: usize, deep: usize, says: &mut dyn FnMut(usize, String)) -> Option<Tree> {
    match v {
        Value::Text(s) => match bits(&s) { Ok(bits) => Some(Tree::Is(Said { line, bits })), Err(e) => { says(line, e); None } },
        Value::Table(t) => {
            let counts = t.iter().filter(|e| FORMS.contains(&e.key.as_str())).count();
            if t.is_empty() || counts != 0 && counts != t.len() { says(line, format!("either forms by number ({}) or words the app chooses by", FORMS.join(", "))); return None }
            if deep > 1 { says(line, "a text is chosen by one word and by one number at the most".into()); return None }
            let mut all = Vec::new();
            for Entry { key, line, value } in t {
                if !is_word(&key) { says(line, format!("`{key}` will be a name in Rust: a-z, 0-9 and _")); return None }
                all.push((key, line, tree(value, line, deep + 1, says)?))
            }
            Some(Tree::By(all))
        }
        Value::Other => { says(line, "here a text is to be, in quotes, or its forms: `{ one = \"{n} task\", other = \"{n} tasks\" }`".into()); None }
    }
}
/// `Привет, {name}!`; a bracket itself is written twice.
fn bits(s: &str) -> Result<Vec<String>, String> {
    let (mut all, mut now, mut c) = (Vec::new(), String::new(), s.chars().peekable());
    while let Some(k) = c.next() {
        match k {
            '{' | '}' if c.next_if_eq(&k).is_some() => now.push(k),
            '{' => {
                let name: String = std::iter::from_fn(|| c.next_if(|c| *c != '}' && *c != '{')).collect();
                if c.next() != Some('}') || !is_word(&name) || format!("t which {RUST}").split(' ').any(|r| r == name) { return Err(format!("`{{{name}` is no place for a word: `{{name}}`, in letters a-z; a bracket itself is written twice: `{{{{`")) }
                all.extend([std::mem::take(&mut now), name]);
            }
            '}' => return Err("a `}` without its `{`; a bracket itself is written twice: `}}`".into()),
            k if k.is_control() && k != '\n' => return Err("a sign that no one sees".into()),
            k => now.push(k),
        }
    }
    all.push(now);
    Ok(all)
}
/// `{he, she}` is `HeShe` everywhere, whatever is chosen by it.
fn camel(all: &[String]) -> String { all.iter().flat_map(|w| w.split('_')).map(|w| { let (a, b) = w.split_at(w.len().min(1)); a.to_uppercase() + b }).collect() }
/// The same words, in whatever order.
fn alike(a: &[String], b: &[String]) -> bool { a.len() == b.len() && a.iter().all(|a| b.contains(a)) }
/// What is chosen by a number, or by something else.
fn chosen(t: &Tree, by_number: bool) -> Option<&Vec<(String, usize, Tree)>> { let Tree::By(all) = t else { return None }; if all.iter().any(|a| FORMS.contains(&a.0.as_str())) == by_number { Some(all) } else { all.iter().find_map(|a| chosen(&a.2, by_number)) } }
/// The text for this choice and this form.
fn find<'t>(t: &'t Tree, which: Option<&str>, form: &str) -> Option<&'t Said> {
    match t { Tree::Is(s) => Some(s), Tree::By(all) => find(&all.iter().find(|a| a.0 == form || Some(a.0.as_str()) == which)?.2, which, form) }
}
fn rust(all: &[File], keys: &[String], bad: &mut Vec<String>) -> String {
    let at = |f: &File, line: usize| format!("lang/{}.toml:{line}", f.tag);
    // what each word is, by all of its languages
    let mut words: BTreeMap<&str, Word> = BTreeMap::new();
    let first = &all[0];
    for (i, f) in all.iter().enumerate() {
        for (k, line, _) in &f.words { if !keys.contains(k) { bad.push(format!("{}: `{k}` is not in lang/{}.toml", at(f, *line), first.tag)) } }
        for (k, line, _) in &first.words { if !f.words.iter().any(|w| w.0 == *k) { bad.push(format!("lang/{}.toml: there is no `{k}`; {} has it", f.tag, at(first, *line))) } }
        for (k, line, t) in &f.words {
            let w = words.entry(k).or_default();
            if let Some(its) = chosen(t, true) {
                w.counts = true;
                match counts(&f.tag) {
                    None => bad.push(format!("{}: how `{}` counts carb does not know; write it as one text", at(f, *line), f.tag)),
                    Some(c) => {
                        let has = c.forms.iter().map(|f| f.name).collect::<Vec<_>>().join(", ");
                        for (n, line, _) in its { if !c.forms.iter().any(|f| f.name == *n) { bad.push(format!("{}: whole things have no `{n}` in this language: they have {has}", at(f, *line))) } }
                        for n in c.forms.iter().filter(|n| !its.iter().any(|i| i.0 == n.name) && !(c.millions && n.name == "many")) { bad.push(format!("{}: `{k}` has no `{}`: in this language there are {has}", at(f, *line), n.name)) }
                    }
                }
            }
            if let Some(its) = chosen(t, false) {
                let its: Vec<String> = its.iter().map(|i| i.0.clone()).collect();
                if w.which.is_empty() { w.which = its } else if !alike(&its, &w.which) { bad.push(format!("{}: `{k}` is chosen by {}, and elsewhere by {}", at(f, *line), its.join(", "), w.which.join(", "))) }
            }
            each(t, &mut |s| for n in s.bits.iter().skip(1).step_by(2) {
                if n == "n" { w.has_n = true } else if !w.puts.contains(n) { w.puts.push(n.clone()); w.by.push((i, s.line)) }
            });
        }
    }
    for f in all { for (k, _, t) in &f.words { let Some(w) = words.get(k.as_str()) else { continue }; each(t, &mut |s| {
        let has = |n: &str| s.bits.iter().skip(1).step_by(2).any(|b| b == n);
        for (n, (i, line)) in w.puts.iter().zip(&w.by) { if !has(n) { bad.push(format!("{}: `{k}` has lost {{{n}}}; {} has it", at(f, s.line), at(&all[*i], *line))) } }
        // «одна задача» needs no number, a text without forms does
        if w.has_n && !w.counts && !has("n") { bad.push(format!("{}: `{k}` has lost {{n}}", at(f, s.line))) }
    }) } }
    if let Some((k, _)) = words.iter().find(|w| w.1.puts.len() > 7) { bad.push(format!("lang: `{k}` has more than eight places for words")) }
    if !bad.is_empty() { return String::new() }
    // one list of texts for each language, in the same order
    let used: Vec<&str> = FORMS.into_iter().filter(|f| words.values().any(|w| w.counts) && all.iter().any(|l| counts(&l.tag).is_some_and(|c| c.forms.iter().any(|c| c.name == *f)))).collect();
    let (mut texts, mut ends) = (vec![String::new(); all.len()], vec![vec![0usize]; all.len()]);
    let one = all.len() == 1;
    let (mut out, mut kinds, mut i) = (String::new(), Vec::<Vec<String>>::new(), 0);
    for k in keys {
        let w = &words[k.as_str()];
        let same = |x: &&Vec<String>| alike(x, &w.which);
        if !w.which.is_empty() && kinds.iter().find(same).is_none() { kinds.push(w.which.clone()) }
        let kind = kinds.iter().find(same);
        let (which, forms): (Vec<Option<&str>>, Vec<&str>) = (kind.map_or(vec![None], |k| k.iter().map(|k| Some(k.as_str())).collect()), if w.counts { used.clone() } else { vec![""] });
        // a text that is there but once stands where it is asked for, as if it were written there by hand
        let (alone, was) = (one && which.len() * forms.len() == 1, texts[0].len());
        for (l, f) in all.iter().enumerate() {
            let t = &f.words.iter().find(|x| x.0 == *k).expect("it was looked for").2;
            for which in &which { for form in &forms {
                // a form this language has not is never asked for; the one for millions may be as the last one is
                let is = !w.counts || counts(&f.tag).is_none_or(|c| c.forms.iter().any(|c| c.name == *form));
                if let Some(s) = find(t, *which, form).or_else(|| find(t, *which, "other")).filter(|_| is) {
                    for (j, b) in s.bits.iter().enumerate() {
                        if j % 2 == 0 { texts[l].push_str(b) } else { texts[l].push(if b == "n" { '\u{1}' } else { char::from(2 + w.puts.iter().position(|p| p == b).unwrap_or(0) as u8) }) }
                    }
                }
                if !alone { ends[l].push(texts[l].len()) }
            } }
        }
        let mut place = i.to_string();
        if kind.is_some() { let _ = write!(place, " + which as usize{}", if forms.len() > 1 { format!(" * {}", forms.len()) } else { String::new() }); }
        if w.counts && used.len() > 1 { place += " + self.form(n)" }
        let says = if alone { format!("{:?}", texts[0].split_off(was)) } else { format!("self.text({place})") };
        let is_plain = !w.has_n && w.puts.is_empty();
        let mut args = String::from("self");
        if !is_plain { args += ", t: &mut ::carb::Out" }
        if let Some(k) = kind { let _ = write!(args, ", which: {}", camel(k)); }
        if w.counts || w.has_n { args += if w.counts && used.len() < 2 && is_plain { ", _n: u32" } else { ", n: u32" } }
        for p in &w.puts { let _ = write!(args, ", {p}: impl ::carb::words::Put"); }
        let example = first.words.iter().find(|x| x.0 == *k).map(|x| { let mut s = String::new(); each(&x.2, &mut |t| { if s.is_empty() { for (j, b) in t.bits.iter().enumerate() { if j % 2 == 0 { s += &b.replace('\n', " ") } else { let _ = write!(s, "{{{b}}}"); } } } }); (x.1, s) }).unwrap_or_default();
        let _ = writeln!(out, "    /// «{}»: lang/{}.toml:{}", example.1, first.tag, example.0);
        if is_plain { let _ = writeln!(out, "    pub(crate) const fn {k}({args}) -> &'static str {{ {says} }}"); } else {
            let _ = writeln!(out, "    pub(crate) fn {k}({args}) {{ ::carb::words::fill(t, {says}, {}, &[{}]) }}", if w.has_n { "n" } else { "0" }, w.puts.iter().map(|p| format!("&{p}")).collect::<Vec<_>>().join(", "));
        }
        if !alone { i += which.len() * forms.len() }
    }
    let me = if one { "0" } else { "self.0 as usize" };
    // the language may stand in a message that anybody sees; a word is for the app alone, so the compiler tells of one that nobody says
    let mut s = String::from("/// The words of the app, in the language that it speaks: `lang/`.\n#[derive(Clone, Copy, PartialEq, Eq, Debug)]\n");
    s += if one { "pub struct Say;\n" } else { "pub struct Say(u8);\n" };
    for k in &kinds { let _ = writeln!(s, "#[derive(Clone, Copy, PartialEq, Eq, Debug)]\npub enum {} {{ {} }}", camel(k), k.iter().map(|k| camel(std::slice::from_ref(k))).collect::<Vec<_>>().join(", ")); }
    let _ = write!(s, "impl Say {{\n{out}");
    if i > 0 {
        let _ = writeln!(s, "    #[inline(never)]\n    const fn text(self, i: usize) -> &'static str {{");
        let int = if texts.iter().any(|t| t.len() > 65_535) { "u32" } else { "u16" };
        let _ = writeln!(s, "        static TEXTS: [&str; {}] = {texts:?};\n        static ENDS: [[{int}; {}]; {}] = {ends:?};", all.len(), i + 1, all.len());
        let _ = writeln!(s, "        let me = {me};\n        if me < {} && i < {i} {{ ::carb::words::cut(TEXTS[me], ENDS[me][i] as usize, ENDS[me][i + 1] as usize) }} else {{ \"\" }}\n    }}", all.len());
        if used.len() > 1 {
            let rule = |f: &File| counts(&f.tag).map_or("0".into(), |c| c.forms.iter().rev().fold(String::new(), |rest, f| { let i = used.iter().position(|u| *u == f.name).unwrap_or(0); if rest.is_empty() { i.to_string() } else { format!("if {} {{ {i} }} else {{ {rest} }}", f.code) } }));
            let _ = writeln!(s, "    /// How this language counts: one of {}.\n    const fn form(self, n: u32) -> usize {{ {} }}", used.join(", "), if one { rule(first) } else { format!("match self.0 {{ {}_ => {} }}", all.iter().enumerate().skip(1).map(|(i, f)| format!("{i} => {}, ", rule(f))).collect::<String>(), rule(first)) });
        }
    }
    // each kind of thing by itself: an app that shows no flags carries none
    let each = |s: &mut String, name: &str, is: &str, of: &dyn Fn(&File) -> String| { let _ = writeln!(s, "    fn {name}(self) -> {is} {{\n        static ALL: [{is}; {}] = [{}];\n        ALL.get({me}).copied().unwrap_or(ALL[0])\n    }}", all.len(), all.iter().map(of).collect::<Vec<_>>().join(", ")); };
    let _ = writeln!(s, "}}\nimpl ::carb::Value for Say {{ fn bits(self) -> u64 {{ ::carb::words::Speaks::at(self) as u64 }} }}\nimpl ::carb::words::Speaks for Say {{\n    const ALL: &'static [Say] = &[{}];\n    fn at(self) -> usize {{ {me} }}", if one { "Say".into() } else { (0..all.len()).map(|i| format!("Say({i})")).collect::<Vec<_>>().join(", ") });
    each(&mut s, "tag", "&'static str", &|f| format!("{:?}", f.tag));
    each(&mut s, "also", "&'static [&'static str]", &|f| format!("&{:?}", ALSO.iter().find(|a| a.0 == f.tag).map_or(Vec::new(), |a| a.1.split(' ').collect::<Vec<_>>())));
    each(&mut s, "name", "&'static str", &|f| format!("{:?}", f.name));
    each(&mut s, "flag", "Option<&'static ::carb::Art>", &|f| match &f.flag { None => "None".into(), Some(p) if p.ends_with(".svg") => format!("Some(&::carb::art!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/lang/\", {p:?})))"), Some(c) => format!("Some(&::carb::words::flags::{})", c.to_uppercase()) });
    s += "}\n";
    s
}
#[cfg(test)]
fn made(files: &[(&str, &str)], first: Option<&str>) -> Result<(String, String), Vec<String>> { of(&files.iter().map(|(t, s)| (t.to_string(), format!("name = \"{t}\"\n{s}"))).collect::<Vec<_>>(), first) }
#[test]
fn what_one_language_lacks_is_said_with_file_and_line() {
    let bad = |files: &[(&str, &str)]| made(files, Some("ru")).err().unwrap_or_default().join("\n");
    let ru = ("ru", "save = \"Сохранить\"\nhello = \"Привет, {name}!\"\ntasks = { one = \"{n} задача\", few = \"{n} задачи\", many = \"{n} задач\" }\ncame = { he = \"пришёл {who}\", she = \"пришла {who}\" }");
    let en = "save = \"Save\"\nhello = \"Hello, {name}!\"\ntasks = { one = \"{n} task\", other = \"{n} tasks\" }\ncame = \"{who} came\"";
    assert_eq!(bad(&[ru, ("en", en)]), "");
    for (was, is, says) in [
        ("save = \"Save\"\n", "", "lang/en.toml: there is no `save`; lang/ru.toml:2 has it"),
        ("save", "safe", "lang/en.toml:2: `safe` is not in lang/ru.toml"),
        ("Hello, {name}!", "Hello!", "lang/en.toml:3: `hello` has lost {name}; lang/ru.toml:3 has it"),
        ("Hello, {name}", "Hello, {nome}", "lang/ru.toml:3: `hello` has lost {nome}; lang/en.toml:3 has it"),
        ("one = \"{n} task\", ", "", "lang/en.toml:4: `tasks` has no `one`: in this language there are one, other"),
        ("one = ", "few = \"\", one = ", "lang/en.toml:4: whole things have no `few` in this language: they have one, other"),
        ("\"{who} came\"", "{ he = \"{who} came\", it = \"{who}\" }", "lang/en.toml:5: `came` is chosen by he, it, and elsewhere by he, she"),
        ("\"{who} came\"", "{ he = \"{who} came\", other = \"{who}\" }", "lang/en.toml:5: either forms by number"),
        ("save", "type", "lang/en.toml:2: `type` will be the name of a function"), ("save", "saveAll", "lang/en.toml:2: `saveAll` will be the name of a function"),
        ("\"Save\"", "\"Save {\"", "lang/en.toml:2: `{` is no place"), ("\"Save\"", "\"Save {Name}\"", "is no place"), ("\"Save\"", "\"Save }\"", "a `}` without its `{`"), ("\"Save\"", "7", "lang/en.toml:2: here a text is to be"),
        ("\"Save\"", "\"Save", "lang/en.toml:2: a text without its \""), ("save", "flag = \"xx\"\nsave", "lang/en.toml:2: there is no flag `xx`"), ("save", "name = \"a\"\nsave", "lang/en.toml:2: `name` is said twice"),
        ("save", "flag = 7\nsave", "lang/en.toml:2: `flag` is about the language itself, and one text"),
    ] { let said = bad(&[ru, ("en", &en.replacen(was, is, 1))]); assert!(said.contains(says), "{is}: {said}") }
    // all of it at once, so nobody mends one thing after another
    assert_eq!(bad(&[ru, ("en", "")]).lines().count(), 4);
    let of = |files: &[(&str, &str)], first| made(files, first).err().unwrap_or_default().join("\n");
    assert!(of(&[("ru", ""), ("en", "")], None).contains("which language is spoken where the person's own is not there"));
    assert!(of(&[("ru", ""), ("en", "")], Some("de")).contains("there is no `lang/de.toml`: there is ru, en"));
    assert!(of(&[], None).contains("there is no language in it") && of(&[("russian", "")], None).contains("a language is called as everywhere"));
    assert!(self::of(&[("ru".into(), String::new())], None).err().unwrap_or_default().join("").contains("how do its own people call the language"));
}
#[test]
fn a_language_alone_is_not_chosen() {
    let (rust, letters) = made(&[("ru", "a = \"Ж{{x}}\"\nb = { one = \"{n} я\", few = \"{n} ю\", many = \"э\" }")], None).unwrap();
    assert!(rust.contains("struct Say;") && !rust.contains("self.0") && rust.contains("-> &'static str { \"Ж{x}\" }") && rust.contains("[\"\\u{1} я\\u{1} юэ\"]"), "{rust}");
    assert!("Жxяюэru".chars().all(|c| letters.contains(c)) && !letters.contains('n'), "{letters}");
}
