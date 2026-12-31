//! On Wayland the desktop says how hard; on X11 a pen is a mouse.
pub fn open() { carb_linux::pen(super::says) }
