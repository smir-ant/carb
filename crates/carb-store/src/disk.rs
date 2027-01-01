//! How a job gets to a disk with files. The steps and their order are here, the calls themselves in each shell: so what is
//! tested against every kind of power loss is what runs on every system.
use carb::Job;

/// `true`: done. Each is one call of the system.
pub trait Files {
    /// The main file at its end, or the spare one, emptied.
    fn open(&mut self, spare: bool) -> bool;
    /// All of it into the open file.
    fn write(&mut self, b: &[u8]) -> bool;
    /// What the open file has is on the disk, not in the memory of the system.
    fn sync(&mut self) -> bool;
    /// The spare file takes the place and the name of the main one.
    fn rename(&mut self) -> bool;
    /// The names are on the disk as well.
    fn sync_names(&mut self) -> bool;
}
/// `true`: `j` survives whatever comes. Another job may begin only after this one ended, so a loss of power can spoil
/// nothing but the last one.
pub fn work(f: &mut impl Files, j: &Job) -> bool { f.open(j.whole) && f.write(&j.bytes) && f.sync() && (!j.whole || f.rename() && f.sync_names()) }
