use super::{SAID, Relaxed, came};
use alloc::string::String;
use carb::Grow;
use carb_android::{java::{JBytes, JString}, news};
mod java {
    use super::*;
    carb_android::part! { "carb/secret/Secret"; java { fn keep(name: &str, what: &str); fn forget(name: &str); fn ask(name: &str); }
        rust {
            said(_e, n: i32) -> () { SAID.store(n as u32, Relaxed); news() }
            came(e, name: JString, what: JBytes) -> () { super::came(&e.string(name), &e.taken(what)); news() }
        } }
}
pub use java::open;
/// Each byte is a letter on its way.
pub fn keep(name: &str, what: &[u8]) { let mut s = String::new(); for b in what { s.add(*b as char) } java::keep(name, &s); }
pub fn forget(name: &str) { java::forget(name); }
pub fn ask(name: &str) { java::ask(name); }
