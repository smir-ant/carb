//! What tells a law that words have no place is tried itself: it names each of them that has none, and why, and no other.
use carb::{Act, Acts, App, Build, Env, Len, Look, Role, Ui};
use carb_laws::look::{look, word};

struct Case<const N: usize>;
/// Everything here is so many units wide and high.
const W: i32 = 300;
const H: i32 = 200;
const LONG: &str = "many words that go on and on and on and on, and more of them than fit into two lines of this window, and into three as well, so that they are cut";
const CUT: &str = "it is cut";
const NONE: &str = "the others leave no room";
impl<const N: usize> Acts for Case<N> { fn word(&self, a: Act) -> &'static str { word(a) } }
impl<const N: usize> App for Case<N> {
    type Msg = ();
    fn look() -> &'static Look { look() }
    fn screen(u: &mut Build<Self, (), ()>) {
        fn short<const N: usize>(u: &mut Build<Case<N>, (), ()>) { u.text(|_, _, t| { t.str("word"); }).font(16, 20); }
        match N {
            // one line that has room, or not
            0 => short(u),
            1 => { u.text(|_, _, t| { t.str(LONG); }); }
            // more lines may be cut, but not where they are what one taps
            2 => { u.text(|_, _, t| { t.str(LONG); }).lines(2); }
            3 => { u.text(|_, _, t| { t.str(LONG); }).lines(2).tap(()); }
            4 => { u.col(|u| { u.text(|_, _, t| { t.str(LONG); }).lines(2); }).tap(()); }
            5 => { u.col(|u| { u.text(|_, _, t| { t.str(LONG); }).lines(30); }).tap(()); }
            // the others have taken all there is, across or down
            6 => { u.text(|_, _, t| { t.str("word"); }).font(16, 20).wide(Len::Dp(0)); }
            7 => { u.text(|_, _, t| { t.str("word"); }).font(16, 20).high(0); }
            8 => { u.text(|_, _, _| {}).wide(Len::Dp(0)); }
            // it goes below the end of what holds it, less what that keeps free there; to the side everything is as wide as there is room
            9 => { u.col(|u| short(u)).high(12); }
            10 => { u.col(|u| { u.space().high(20); short(u); }).high(50).pad(4, 0, 13, 0); }
            11 => { u.col(|u| { u.col(|u| { u.col(|u| short(u)).wide(Len::Dp(90)); }).wide(Len::Dp(90)); }).wide(Len::Dp(60)).pad(0, 7, 0, 5); }
            12 => { u.col(|u| { u.col(|u| short(u)).size(Len::Dp(90), Len::Dp(40)); }).size(Len::Dp(60), Len::Dp(30)); }
            // what scrolls has no end
            13 => { u.scroll(|u| { u.space().high(900); short(u); }); }
            // nothing is there
            14 => { u.when(|_, _| false, |u| { u.text(|_, _, t| { t.str(LONG); }); }); }
            // a field goes with what is written in it, and is tapped all the same
            15 => { u.write(|_, _, t| { t.str(LONG); }, |_, _| ()).lines(1); }
            // what it says while it is empty is for the other question
            16 => { u.write(|_, _, _| {}, |_, _| ()).hint(|_, _, t| { t.str("hint"); }).wide(Len::Dp(0)); }
            17 => { u.text(|_, _, t| { t.str("wo\u{4e00}rd\n"); }); }
            18 => { u.write(|_, _, _| {}, |_, _| ()).hint(|_, _, t| { t.str("hi\u{4e01}nt"); }); }
            // what comes later, and one within the other
            _ => {
                u.when(|_, _| false, |u| { u.col(|u| { u.text(|_, _, t| { t.str("first ").str(LONG); }); u.when(|_, _| false, |u| { u.text(|_, _, t| { t.str("second ").str(LONG); }); }); short(u); }).bg(Role::Card); });
                u.when(|_, _| true, |u| { u.text(|_, _, t| { t.str("third ").str(LONG); }); });
            }
        }
    }
    fn update(&mut self, (): ()) {}
}
/// The words, without their end, and why: by the first question, by the second one that looks at letters too, and of what is not there now.
type Says = Vec<(String, String)>;
fn says<const N: usize>() -> [Says; 3] {
    let mut ui = Ui::new(Case::<N>::screen);
    ui.update(&Case, Env { w: W, h: H, still: true, ..Env::EMPTY });
    [ui.squeezed(&Case, false), ui.squeezed(&Case, true), ui.behind(&Case)]
}
/// All of them begin so, one for one.
fn is(got: &Says, want: &[(&str, &str)]) -> bool { got.len() == want.len() && got.iter().zip(want).all(|(g, w)| g.0.starts_with(w.0) && g.1.contains(w.1)) }

#[test]
fn every_word_without_a_place_is_named() {
    fn same<const N: usize>(want: &[(&str, &str)]) { let [a, b, _] = says::<N>(); assert!(is(&a, want) && is(&b, want), "case {N}: {a:?}, with letters {b:?}, not {want:?}") }
    fn past(by: i32) -> String { format!("goes past the lower end of what holds that, by {by} px") }
    same::<0>(&[]);
    same::<1>(&[("many words", CUT)]);
    same::<2>(&[]);
    same::<3>(&[("many words", CUT)]);
    same::<4>(&[("many words", CUT)]);
    same::<5>(&[]);
    same::<6>(&[("word", NONE)]);
    same::<7>(&[("word", NONE)]);
    same::<8>(&[]);
    same::<9>(&[("word", &past(8))]);
    same::<10>(&[("word", &past(7))]);
    same::<11>(&[]);
    same::<12>(&[("word", &past(10))]);
    same::<13>(&[]);
    same::<14>(&[]);
    same::<15>(&[]);
}
#[test]
fn a_letter_that_no_font_has_is_named() {
    let [a, b, _] = says::<16>();
    assert!(a.is_empty() && is(&b, &[("hint", NONE)]), "{a:?} {b:?}");
    let [a, b, _] = says::<17>();
    assert!(a.is_empty() && is(&b, &[("wo\u{4e00}rd", "no letter `\u{4e00}`")]), "{a:?} {b:?}");
    let [a, b, _] = says::<18>();
    assert!(a.is_empty() && is(&b, &[("hi\u{4e01}nt", "no letter `\u{4e01}`")]), "{a:?} {b:?}");
}
/// What is not there now is looked at as if it were, each thing once with what it is in, and only that.
#[test]
fn what_comes_later_is_looked_at_too() {
    let [now, _, later] = says::<19>();
    assert!(is(&now, &[("third", CUT)]), "{now:?}");
    assert!(is(&later, &[("first", CUT), ("second", CUT)]), "{later:?}");
}
