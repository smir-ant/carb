//! `tools.lock` rows: parsed strictly, validated once, selected per host.
use super::Error;

/// Hosts a row may name; `any` = one archive for every host.
const HOSTS: [&str; 3] = ["linux-x86_64", "windows-x86_64", "any"];
const KEYS: [&str; 6] = ["name", "version", "host", "url", "sha256", "install"];

/// One `[[tool]]` row.
#[derive(Debug, PartialEq, Eq)]
pub struct Row { pub name: String, pub version: String, pub host: String, pub url: String, /** none: not pinned yet, and `fetch` prints the value to write */ pub sha256: String, pub install: String }
impl Row {
    /// Unpacked archive (`.zip`) or a single file kept as `<install>/<file name of url>`.
    pub fn is_zip(&self) -> bool { self.url.ends_with(".zip") }
    /// Last path segment of the url (the download's file name).
    pub fn file_name(&self) -> &str { self.url.rsplit('/').next().unwrap_or_default() }
}
fn bad(what: String) -> Error { Error::Failed(format!("the list of tools: {what}")) }

/// The host string of this machine.
pub fn host() -> Result<&'static str, Error> {
    let this = format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH);
    HOSTS.into_iter().find(|h| *h == this).ok_or_else(|| Error::Failed(format!("there are no tools for {this}")))
}

/// Validates the whole file; any malformed row fails it (no partial lock).
pub fn parse(all: toml::Table) -> Result<Vec<Row>, Error> {
    let mut rows: Vec<Row> = Vec::new();
    for (key, value) in all {
        let toml::Value::Array(items) = value else { return Err(bad(format!("`{key}` is not an array of `[[tool]]` rows"))) };
        if key != "tool" { return Err(bad(format!("unknown key `{key}`"))) }
        for item in items { rows.push(row(item.as_table().ok_or_else(|| bad("a `tool` is not a table".into()))?)?) }
    }
    // one version per tool, and either one `any` row or per-host rows, each host at most once
    for (i, a) in rows.iter().enumerate() {
        for b in rows.iter().skip(i + 1).filter(|b| b.name == a.name) {
            if a.version != b.version { return Err(bad(format!("`{}` is pinned at two versions", a.name))) }
            if a.host == b.host || a.host == "any" || b.host == "any" { return Err(bad(format!("`{}` has two rows for one host", a.name))) }
        }
    }
    Ok(rows)
}
fn row(t: &toml::Table) -> Result<Row, Error> {
    if let Some(k) = t.keys().find(|k| !KEYS.contains(&k.as_str())) { return Err(bad(format!("unknown key `{k}` in a `[[tool]]` row"))) }
    let get = |k: &str| t.get(k).and_then(|v| v.as_str()).map(str::to_owned).ok_or_else(|| bad(format!("a `[[tool]]` row lacks string `{k}`")));
    let r = Row { name: get("name")?, version: get("version")?, host: get("host")?, url: get("url")?, sha256: get("sha256")?, install: get("install")? };
    let only = |s: &str, more: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || more.as_bytes().contains(&b));
    let low = |s: &str| !s.bytes().any(|b| b.is_ascii_uppercase());
    let wrong = [
        (only(&r.name, "-") && low(&r.name), "name must be [a-z0-9-]+"),
        (only(&r.version, ".+-_"), "version must be exact: [A-Za-z0-9.+-_]+"),
        (HOSTS.contains(&r.host.as_str()), "host must be linux-x86_64, windows-x86_64 or any"),
        (r.url.starts_with("https://") && only(r.file_name(), ".+-_"), "url must be https:// and end in a plain file name"),
        (r.sha256.is_empty() || r.sha256.len() == 64 && low(&r.sha256) && r.sha256.bytes().all(|b| b.is_ascii_hexdigit()), "sha256 must be 64 lowercase hex digits (or empty before pinning)"),
        (r.install == format!(".tools/{}-{}", r.name, r.version), "install must be `.tools/<name>-<version>`"),
    ].into_iter().find(|w| !w.0);
    match wrong { Some((_, what)) => Err(bad(format!("`{}` ({}): {what}", r.name, r.host))), None => Ok(r) }
}

/// Rows this host installs.
pub fn for_host<'a>(rows: &'a [Row], host: &'a str) -> impl Iterator<Item = &'a Row> { rows.iter().filter(move |r| r.host == host || r.host == "any") }
/// The one row of `name` serving `host`.
pub fn find<'a>(rows: &'a [Row], name: &str, host: &'a str) -> Result<&'a Row, Error> {
    for_host(rows, host).find(|r| r.name == name).ok_or_else(|| bad(format!("no `{name}` for {host}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    const SHA: &str = "0000000000000000000000000000000000000000000000000000000000000000";
    fn one(extra: &str) -> String {
        format!(
            "[[tool]]\nname = \"kit\"\nversion = \"r28c\"\nhost = \"windows-x86_64\"\nurl = \"https://example.org/a/kit-r28c-windows.zip\"\nsha256 = \"{SHA}\"\n\
             install = \".tools/kit-r28c\"\n{extra}"
        )
    }
    fn parse(t: &str) -> Result<Vec<Row>, Error> { super::parse(t.parse().unwrap()) }

    #[test]
    fn parses_a_valid_row() {
        let rows = parse(&one("")).unwrap();
        assert_eq!((rows.len(), rows[0].is_zip(), rows[0].file_name()), (1, true, "kit-r28c-windows.zip"));
        assert!(find(&rows, "kit", "windows-x86_64").is_ok());
        for (name, host) in [("kit", "linux-x86_64"), ("jdk", "windows-x86_64")] { assert_eq!(find(&rows, name, host).unwrap_err().to_string(), format!("the list of tools: no `{name}` for {host}")) }
    }
    #[test]
    fn rejects_unknown_keys_and_bad_fields() {
        assert!(parse(&one("extra = \"x\"\n")).is_err());
        for (from, to) in [(".tools/kit-r28c", ".tools/kit"), ("https://", "http://"), (SHA, "ABC"), (SHA, &SHA.replacen('0', "A", 1)), ("windows-x86_64", "macos"), ("name = \"kit\"", "name = \"Kit\""), ("windows.zip", "windows .zip")] {
            assert!(parse(&one("").replace(from, to)).is_err(), "{from} -> {to}");
        }
        for t in ["[tool]\nname = \"x\"\n", "[[data]]\nname = \"x\"\n"] { assert!(parse(t).is_err()) }
    }
    #[test]
    fn empty_sha_is_unpinned_not_malformed() { assert_eq!(parse(&one("").replace(SHA, "")).unwrap()[0].sha256, ""); }
    #[test]
    fn rejects_overlapping_or_split_version_rows() {
        let linux = one("").replace("windows-x86_64", "linux-x86_64");
        let with = |second: &str| parse(&(one("") + second));
        assert!(with(&one("")).is_err());
        assert!(with(&one("").replace("windows-x86_64", "any")).is_err());
        assert_eq!(with(&linux).unwrap().len(), 2);
        assert!(with(&linux.replace("r28c", "r29")).is_err());
    }
}
