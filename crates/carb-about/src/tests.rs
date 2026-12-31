use super::*;
/// The statics are one for the whole program, and tests run side by side.
pub static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
#[test] fn a_language_is_what_it_is_called_by() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    for (from, to) in [("ru", "ru"), ("en-GB", "en-GB"), ("en_GB.UTF-8", "en-GB"), ("sr_RS@latin", "sr-RS"), ("zh-Hant-TW", "zh-Hant-TW"), ("ca-ES-valencia", "ca-ES-valencia"), ("de-DE-u-co-phonebk", "de-DE"), ("en-US-x-private", "en-US"),
        ("C", ""), ("C.UTF-8", ""), ("POSIX", ""), ("", ""), ("-", ""), ("ru-", "ru"), ("ru--RU", "ru"), ("ру", ""), ("abcdefghi", ""), ("sl-Latn-IT-nedis", "sl-Latn-IT-nedis"), ("sl-Latn-IT-nedisx", "sl-Latn-IT")] {
        assert_eq!(&*tag(from), to, "{from}");
        speaks(from);
        assert_eq!(&*About { live: true }.language(), to, "{from}, kept");
    }
}
#[test] fn nobody_is_not_a_maker() {
    for s in ["To Be Filled By O.E.M.", "to be filled by o.e.m.", "System manufacturer", "System Product Name", "Default string", " None ", "OEM", "Unknown", "", "  "] { assert_eq!(name(s), "", "{s}") }
    for s in ["LENOVO", "samsung", "Nonesuch", "Dell Inc.", "To", "ASUS System Product Name", "Рога и копыта"] { assert_eq!(name(s), s) }
}
#[test] fn what_is_said_is_read() {
    let _one = ONE.lock().unwrap_or_else(|e| e.into_inner());
    let a = About { live: true };
    for b in [None, Some((0, false)), Some((57, true)), Some((100, false))] { power(b); assert_eq!(a.battery(), b.map(|(percent, fed)| Battery { percent: percent as u8, fed })) }
    power(Some((300, false)));
    assert_eq!(a.battery().map(|b| b.percent), Some(100), "no battery is fuller than full");
    for n in [Net::Yes, Net::Free, Net::Counted, Net::No] { on(n); assert_eq!(a.net(), n) }
    for (bytes, mib) in [(None, None), (Some(0), Some(0)), (Some(5 << 30), Some(5120)), (Some(u64::MAX), Some(u32::MAX - 1))] { super::room(bytes); assert_eq!(a.free(), mib, "room for {bytes:?}") }
}
#[test] fn in_the_laws_it_is_a_machine() {
    let a = About::default();
    assert!(a.machine().cores > 0 && a.battery().is_some() && a.net() != Net::No && a.free().is_some() && &*a.language() == "en-GB");
}
