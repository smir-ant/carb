// Chrome on Android has it. It asks the person as soon as a page looks for a tag, and only after a tap: so nobody looks before
// the app asks, unless the person has said yes on an earlier day.
let looks, writes, wish = "", quiet = 0;
const says = n => { x.nfc_is(n); news() };
const held = (id, list, wrote) => { load(new TextEncoder().encode([id, ...list.map(s => s.replaceAll("\0", ""))].join("\0"))); x.nfc_held(wrote); news() };
const notes = all => [...all].flatMap(r => { const s = r.data ? new TextDecoder(r.encoding ?? "utf-8").decode(r.data) : "", t = r.recordType; return t == "text" ? ["T" + s] : t == "url" || t == "absolute-url" ? ["U" + s] : t == "smart-poster" ? notes(r.toRecords()) : [] });
const look = async () => { looks = new AbortController; const r = new NDEFReader, {signal} = looks;
  // only what is made ready for notes comes here, and while it is held it can be written; the rest comes to `onreadingerror`
  r.onreading = e => { if (wish) put(); else if (performance.now() > quiet) held(e.serialNumber ?? "", notes(e.message.records), 0) };
  r.onreadingerror = () => held("", [], wish ? 2 : 0);
  try { await r.scan({signal}) } catch (e) { if (e.name != "AbortError") says(e.name == "NotSupportedError" ? 4 : 3) } };
const put = async () => { writes?.abort(); writes = new AbortController; const mine = wish, data = mine.slice(1), {signal} = writes;
  try { await new NDEFReader().write({records: [mine[0] == "T" ? {recordType: "text", data, lang: "und"} : {recordType: "url", data}]}, {signal}); wish = ""; quiet = performance.now() + 1000; held("", [mine], 1) }
  catch (e) { if (!signal.aborted && e.name != "AbortError") held("", [], 2) } };
if (!globalThis.NDEFReader) x.nfc_is(4);
else allowed("nfc", says);
// one word: whether to look; two: what is to be written, or no longer
asks.nfc = ([does, words]) => { if (words != null) { writes?.abort(); wish = does + words } else if (does == 1) look(); else { looks.abort(); writes?.abort() } };
