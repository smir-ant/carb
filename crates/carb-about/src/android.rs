use super::{Net, on, power};
mod java {
    carb_android::part! { "carb/about/About"; java { fn machine(); fn language(); fn battery(); fn net(); fn room(); }
        rust {
            known(e, maker: JString, model: JString, version: JString, cores: i32, memory: i64) -> () { crate::known([&e.string(maker), &e.string(model), "Android", &e.string(version)], cores as u32, memory as u64) }
            speaks(e, language: JString) -> () { crate::speaks(&e.string(language)) }
        } }
    use carb_android::java::JString;
}
pub use java::open;
pub fn machine() { java::machine(); }
pub fn language() { java::language(); }
/// Each is a number, as Java hands it over.
pub fn look() {
    let b = java::battery();
    power((b >= 0).then_some((b as u32 >> 1, b & 1 != 0)));
    on(match java::net() { 0 => Net::No, 1 => Net::Free, 3 => Net::Yes, _ => Net::Counted });
    // MiB
    super::room(Some((java::room().max(0) as u64) << 20));
}
