//! A look for the small apps of the laws: letters that are boxes and colours that are all different.
use carb::{Act, Face, Look, Role};
use std::sync::OnceLock;

/// Letters of every width, as boxes. What is not here (emoji) has the width the core gives to the unknown.
pub fn face() -> &'static Face {
    static F: OnceLock<Face> = OnceLock::new();
    F.get_or_init(|| face_of(face_signs()))
}
/// The same, each of them wider: what is bold must not be taken for what is not.
pub fn bold() -> &'static Face {
    static F: OnceLock<Face> = OnceLock::new();
    F.get_or_init(|| made(face_signs(), 40, square))
}
fn face_signs() -> impl Iterator<Item = char> { (' '..='~').chain('а'..='я').chain('А'..='Я').chain(['…', '\u{301}']) }
fn square(r: i32) -> Vec<Vec<(i32, i32, bool)>> { vec![vec![(40, 0, true), (40, 600, true), (r, 600, true), (r, 0, true)]] }
/// These letters and no others.
pub fn face_of(all: impl IntoIterator<Item = char>) -> Face { made(all, 0, square) }
/// The same with all that a shape of a letter has: a corner, a line, a curve alone, curves one after another, and a hole.
pub fn round_of(all: impl IntoIterator<Item = char>) -> Face {
    made(all, 0, |r| {
        let (m, q) = ((40 + r) / 2, (r - 40) / 5);
        vec![vec![(40, 0, true), (40, 600, true), (m, 600, true), (r, 600, false), (r, 300, true), (r, 0, false), (m, -200, false)],
            vec![(m - q, 200, false), (m + q, 200, false), (m + q, 400, false), (m - q, 400, false)]]
    })
}
/// `more`: so much wider is each. `shape`: up to where it goes.
fn made(all: impl IntoIterator<Item = char>, more: i32, shape: fn(i32) -> Vec<Vec<(i32, i32, bool)>>) -> Face {
    let mut chars: Vec<char> = all.into_iter().collect();
    chars.sort();
    let letters: Vec<carb_bake::font::Letter> = chars.into_iter().map(|c| {
        let wide = if c == '\u{301}' { 0 } else { 180 + c as i32 * 7919 % 700 + more };
        (c, [wide as u16; 2], [if c != ' ' && wide > 0 { shape(wide - 40) } else { Vec::new() }, Vec::new()])
    }).collect();
    Face { font: carb_bake::font::pack(&letters).unwrap(), weight: 0, upem: 1000, asc: 900, desc: 200 }
}
/// Colours and letters for a trial that has none of its own.
pub fn look() -> &'static Look {
    static L: OnceLock<Look> = OnceLock::new();
    // what lies over what is pressed is dark by day and light by night, as in every app
    fn colour(r: Role, by: u32) -> [u8; 4] { if r == Role::Wash { let v = if by == 0 { 20 } else { 236 }; return [v, v, v, 90] } let v = (carb::Value::bits(r) as u32 + 1).wrapping_mul(0x9e37_79b1) ^ by; [v as u8, (v >> 8) as u8, (v >> 16) as u8, if matches!(r, Role::Glass | Role::Scrim) { 90 } else { 255 }] }
    L.get_or_init(|| Look { light: |r| colour(r, 0), dark: |r| colour(r, 0x55_5555), text: face(), bold: bold() })
}
/// The words of a menu over a text.
pub fn word(a: Act) -> &'static str { match a { Act::Cut => "Cut", Act::Copy => "Copy", Act::Paste => "Paste", Act::All => "All", Act::Undo => "Undo", Act::Redo => "Redo" } }
