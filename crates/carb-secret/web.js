// The browser makes a key that it gives to no script, not even to this page, and keeps it in a store of its own, beside what is
// encrypted with it. One wish after another: a secret is asked for as it was kept last.
const all = () => new Promise((yes, no) => { const r = indexedDB.open("{id}.secret"); r.onupgradeneeded = () => r.result.createObjectStore("all"); r.onsuccess = () => yes(r.result); r.onerror = no });
const goes = async (how, f) => { const db = await all(), t = db.transaction("all", how, {durability: "strict"}), r = f(t.objectStore("all")); return new Promise((yes, no) => { t.oncomplete = () => yes(r.result); t.onabort = no }).finally(() => db.close()) };
const key = async () => { const has = () => goes("readonly", s => s.get("")), old = await has(); if (old) return old;
  // another tab may have made one meanwhile: then that is the key of both
  const k = await crypto.subtle.generateKey({name: "AES-GCM", length: 256}, false, ["encrypt", "decrypt"]); await goes("readwrite", s => s.add(k, "")).catch(() => {}); return has() };
const one = async ([does, name], b) => { const at = "/" + name;
  if (does == "forget") { await goes("readwrite", s => s.delete(at)); return 2 }
  if (does == "keep") { const iv = crypto.getRandomValues(new Uint8Array(12)), v = await crypto.subtle.encrypt({name: "AES-GCM", iv}, await key(), b); await goes("readwrite", s => s.put({iv, v}, at)); return 2 }
  const was = await goes("readonly", s => s.get(at)); if (!was) return 4;
  const n = new TextEncoder().encode(name), v = new Uint8Array(await crypto.subtle.decrypt({name: "AES-GCM", iv: was.iv}, await key(), was.v)), both = new Uint8Array(n.length + v.length); both.set(n); both.set(v, n.length);
  load(both); x.secret_came(n.length); return 3 };
// what comes along lies in the memory of the program, and is something else a moment later
let last = Promise.resolve(); asks.secret = (words, b) => { const own = b?.slice(); last = last.then(() => one(words, own)).catch(() => 6).then(n => { x.secret_said(n); news() }) };
