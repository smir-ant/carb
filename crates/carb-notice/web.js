// What is still to be shown lies in the browser, and `run` looks at all of it anew: when the page opens, when something is
// asked for, when somebody looks at the page again, when the time of the earliest has come. A closed page shows nothing: what it has missed comes when it opens.
const list = "{id}.notices", read = () => JSON.parse(bag[list] || "{}");
// a browser gives little room: rather a notice without its picture than none
const write = all => { try { bag[list] = JSON.stringify(all) } catch { for (const id in all) all[id].image = 0; bag[list] = JSON.stringify(all) } };
const may = () => globalThis.Notification?.permission == "granted", own = {}, tag = id => "{id}." + id;
// Chrome on Android shows a notice only through a script beside the page. From a disk there is none, and a window needs none.
let bell = 0, beside; const helper = () => beside ??= isSecureContext && location.protocol != "file:" && navigator.serviceWorker?.register("{name}.js").then(() => navigator.serviceWorker.ready).catch(() => 0);
const tapped = id => { x.notice_opened(id); news() };
navigator.serviceWorker?.addEventListener("message", p => tapped(p.data));
// The picture of the page in points, for not every browser takes another one here.
const face = (async () => { const i = new Image(), c = document.createElement("canvas"); c.width = c.height = 192; i.src = document.querySelector("link").href; await i.decode(); c.getContext("2d").drawImage(i, 0, 0, 192, 192); return c.toDataURL() })().catch(() => {});
const show = async (id, title, body, image, icon, rings) => { const by = await helper(), how = {body, image, icon: icon || await face, badge: "{sign}", requireInteraction: !!rings, vibrate: rings ? Array(20).fill(500) : [], tag: tag(id), renotify: true, data: [id, location.pathname]};
  if (by) return by.showNotification(title, how);
  const n = own[id] = new Notification(title, how); n.onclick = () => { n.close(); focus(); tapped(id) } };
const hide = async id => { own[id]?.close(); if (may()) for (const n of await (await helper())?.getNotifications?.({tag: tag(id)}) ?? []) n.close() };
const run = () => { clearTimeout(bell); const all = read(), now = Date.now(); let next = 1 / 0;
  for (const id in all) { const n = all[id], at = n.at || +new Date(1970, 0, 1 + n.day, 0, n.minute), over = at + n.lasts * 1e3, ended = n.lasts && over <= now;
    if (at > now) next = Math.min(next, at);
    else if (!may()) continue;
    else if (ended) { delete all[id]; n.end ? show(id, n.title, n.end, n.image, "", n.rings) : hide(id) }
    else { if (!n.shown) show(id, n.title, n.text + (n.lasts ? "\n→ " + new Date(over).toLocaleTimeString([], {hour: "2-digit", minute: "2-digit"}) : ""), n.image, n.icon, n.rings && !n.lasts);
      if (n.lasts) { n.at = at; n.shown = 1; next = Math.min(next, over) } else delete all[id] } }
  write(all); if (next < 1 / 0) waits(next) };
// while a computer sleeps the time for a page stands still: so the clock on the wall is looked at every minute
const waits = next => { const ms = next - Date.now(); ms > 0 ? bell = setTimeout(waits, Math.min(ms, 6e4), next) : run() }; document.addEventListener("visibilitychange", run);
const ring = (full, sign, ink) => { const c = document.createElement("canvas"), g = c.getContext("2d"); c.width = c.height = 192; g.strokeStyle = g.fillStyle = ink; g.lineWidth = 14; g.font = "bold 52px sans-serif"; g.textAlign = "center"; g.textBaseline = "middle";
  for (const [much, alpha] of [[1, .25], [full, 1]]) { g.globalAlpha = alpha; g.beginPath(); g.arc(96, 96, 86, -Math.PI / 2, Math.PI * (2 * much - .5)); g.stroke() }
  g.fillText(sign, 96, 100, 144); return c.toDataURL() };
const ask = () => globalThis.Notification?.requestPermission().then(() => { x.notice_may(may()); run(); news() });
asks.notice = (s, bytes) => { const all = read(), id = s[0];
  if (!id) return ask();
  if (s.length < 2) { delete all[id]; write(all); hide(id); return }
  const [, lasts, after, day, minute, wide, full, ink, rings] = s.map(Number), sign = s[12]; let image, icon;
  if (wide) { const c = document.createElement("canvas"), px = new Uint8ClampedArray(bytes); c.width = wide; c.height = px.length / 4 / wide; c.getContext("2d").putImageData(new ImageData(px, wide), 0, 0); image = c.toDataURL() }
  if (sign) icon = ring(full / 100, sign, "#" + (ink & 0xffffff).toString(16).padStart(6, 0));
  all[id] = {lasts, day, minute, at: day ? 0 : Date.now() + after * 1e3, title: s[9], text: s[10] + (sign && "\n" + sign), end: s[11], image, icon, rings}; write(all); may() ? run() : ask() };
x.notice_may(may()); const came = /^#notice-(\d+)$/.exec(location.hash); if (came) { x.notice_opened(came[1]); history.replaceState(0, "", location.pathname + location.search) } run();
