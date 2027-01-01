//! What may leave the app as an address. It can come from anywhere, and a system opens programs and files by addresses too.
use alloc::string::String;
use carb::{Grow, Out};
const OPEN: [&str; 6] = ["https", "http", "mailto", "tel", "sms", "geo"];
/// Written so that nobody reads anything else in it: what ends a word somewhere, or an address, is a number. And for a place
/// the page with its map.
pub fn address(s: &str) -> Option<(String, Option<String>)> {
    // one nobody has written by hand: systems fail over them, each in its own way
    if s.len() > 1 << 14 { return None }
    let (kind, rest) = s.trim().split_once(':')?;
    let kind = *OPEN.iter().find(|k| k.eq_ignore_ascii_case(kind))?;
    let web = kind.starts_with("http");
    // of a page there is a machine it lies on; of the others there is something at all. What stands before a `@` is no
    // machine and looks like one, and to a browser `\` is `/`: who reads `https://bank.org@evil.org` takes the wrong one for it
    if rest.is_empty() || web && !rest.strip_prefix("//")?.starts_with(|c: char| c.is_ascii_alphanumeric() || !c.is_ascii() || c == '[') { return None }
    if web && rest.split(['/', '?', '#']).nth(2)?.contains(['@', '\\']) { return None }
    let (mut a, mut at) = (String::new(), rest.bytes());
    a.add(kind);
    a.add(':');
    while let Some(b) = at.next() {
        let plain = match b {
            0..32 | 127 => return None,
            // a number already, or a sign that stands for itself
            b'%' => at.clone().take(2).filter(u8::is_ascii_hexdigit).count() == 2,
            // of a page it is a place in it; `*100#` is a number to call
            b'#' => web,
            b' ' | b'"' | b'<' | b'>' | b'\\' | b'^' | b'`' | b'{' | b'|' | b'}' | 128.. => false,
            _ => true,
        };
        if plain { a.add(b as char); } else { a.add('%'); Out(&mut a).hex(b); }
    }
    let map = if kind == "geo" { Some(map(a.strip_prefix("geo:")?)?) } else { None };
    Some((a, map))
}
/// `55.75,37.61?z=15`, and what is to be found around there: `q=`.
fn map(s: &str) -> Option<String> {
    let (at, more) = s.split_once('?').unwrap_or((s, ""));
    let mut at = at.split(';').next()?.split(',');
    let (lat, lon) = (at.next().filter(|s| degrees(s, 90))?, at.next().filter(|s| degrees(s, 180))?);
    let said = |key: &str| more.split('&').find_map(|w| w.strip_prefix(key)?.strip_prefix('=')).filter(|s| !s.is_empty());
    let mut p = String::new();
    p.add("https://www.openstreetmap.org/");
    if let Some(q) = said("q") { for t in ["search?query=", q] { p.add(t); } return Some(p) }
    for t in ["?mlat=", lat, "&mlon=", lon, "#map="] { p.add(t); }
    Out(&mut p).num(said("z").and_then(|z| z.parse::<u32>().ok()).unwrap_or(15).max(1).min(19));
    for t in ["/", lat, "/", lon] { p.add(t); }
    Some(p)
}
fn degrees(s: &str, most: u32) -> bool {
    let s = s.strip_prefix('-').unwrap_or(s);
    let (whole, part) = s.split_once('.').unwrap_or((s, "0"));
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    digits(whole) && digits(part) && whole.parse::<u32>().is_ok_and(|n| n < most || n == most && part.bytes().all(|b| b == b'0'))
}

#[cfg(test)]
mod tests {
    use super::address;
    fn of(s: &str) -> Option<String> { address(s).map(|a| a.0) }
    #[test]
    fn only_six_kinds_ever_leave() {
        for s in ["https://a.org/b?c=d&e=f#g", "http://a.org:8080", "https://[::1]/", "mailto:me@a.org?subject=x%20y", "tel:+79001234567", "sms:+7900?body=x", "geo:55.75,37.61?z=15"] { assert_eq!(of(s).as_deref(), Some(s)) }
        for s in ["file:///c:/windows/system32/calc.exe", "javascript:alert(1)", "data:text/html,x", "ms-settings:", "intent://a#Intent;end", "content://a/b", "vbscript:x", "search-ms:query=x", "\\\\server\\share\\a.exe", "c:\\a.exe",
            "calc.exe", "-h", "", ":", "https", "https:", "https://", "https:a.org", "https:///a", "https://?a", "http:\\\\a.org", "https://bank.org@evil.org", "https://bank.org:000@evil.org/a", "https://bank.org\\@evil.org", "https://bank.org\\.evil.org/", "tel:", " file://a", "https ://a.org", "xhttps://a.org", "geo:"] { assert_eq!(of(s), None, "of {s}") }
    }
    #[test]
    fn an_address_is_one_word_for_everyone() {
        for (from, to) in [
            (" HTTPS://a.org/x \n", "https://a.org/x"), ("https://a.org/b c", "https://a.org/b%20c"), ("https://a.org/\" --run=calc.exe", "https://a.org/%22%20--run=calc.exe"),
            ("https://a.org/да", "https://a.org/%D0%B4%D0%B0"), ("https://a.org/100%", "https://a.org/100%25"), ("https://a.org/%zz%41", "https://a.org/%25zz%41"), ("https://a.org/@b\\c", "https://a.org/@b%5Cc"), ("https://a.org?q=@b#@c", "https://a.org?q=@b#@c"),
            ("tel:*100#", "tel:*100%23"), ("mailto:a@b.org?body=<b>`x`|{y}^", "mailto:a@b.org?body=%3Cb%3E%60x%60%7C%7By%7D%5E"),
        ] { assert_eq!(of(from).as_deref(), Some(to), "of {from}") }
        assert!(of(&("mailto:a@b.org?body=".to_owned() + &"x".repeat(16_000))).is_some() && of(&("mailto:a@b.org?body=".to_owned() + &"x".repeat(17_000))).is_none(), "how long one may be");
        for s in ["https://a.org/\r\nHost: b", "https://a.org/\0", "mailto:a@b.org\nBcc: c", "tel:\u{7f}1"] { assert_eq!(of(s), None, "of {s:?}") }
    }
    #[test]
    fn a_place_is_a_page_with_a_map_too() {
        const AT: &str = "https://www.openstreetmap.org/";
        for (from, to) in [
            ("55.75,37.61", "?mlat=55.75&mlon=37.61#map=15/55.75/37.61"), ("-33.8688,151.2093?z=9", "?mlat=-33.8688&mlon=151.2093#map=9/-33.8688/151.2093"),
            ("1,2,300;crs=wgs84;u=35?z=99", "?mlat=1&mlon=2#map=19/1/2"), ("90.0,-180", "?mlat=90.0&mlon=-180#map=15/90.0/-180"), ("1,2?z=x", "?mlat=1&mlon=2#map=15/1/2"),
            ("0,0?q=Красная площадь", "search?query=%D0%9A%D1%80%D0%B0%D1%81%D0%BD%D0%B0%D1%8F%20%D0%BF%D0%BB%D0%BE%D1%89%D0%B0%D0%B4%D1%8C"),
        ] { assert_eq!(address(&("geo:".to_owned() + from)).and_then(|a| a.1).as_deref(), Some((AT.to_owned() + to).as_str()), "of {from}") }
        for s in ["", "1", "1,", ",2", "91,0", "90.1,0", "0,181", "a,b", "1.,2", ".5,2", "--1,2", "1e3,2", "1/2,3", "99999999999,1"] { assert_eq!(of(&("geo:".to_owned() + s)), None, "of {s}") }
        assert_eq!(address("https://a.org").and_then(|a| a.1), None);
    }
}
