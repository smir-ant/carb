//! Colours and letters of the page.
#![forbid(unsafe_code)]
use carb::{Look, Role};
mod font { carb::font!(); }
pub static LOOK: Look = Look { light, dark, text: &font::TEXT, bold: &font::BOLD };
/// What has a colour of its own has the same by day and by night.
fn own(rgb: u32) -> [u8; 4] { let [_, r, g, b] = rgb.to_be_bytes(); [r, g, b, 255] }
fn light(r: Role) -> [u8; 4] {
    match r {
        Role::Page => [244, 245, 248, 255], Role::Card => [255, 255, 255, 255], Role::Text => [24, 26, 32, 255], Role::Dim => [110, 114, 126, 255],
        Role::Accent => [62, 84, 190, 255], Role::OnAccent => [255, 255, 255, 255], Role::Red => [190, 70, 70, 255], Role::Wash => [24, 26, 32, 30],
        Role::Gold => [232, 178, 72, 255], Role::Green => [74, 128, 100, 255], Role::Blue => [120, 146, 196, 255], Role::Glass => [250, 251, 255, 140], Role::Mark => [208, 218, 244, 255], Role::Well => [236, 238, 245, 255],
        Role::Own(rgb) => own(rgb), _ => [20, 22, 30, 110],
    }
}
fn dark(r: Role) -> [u8; 4] {
    match r {
        Role::Page => [21, 22, 26, 255], Role::Card => [32, 34, 40, 255], Role::Text => [234, 236, 242, 255], Role::Dim => [148, 152, 164, 255],
        Role::Accent => [142, 160, 246, 255], Role::OnAccent => [18, 20, 32, 255], Role::Red => [236, 132, 126, 255], Role::Wash => [234, 236, 242, 40],
        Role::Gold => [226, 180, 92, 255], Role::Green => [58, 98, 80, 255], Role::Blue => [70, 92, 140, 255], Role::Glass => [34, 37, 46, 140], Role::Mark => [36, 46, 82, 255], Role::Well => [44, 47, 56, 255],
        Role::Own(rgb) => own(rgb), _ => [0, 0, 0, 140],
    }
}
