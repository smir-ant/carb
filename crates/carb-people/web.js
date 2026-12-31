// Only the browser of Android has the list of its phone. It opens within a tap.
const book = navigator.contacts, {ContactsManager} = globalThis;
if (book && ContactsManager) x.people_can();
asks.people = ([mail]) => { const kind = +mail ? "email" : "tel"; book.select(["name", kind]).catch(() => []).then(([one]) => { const e = new TextEncoder, n = e.encode(one?.name?.[0] ?? ""), at = e.encode(one?.[kind]?.[0] ?? ""), b = new Uint8Array(n.length + at.length);
  b.set(n); b.set(at, n.length); load(b); x.people_is(n.length); news() }) };
