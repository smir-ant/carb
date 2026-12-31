//! The chooser of the system. A file goes out as an address of ours, and `Shared` answers for it.
use alloc::string::String;
mod java {
    carb_android::part! { "carb/share/Share"; java { fn text(s: &str); fn file(name: &str, kind: &str, all: &[u8]); fn show(address: &str); } rust {} }
}
pub use java::open;
pub fn can() -> bool { true }
/// There is little room between two programs: a long text goes out as a file.
pub fn text(s: &str) { if s.len() < 1 << 17 { java::text(s); } else { file("text.txt", "text/plain", s.as_bytes()) } }
pub fn file(name: &str, kind: &str, b: &[u8]) { java::file(name, kind, b); }
pub fn show(a: String, map: Option<String>) -> bool { java::show(&a) != 0 || map.is_some_and(|m| java::show(&m) != 0) }
