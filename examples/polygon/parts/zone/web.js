// The half in the browser. `ask("zone", …)` of Rust comes to `asks.zone`; `x` has what Rust exports; `load` hands bytes over;
// `news()` says that something has come.
asks.zone = () => { load(new TextEncoder().encode(Intl.DateTimeFormat().resolvedOptions().timeZone)); x.zone_is(); news() };
