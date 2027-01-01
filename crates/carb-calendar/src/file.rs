//! The file (RFC 5545). Its lines are of 75 bytes at most; what goes on begins with a space in the next one.
use crate::Event;
use alloc::string::String;
use carb::{Grow, Out};
pub const NAME: &str = "event.ics";
/// Year, month, day: the calendar of the whole world, begun in March, so the day that comes every four years is the last one.
fn date(day: u32) -> [u32; 3] {
    let n = day as u64 + 719_468;
    let (era, left) = (n / 146_097, n % 146_097);
    let year = (left - left / 1460 + left / 36_524 - left / 146_096) / 365;
    let left = left - (365 * year + year / 4 - year / 100);
    let m = (5 * left + 2) / 153;
    let month = if m < 10 { m + 3 } else { m - 9 };
    [(era * 400 + year + (month < 3) as u64) as u32, month as u32, (left - (153 * m + 2) / 5 + 1) as u32]
}
fn two(t: &mut Out, n: u32) { if n < 10 { t.str("0"); } t.num(n); }
fn day(t: &mut Out, n: u32) { let [y, m, d] = date(n); for z in [1000, 100, 10] { if y < z { t.str("0"); } } t.num(y); two(t, m); two(t, d) }
fn moment(t: &mut Out, n: u64) { day(t, (n / 1440) as u32); t.str("T"); two(t, (n % 1440 / 60) as u32); two(t, (n % 60) as u32); t.str("00"); }
/// A line, ended and broken where it is too long. In what a person has written, signs that mean something to the file stand for themselves.
fn line(all: &mut String, name: &str, says: impl FnOnce(&mut Out), free: bool) {
    let mut s = String::new();
    says(&mut Out(&mut s));
    all.add(name);
    let mut n = name.len();
    for c in s.chars() {
        let (first, c) = match c { '\\' | ';' | ',' if free => ("\\", c), '\n' => ("\\", 'n'), c if c < ' ' => continue, c => ("", c) };
        let long = first.len() + c.len_utf8();
        if n + long > 75 { all.add("\r\n "); n = 1 }
        all.add(first);
        all.add(c);
        n += long
    }
    all.add("\r\n")
}
pub fn of(e: &Event) -> String {
    let mut all = String::new();
    let from = e.day as u64 * 1440 + e.minute as u64;
    // what it is about: the same once more takes the place of the first, and is no second one
    let mut mark = 0xcbf2_9ce4_8422_2325u64;
    for b in [e.title, e.place, e.note].into_iter().flat_map(|s| s.bytes().chain([0])).chain(from.to_le_bytes()).chain(e.minutes.to_le_bytes()) { mark = (mark ^ b as u64).wrapping_mul(0x100_0000_01b3) }
    all.add("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//carb//EN\r\nBEGIN:VEVENT\r\n");
    line(&mut all, "UID:", |t| { t.num((mark >> 32) as u32); t.str("-"); t.num(mark as u32); t.str("@carb"); }, false);
    line(&mut all, "DTSTAMP:", |t| { moment(t, from); t.str("Z"); }, false);
    if e.minutes == 0 {
        line(&mut all, "DTSTART;VALUE=DATE:", |t| day(t, e.day), false);
        line(&mut all, "DTEND;VALUE=DATE:", |t| day(t, e.day.saturating_add(1)), false)
    } else {
        line(&mut all, "DTSTART:", |t| moment(t, from), false);
        line(&mut all, "DTEND:", |t| moment(t, from + e.minutes as u64), false)
    }
    for (name, says) in [("SUMMARY:", e.title), ("LOCATION:", e.place), ("DESCRIPTION:", e.note)] { if !says.is_empty() { line(&mut all, name, |t| { t.str(says); }, true) } }
    all.add("END:VEVENT\r\nEND:VCALENDAR\r\n");
    all
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{string::ToString, vec::Vec};
    #[test]
    fn every_day_has_its_date() {
        let (mut y, mut m, mut d) = (1970, 1, 1);
        for n in 0..200_000 {
            assert_eq!(date(n), [y, m, d]);
            let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
            d += 1;
            if d > [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m as usize - 1] { (d, m) = (1, m + 1) }
            if m > 12 { (y, m) = (y + 1, 1) }
        }
    }
    #[test]
    fn a_calendar_reads_what_was_said() {
        let long = "Обед, долгий; с \\ косой\nи ещё строкой ".repeat(9);
        let e = Event { title: &long, place: "Кафе", note: "", day: 20_817, minute: 23 * 60 + 30, minutes: 45 };
        let s = of(&e);
        assert!(s.lines().all(|l| l.len() <= 75) && s.matches("\r\n").count() == s.matches('\n').count(), "{s}");
        let whole = s.replace("\r\n ", "");
        let find = |name: &str| whole.lines().find_map(|l| l.strip_prefix(name)).map(ToString::to_string);
        assert_eq!([find("DTSTART:"), find("DTEND:"), find("LOCATION:"), find("DESCRIPTION:")], [Some("20261230T233000".into()), Some("20261231T001500".into()), Some("Кафе".into()), None]);
        assert_eq!(find("SUMMARY:").unwrap(), long.replace('\\', "\\\\").replace(',', "\\,").replace(';', "\\;").replace('\n', "\\n"));
        assert_eq!(of(&e), s);
        assert_ne!(find("UID:"), of(&Event { minute: 5, ..e }).lines().find_map(|l| l.strip_prefix("UID:")).map(ToString::to_string), "two are one");
        let day = of(&Event { title: "a", day: 20_817, ..Event::default() });
        let lines: Vec<&str> = day.lines().filter(|l| l.contains("DATE")).collect();
        assert_eq!(lines, ["DTSTART;VALUE=DATE:20261230", "DTEND;VALUE=DATE:20261231"], "{day}");
    }
}
