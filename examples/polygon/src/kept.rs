//! What the page keeps between its runs. The numbers stand on people's disks for ever: `kept.txt` holds them.
use carb::store::{Text, keep};
keep! { pub Kept;
    // `day`: days since 1970
    table Task, NewTask = 2 { title: Text = 1, day: u32 = 2, done: bool = 3, tag: u8 = 4 }
    // `until`: the second (since 1970) the clock of the widget counts to, or from if it does not go `down`; 0: there is none.
    // `drawn`: from this second on the widget has a picture: a notice with one has come.
    // `rings`: the minute (since 1970, by the clock of the person) the alarm is set to; 0: it is not.
    // `cards`: their order, a digit for each; empty: nobody has touched them, `-`: none is left
    // `language`: the one the person has chosen, as `ru`; empty: what the system speaks
    // `tile`: a press on the tile opens the note; else it is the stopwatch
    // `tray`: a closed window goes to the sign beside the clock
    single Is = 1 { dark: Option<bool> = 1, times: u32 = 2, note: Text = 3, until: u32 = 4, down: bool = 5, drawn: u32 = 6, rings: u32 = 7, cards: Text = 8, language: Text = 9, tray: bool = 10, tile: bool = 11, hide_done: bool = 12 }
    list ALL: Task = |t| Some([t.get(Task::day).into(), 0]);
    list OPEN: Task = |t| (!t.get(Task::done)).then(|| [t.get(Task::day).into(), 0]);
}
