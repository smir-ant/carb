use carb::{App, Build, Canvas, Rect, Role};
pub const IS: bool = false;
pub fn open() {}
pub fn paint<A: App>(_: &mut A, _: fn(&mut Build<A, (), A::Msg>), _: fn(A::Msg) -> bool) {}
pub fn offer() -> bool { false }
pub fn clock(_: crate::Clock, _: Rect, _: &mut Canvas<'_>, _: Role) {}
