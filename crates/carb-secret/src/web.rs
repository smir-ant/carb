use super::{Relaxed, SAID, came};
use carb_web::{Word::S, ask as asks, brought, give};
carb_web::exports! {
    fn secret_said(n: u32) { SAID.store(n, Relaxed) }
    // so many bytes of what was brought are the name, and the rest is the secret.
    fn secret_came(name: usize) { let b = brought(); if let Some((n, b)) = b.split_at_checked(name) && let Ok(n) = core::str::from_utf8(n) { came(n, b) } }
}
pub fn open() {}
pub fn keep(name: &str, what: &[u8]) { give("secret", &[S("keep"), S(name)], carb::gather(what.iter().copied())) }
pub fn forget(name: &str) { asks("secret", &[S("forget"), S(name)]) }
pub fn ask(name: &str) { asks("secret", &[S("ask"), S(name)]) }
