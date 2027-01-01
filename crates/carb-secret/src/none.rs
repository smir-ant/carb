use super::{Said, said};
pub fn open() {}
pub fn keep(_: &str, _: &[u8]) { said(Said::Cannot) }
pub fn forget(_: &str) { said(Said::Cannot) }
pub fn ask(_: &str) { said(Said::Cannot) }
