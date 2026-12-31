use crate::heard;
use carb_linux::{Ear, answers, ear, news, words};
static EAR: Ear = Ear::new(|_, words| { for w in words.split(|b| *b == 0) { word(w) } news() });
pub fn open(scheme: &'static str) {
    words(|w| -> Option<()> { word(w); None });
    ear(&EAR);
    answers(scheme);
}
fn word(w: &[u8]) { if let Ok(w) = core::str::from_utf8(w) { heard(w) } }
