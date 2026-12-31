use crate::Is;
use carb_linux::{AWAY, at_login, login};
pub use carb_linux::now;
pub const IS: bool = true;
const NAME: &str = ".login";
pub fn open() { if is() == Is::On { keep(true) } }
/// A desktop that lets a person switch such programs off writes that into the same page.
pub fn is() -> Is {
    match login(NAME) {
        None => Is::Off,
        Some(page) => if page.split(|b| *b == b'\n').any(|l| matches!(l, b"Hidden=true" | b"X-GNOME-Autostart-enabled=false")) { Is::Refused } else { Is::On },
    }
}
pub fn keep(on: bool) { at_login(NAME, on.then_some(AWAY)) }
