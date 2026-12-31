//! No desktop has a sheet. What opens an address the portal knows; without one, the program every desktop has for this.
use alloc::{boxed::Box, string::String};
use carb_linux::{aside, bus::{Put, portal}, news, shown};
use core::sync::atomic::Ordering::Relaxed;
pub fn open() {}
pub fn can() -> bool { false }
pub fn text(_: &str) {}
pub fn file(_: &str, _: &str, _: &[u8]) {}
pub fn show(a: String, map: Option<String>) -> bool { aside(Box::new(move || if !way(&a, map.as_deref(), ask, shown) { crate::FAILED.store(true, Relaxed); news() })); true }
/// 0: it is open; 1: the person has turned away; 2: there is no program for it. `None`: there is no portal.
fn ask(a: &str) -> Option<u32> { let mut b = Put::default(); b.s("").s(a).many(8, |_| {}); portal("org.freedesktop.portal.OpenURI", "OpenURI", "ssa{sv}", b, |mut b| b.u()) }
/// Whether something shows it.
fn way(a: &str, map: Option<&str>, ask: impl Fn(&str) -> Option<u32>, shown: impl Fn(&str) -> bool) -> bool {
    let done = |said: Option<u32>| said.is_some_and(|n| n < 2);
    let said = ask(a);
    done(said) || said.is_some() && map.is_some_and(|m| done(ask(m))) || shown(map.unwrap_or(a))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_place_nobody_shows_is_a_map() {
        let went = |map: Option<&str>, says: fn(&str) -> Option<u32>| { let mut s = String::new(); let all = std::cell::RefCell::new(&mut s); way("a", map, |a| { all.borrow_mut().push_str(a); says(a) }, |a| { let mut s = all.borrow_mut(); s.push('!'); s.push_str(a); true }); s };
        assert_eq!(went(Some("m"), |_| Some(0)), "a", "there is a program for it");
        assert_eq!(went(None, |_| Some(1)), "a", "the person has turned away");
        assert_eq!(went(Some("m"), |a| Some(if a == "a" { 2 } else { 0 })), "am", "no program shows places, and a browser shows the map");
        assert_eq!(went(Some("m"), |_| None), "a!m", "no portal");
        assert_eq!(went(None, |_| None), "a!a", "no portal");
        assert_eq!(went(None, |_| Some(2)), "a!a", "the portal knows no program");
        assert!(!way("a", None, |_| Some(2), |_| false) && way("a", None, |_| Some(1), |_| false), "nothing shows it, and nobody hears of that");
    }
}
