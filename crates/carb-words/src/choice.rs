//! The languages to choose from: what is in `lang/` is here, and nothing has to be named again.
use crate::{Speaks, flag};
use carb::{Build, Len::Fill, Role};

/// Every language of the app, one below the other: its flag, and its name as its own people write it. `now`: what the app speaks; `to`: what
/// choosing one sends. It stands well in a window (`sheet`) that a flag opens: who cannot read what the app speaks does not find a word.
pub fn choice<S, L: Speaks, M: Copy + PartialEq>(u: &mut Build<S, (), M>, now: fn(&S) -> L, to: fn(L) -> M) {
    for &l in L::ALL {
        carb_form::option(u, move |s| now(s) == l, to(l), |u| {
            u.draw_with(28, 21, move |_, _| l, |l, r, c| flag(l.flag(), r, c));
            u.text_with(move |_, _, t| { t.str(l.name()); }, |_, _| Role::Text).font(16, 22).wide(Fill).lines(3);
        })
    }
}
