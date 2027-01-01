//! The window has no frame: the app's own page goes up to its edge, and this paints the three buttons over it. They are of
//! the system and not of the app, so black or white, whatever is under them; what they do is up to the system as well.
use crate::{Event, MOUSE};
use carb::{Rect, Touch};

/// In the order they stand in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button { Least, Most, Close }
/// The strip at the top belongs to the system, like the one over an app on a phone; in it are the buttons.
const HIGH: i32 = 32;
const WIDE: i32 = 46;
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct Bar { pub over: Option<Button>, pub held: Option<Button>, /** another window is in front */ pub asleep: bool, /** as large as the screen */ pub most: bool, /** the app is */ pub dark: bool }
/// `n` of the layout in pixels, where one has `dp` / 256.
#[inline(never)]
fn px(n: i32, dp: i32) -> i32 { ((n * dp + 128) >> 8).max(1) }
/// How much of itself a colour gives, of 256.
fn mix(under: u32, over: u32, a: i32) -> u32 {
    // two bytes of the four at once: between them is room for what a product needs
    let two = |u: u32, o: u32| (u & 0xff_00ff).wrapping_mul(256 - a as u32).wrapping_add((o & 0xff_00ff).wrapping_mul(a as u32)).wrapping_add(0x80_0080) >> 8 & 0xff_00ff;
    two(under, over) | two(under >> 8, over >> 8 | 0xff_0000) << 8
}
impl Bar {
    pub fn high(dp: i32) -> i32 { px(HIGH, dp) }
    /// Where the buttons are in a window `w` wide.
    pub fn place(w: i32, dp: i32) -> Rect { let all = 3 * px(WIDE, dp); Rect::new(w - all, 0, all, px(HIGH, dp)) }
    #[inline(never)]
    pub fn at(w: i32, dp: i32, x: i32, y: i32) -> Option<Button> {
        let r = Bar::place(w, dp);
        let i = r.holds(x, y).then_some(x - r.x)? / px(WIDE, dp);
        Some(match i { 0 => Button::Least, 1 => Button::Most, _ => Button::Close })
    }
    /// The buttons over the pixels of `Bar::place`, row by row. Bytes R, G, B, A.
    pub fn paint(&self, rows: &mut [u32], dp: i32) {
        let (wide, high, sign, line) = (px(WIDE, dp), px(HIGH, dp), px(10, dp), px(1, dp));
        let mut all = rows.iter_mut();
        for y in 0..high { for b in [Button::Least, Button::Most, Button::Close] {
            // a button that is held shows it only while the mouse is over it, and then nothing else is lit
            let held = self.held == Some(b);
            let lit = self.over == Some(b) && (held || self.held.is_none());
            let red = lit && b == Button::Close;
            let ink = if self.dark || red { 0xff_ffff } else { 0 };
            let (plate, a) = match (red, lit) { (true, _) => (0x1c_2bc4, if held { 230 } else { 256 }), (_, true) => (ink, if held { 26 } else { 15 }), _ => (0, 0) };
            let much = if self.asleep && !lit { 102 } else { 230 };
            for (x, p) in (0..wide).zip(&mut all) { *p = mix(mix(*p, plate, a), ink, self.sign(b, x - (wide - sign >> 1), y - (high - sign >> 1), sign, line) * much >> 8) }
        } }
    }
    /// `None`: the message is not for the buttons. Otherwise for nobody else, and perhaps one of them is to do its work.
    /// `at`: the one under the mouse.
    pub fn hears(&mut self, e: &Event, at: Option<Button>) -> Option<Option<Button>> {
        match e {
            Event::Over(b) => self.over = *b,
            Event::Held(b) => (self.over, self.held) = (Some(*b), Some(*b)),
            Event::Front(yes) => self.asleep = !yes,
            Event::Mouse(..) if self.held.is_some() => self.over = at,
            Event::Mouse(..) => { self.over = None; return None }
            Event::Finger(t, MOUSE, ..) if let Some(b) = self.held.take() => {
                let does = (*t == Touch::Up && at == Some(b)).then_some(b);
                // what it does may take it away from under the mouse
                self.over = if does.is_some() { None } else { at };
                return Some(does)
            }
            _ => return None,
        }
        Some(None)
    }
    /// How much of the pixel at `x`, `y` of a square `n` the sign of a button covers, of 256; `t`: how thick its lines are.
    #[inline(never)]
    fn sign(&self, b: Button, x: i32, y: i32, n: i32, t: i32) -> i32 {
        // how deep in a square, from its nearest side
        let deep = |x: i32, y: i32, n: i32| x.min(y).min(n - 1 - x).min(n - 1 - y);
        let ring = |d: i32| d >= 0 && d < t;
        let all = deep(x, y, n);
        let yes = match b {
            // from a slanted line, in 1/256 px
            Button::Close => return if all >= 0 { (128 * t + 128 - (x - y).abs().min((x + y - n + 1).abs()) * 181).max(0).min(256) } else { 0 },
            Button::Least => all >= 0 && ring(y - n / 2),
            Button::Most if !self.most => ring(all),
            // one square before another
            Button::Most => { let s = 2 * t; let front = deep(x, y - s, n - s); ring(front) || front < 0 && ring(deep(x - s, y, n - s)) }
        };
        if yes { 256 } else { 0 }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use Button::*;
    /// A button works when it is let go where it was pressed, and nowhere else; until then nobody but it hears the mouse.
    #[test]
    fn a_button_works_where_it_was_pressed() {
        let to = |t, at| (Event::Finger(t, MOUSE, 0, 0, 0), at);
        let goes = |at| (Event::Mouse(0, 0, 0), at);
        for b in [Least, Most, Close] {
            for (way, does) in [(&[Some(b)][..], Some(b)), (&[None], None), (&[None, Some(b)], Some(b)), (&[Some(if b == Most { Close } else { Most })], None)] {
                let mut bar = Bar::default();
                assert!(bar.hears(&Event::Held(b), None) == Some(None) && (bar.held, bar.over) == (Some(b), Some(b)));
                let mut at = None;
                for is in way { at = *is; let (e, on) = goes(at); assert!(bar.hears(&e, on) == Some(None) && bar.over == at, "the page hears of a mouse that holds {b:?}") }
                let (e, on) = to(Touch::Up, at);
                assert!(bar.hears(&e, on) == Some(does), "{b:?} is let go over {at:?}");
                // what it did may have taken it away from under the mouse; else the mouse is where it is
                assert!(bar.held.is_none() && bar.over == if does.is_some() { None } else { at });
            }
            let mut bar = Bar::default();
            bar.hears(&Event::Held(b), None);
            let (e, on) = to(Touch::Cancel, Some(b));
            assert!(bar.hears(&e, on) == Some(None) && bar.held.is_none(), "{b:?} works though it was taken away");
            // held by nobody: a finger and a mouse are for the page
            let ((up, on), (moves, over)) = (to(Touch::Up, Some(b)), goes(None));
            assert!(bar.hears(&up, on).is_none() && bar.hears(&moves, over).is_none() && bar.over.is_none());
        }
    }
    /// The lines of the three signs, at every size of a screen there is.
    #[test]
    fn the_buttons_show_what_is() {
        for dp in (64..=1024).step_by(8) {
            let w = 400 * dp / 256;
            let r = Bar::place(w, dp);
            let paint = |b: Bar| { let mut px = [0xff80_8080; 1].repeat(r.area() as usize); b.paint(&mut px, dp); px };
            // the button of a pixel, as a mouse finds it
            let of = |i: usize| Bar::at(w, dp, r.x + i as i32 % r.w, i as i32 / r.w);
            let marks = |a: &[u32], b: &[u32]| [Least, Most, Close].map(|n| a.iter().zip(b).enumerate().filter(|(i, (a, b))| a != b && of(*i) == Some(n)).count());
            let (rest, bare) = (paint(Bar::default()), [0xff80_8080; 1].repeat(r.area() as usize));
            assert!(rest.len() == bare.len() && Bar::at(w, dp, r.x - 1, 0).is_none() && Bar::at(w, dp, r.x, r.h).is_none() && Bar::at(w, dp, w, 0).is_none());
            let (n, t) = (px(10, dp), px(1, dp));
            let [least, most, close] = marks(&rest, &bare);
            assert!(least as i32 == n * t && most as i32 == n * n - (n - 2 * t).pow(2) && close as i32 >= 2 * n - 1, "dp {dp}: {least} {most} {close}");
            // each sign is the same from the left and from the right, and no line of it is cut
            for y in 0..r.h { for b in 0..3 { let at = |x: i32| rest[(y * r.w + b * r.w / 3 + x) as usize]; let s = (r.w / 3 - n) / 2; for x in 0..n { assert!(at(s + x) == at(s + n - 1 - x), "dp {dp}: {b} at {x}, {y}") } } }
            assert!(marks(&rest, &paint(Bar { most: true, ..Bar::default() })).iter().map(|n| *n > 0).eq([false, true, false]));
            // only what is under the mouse is lit; what is held, only while the mouse is there
            for (i, b) in [Least, Most, Close].into_iter().enumerate() {
                let over = Bar { over: Some(b), ..Bar::default() };
                let lit = paint(over);
                assert!(marks(&rest, &lit).iter().enumerate().all(|(j, n)| (*n > 0) == (i == j)));
                assert!(marks(&lit, &paint(Bar { held: Some(b), ..over }))[i] > 0);
                assert!(paint(Bar { held: Some(b), ..Bar::default() }) == rest);
                assert!(paint(Bar { held: Some(if b == Least { Most } else { Least }), ..over }) == rest);
            }
            for dark in [false, true] { assert!(marks(&paint(Bar { dark, ..Bar::default() }), &paint(Bar { asleep: true, dark, ..Bar::default() })).iter().all(|n| *n > 0)) }
        }
    }
}
