// Beside the page: a phone shows a notice only through this, and it brings the page back when one is tapped, and no other of the
// same site.
onnotificationclick = p => { p.notification.close(); const [id, page] = p.notification.data;
  p.waitUntil(clients.matchAll({type: "window", includeUncontrolled: true}).then(all => { const c = all.find(c => new URL(c.url).pathname == page); if (!c) return clients.openWindow(page + "#notice-" + id); c.postMessage(id); return c.focus() })) };
