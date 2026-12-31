use alloc::string::String;
use carb::{Last, one};
carb_web::exports! {
    fn link_here() { HERE.put(carb_web::told()) }
    fn link_came() { crate::came(&carb_web::told()) }
}
/// The address of the page, without what stands behind it.
static HERE: Last<String> = Last::new();
pub fn open(_: &'static str) {}
pub fn before(_: &str) -> String {
    let here = HERE.take().unwrap_or_default();
    let s = one(&[&here, "#/"]);
    HERE.put(here);
    s
}
