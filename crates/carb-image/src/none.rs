//! Our own reader needs no system.
use crate::{Job, own};
pub fn open() {}
pub fn read(mut job: Job) {
    let ok = own::read(&job.file, job.most).map(|(size, px)| (job.size, job.px) = (size, px)).is_some();
    job.is(ok)
}
