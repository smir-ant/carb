//! A year to look at closely: the days are counted here, not asked of the system.
#![forbid(unsafe_code)]
use crate::say::Say;
use alloc::string::String;
use carb::{Canvas, Out, Rect, Role::*};

/// Twelve months, small enough for a phone to show all of them and drawn anew at any size.
pub fn year((say, today): (Say, u32), r: Rect, c: &mut Canvas) {
    let names = [say.january(), say.february(), say.march(), say.april(), say.may(), say.june(), say.july(), say.august(), say.september(), say.october(), say.november(), say.december()];
    let (year, month, day) = date(today);
    // a month has room for eight columns and as many rows
    let (wide, high) = (r.w / 3, r.h / 4);
    let (step, line) = (wide / 8, high / 8);
    let px = (step * 5 / 8).min(line * 6 / 7).max(1);
    let look = &crate::look::LOOK;
    let mut first = days(year, 1);
    let mut t = String::new();
    for (i, name) in names.into_iter().enumerate() {
        let i = i as u32;
        let (x, y) = (r.x + i as i32 % 3 * wide + step / 2, r.y + i as i32 / 3 * high + line / 3);
        let next = days(year, i + 2);
        c.line(look.bold, px * 6 / 5, (x + step / 5) * 64, y, line, name, if i + 1 == month { Accent } else { Text });
        for d in 0..next - first {
            // 1 January 1970 was a Thursday, and a week begins with Monday
            let at = first + 3;
            let (column, row) = (((at + d) % 7) as i32, ((at % 7 + d) / 7) as i32);
            let place = Rect::new(x + column * step, y + (row + 1) * line, step, line);
            let is = i + 1 == month && d + 1 == day;
            if is { let side = step.min(line); c.round(Rect::new(place.x + (step - side) / 2, place.y + (line - side) / 2, side, side), side, 0, Accent) }
            t.clear();
            Out(&mut t).num(d + 1);
            c.line(look.text, px, place.x * 64 + (step * 64 - look.text.width(&t, px)) / 2, place.y, line, &t, if is { OnAccent } else if column > 4 { Red } else { Text });
        }
        first = next;
    }
}
/// Days since 1 January 1970 at the first of a month; the thirteenth is the next January. Years are counted from March:
/// the day a leap year adds is then its last.
fn days(year: u32, month: u32) -> u32 {
    let (y, m) = if month > 12 { (year, 10) } else if month > 2 { (year, month - 3) } else { (year - 1, month + 9) };
    y * 365 + y / 4 - y / 100 + y / 400 + (m * 153 + 2) / 5 - 719_468
}
/// The year, the month and the day of the month.
pub fn date(day: u32) -> (u32, u32, u32) {
    let mut year = 1970 + day / 366;
    while days(year, 13) <= day { year += 1 }
    let mut month = 1;
    while days(year, month + 1) <= day { month += 1 }
    (year, month, day - days(year, month) + 1)
}
#[test]
fn a_year_is_what_a_calendar_says() {
    let (mut y, mut m, mut d) = (1970, 1, 1);
    for day in 0..80_000 {
        assert!(date(day) == (y, m, d), "day {day}: {:?} and not {y}-{m}-{d}", date(day));
        let long = match m { 2 => if y % 4 == 0 && y % 100 != 0 || y % 400 == 0 { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, _ => 31 };
        d += 1;
        if d > long { (m, d) = (m + 1, 1) }
        if m > 12 { (y, m) = (y + 1, 1) }
    }
}
