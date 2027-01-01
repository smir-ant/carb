// A browser says little, and some of it is made up: so that no page can tell people apart.
const nav = navigator, line = nav.connection, say = (words, system) => { load(new TextEncoder().encode([...words, nav.language ?? ""].join("\0"))); x.about_known(nav.hardwareConcurrency ?? 0, (nav.deviceMemory ?? 0) * 2 ** 30); news() };
const more = nav.userAgentData, old = nav.userAgent;
// The version in the old line of words stands still since years, and says nothing. In the new one Windows counts otherwise.
const plain = (s, v) => s == "Windows" ? (v = parseInt(v)) >= 13 ? "11" : v > 0 ? "10" : "" : s == "Linux" ? "" : v.replace(/(\.0)+$/, "");
const kind = () => /iPhone/.test(old) ? "iOS" : /iPad|Mac/.test(old) && nav.maxTouchPoints > 1 ? "iPadOS" : ["Android", "Windows", "Linux"].find(s => old.includes(s)) ?? (/Mac/.test(old) ? "macOS" : "");
const tell = async () => { let words = ["", kind(), ""]; try { const v = await more.getHighEntropyValues(["model", "platformVersion"]); words = [v.model, v.platform, plain(v.platform, v.platformVersion)] } catch {} say(words) };
// Where there is no battery, some say that it is full and fed: so then nobody knows.
const look = async () => { x.about_net(!nav.onLine || line?.type == "none" ? 0 : line?.saveData || line?.type == "cellular" ? 2 : 1);
  try { const b = await nav.getBattery(), none = b.level == 1 && b.charging && b.chargingTime == 0 && b.dischargingTime == Infinity; x.about_power(none ? -1 : Math.round(b.level * 100), b.charging) } catch {}
  try { const {quota, usage} = await nav.storage.estimate(); x.about_room(quota - usage) } catch {} news() };
addEventListener("languagechange", tell); addEventListener("online", look); addEventListener("offline", look);
setTimeout(tell);
asks.about = look;
