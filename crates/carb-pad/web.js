// Only a gamepad whose buttons the browser knows (`standard`) says where they are. While there is none, nothing is asked: the browser
// tells when one comes.
let turn = 0, works = 0, last = 0; const pads = () => [...navigator.getGamepads?.() ?? []].filter(p => p?.connected && p.mapping == "standard").sort((a, b) => b.timestamp - a.timestamp)[0];
const pad = mine => { if (mine != turn || !works) return; const p = pads(); if (!p) { if (x.pad_none()) news(); return }
  if (p.timestamp != last) { last = p.timestamp; if (x.pad_is(...p.axes.slice(0, 4).map(n => n * 1024), ...[6, 7].map(i => p.buttons[i].value * 1024), p.buttons.reduce((all, b, i) => all | b.pressed << i, 0))) news() }
  requestAnimationFrame(() => pad(mine)) };
addEventListener("gamepadconnected", () => pad(++turn));
asks.pad = ([on]) => { works = +on; last = 0; pad(++turn) };
