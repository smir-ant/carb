use super::{Net, known, on, power, speaks};
carb_web::exports! {
    // model, system, version and language lie in what was brought, a zero after each
    fn about_known(cores: u32, memory: f64) {
        let b = carb_web::told();
        let mut w = b.split('\0');
        let mut w = || w.next().unwrap_or("");
        let words = ["", w(), w(), w()];
        speaks(w());
        known(words, cores, memory as u64);
    }
    // -1: there is none
    fn about_power(percent: i32, fed: u32) { power((percent >= 0).then_some((percent as u32, fed != 0))) }
    fn about_net(n: u32) { on(match n { 0 => Net::No, 1 => Net::Yes, _ => Net::Counted }) }
    fn about_room(bytes: f64) { super::room((bytes >= 0.0).then_some(bytes as u64)) }
}
pub fn open() {}
/// The script tells both as soon as the browser has told it.
pub fn machine() {}
pub fn language() {}
pub fn look() { carb_web::ask("about", &[]) }
