use crate::Event;
mod java { carb_android::part! { "carb/calendar/Calendar"; java { fn add(title: &str, place: &str, note: &str, day: i32, minute: i32, minutes: i32); } rust {} } }
pub use java::open;
pub fn add(e: &Event) -> bool { java::add(e.title, e.place, e.note, e.day as i32, e.minute as i32, e.minutes as i32) != 0 }
