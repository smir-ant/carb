use super::What;
use carb_android::{java::JString, news};
mod java {
    use super::*;
    carb_android::part! { "carb/people/People"; java { fn ask(mail: i32); } rust { came(e, name: JString, at: JString) -> () { crate::came(&e.string(name), &e.string(at)); news() } } }
}
pub use java::open;
pub fn can() -> bool { true }
pub fn ask(what: What) -> bool { java::ask(what as i32) != 0 }
