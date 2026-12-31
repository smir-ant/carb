//! A line in the registry with the program and its word. Whoever switches it off in the list of the system (the task manager,
//! the settings) leaves that line, and the system writes beside it: an odd number says no. That is written down nowhere, but
//! every program that shows this list reads it so; it is never written here.
use crate::Is;
use alloc::string::String;
use carb::one;
use carb_windows::{AWAY, app, exe, forget, register, registered, wide};
extern crate alloc;
pub use carb_windows::now;
pub const IS: bool = true;
const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const SAYS: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run";
fn us() -> String { one(&["\"", &exe(), "\"", AWAY]) }
pub fn open() { if registered(RUN, app()[1]).is_some_and(|is| is != wide(&us())) { keep(true) } }
pub fn is() -> Is {
    if registered(RUN, app()[1]).is_none() { Is::Off } else if registered(SAYS, app()[1]).is_some_and(|b| b.first().is_some_and(|n| n & 1 != 0)) { Is::Refused } else { Is::On }
}
/// Windows starts no line of more than 260 letters: then there is none, and it stays off.
pub fn keep(on: bool) { if on && wide(&us()).len() <= 260 { register(RUN, app()[1], &us()) } else { forget(RUN, app()[1]) } }

#[cfg(test)]
mod tests {
    use super::*;
    use carb_windows::Apart;
    /// In a place of its own: nothing of this computer begins with the test.
    #[test]
    fn it_begins_only_while_it_is_switched_on() {
        let _apart = Apart::new("login").expect("a place of its own");
        open();
        assert_eq!(is(), Is::Off, "nobody has asked for it");
        keep(true);
        assert_eq!((is(), registered(RUN, "")), (Is::On, Some(wide(&us()))));
        assert!(us().starts_with('"') && us().contains(".exe\" ") && us().len() > AWAY.len() + 6, "{}", us());
        // the system writes its own beside it: odd is no
        for (n, says) in [("\u{3}", Is::Refused), ("\u{2}", Is::On)] { register(SAYS, "", n); assert_eq!(is(), says, "the list of Windows says otherwise") }
        // the file of the program lies elsewhere now
        register(RUN, "", "\"C:\\elsewhere\\app.exe\" *0");
        open();
        assert_eq!(registered(RUN, ""), Some(wide(&us())));
        keep(false);
        assert_eq!((is(), registered(RUN, "")), (Is::Off, None));
        open();
        assert_eq!(is(), Is::Off, "it was switched off, and a start switches it on");
    }
}
