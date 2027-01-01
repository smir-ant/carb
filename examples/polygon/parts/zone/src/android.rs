pub const CAN: bool = true;
mod java {
    // `java`: what Rust calls in the class; `rust`: what the class calls here. Where a name or a type differs between the two,
    // the app does not start at all, so the first try shows it.
    carb_android::part! { "my/zone/Zone"; java { fn ask(); } rust { is(e, name: carb_android::JString) -> () { crate::SAID.put(e.string(name)); carb_android::news() } } }
}
pub fn open() { java::open(); java::ask(); }
