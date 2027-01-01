use carb_android::java::JString;
mod java {
    use super::JString;
    carb_android::part! { "carb/link/Link"; java { fn begin(); } rust { came(e, what: JString) -> () { crate::heard(&e.string(what)) } } }
}
pub fn open(_: &'static str) { java::open(); java::begin(); }
