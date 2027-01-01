//! The smallest app there is: one word in the middle of the screen, and all that has to stand around it.
#![no_std]
#![forbid(unsafe_code)]
extern crate alloc;
mod font { carb::font!(); }
use carb::{Align::Center, App, Build, Look, Role};

/// The colours by day and by night, and the letters.
static LOOK: Look = Look {
    light: |r| match r { Role::Text => [24, 26, 32, 255], _ => [244, 245, 248, 255] },
    dark: |r| match r { Role::Text => [234, 236, 242, 255], _ => [21, 22, 26, 255] },
    text: &font::TEXT, bold: &font::TEXT,
};
/// All that the app knows: nothing yet.
pub struct Hello;
impl App for Hello {
    /// All that can happen: nothing yet.
    type Msg = ();
    fn look() -> &'static Look { &LOOK }
    fn update(&mut self, (): ()) {}
    /// What is on the screen.
    fn screen(u: &mut Build<Self, (), ()>) { u.stack(|u| { u.text(|_, _, t| { t.str("Hello, world!"); }).font(26, 34); }).full().align(Center); }
}
fn start() -> Hello { Hello }
carb::main!(start);
