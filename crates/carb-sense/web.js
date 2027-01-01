// A browser never says that there is no sensor: it is silent. What is silent for a second is not there; were it to speak
// later, it is. Light, air and what is close no browser gives away.
const works = [], spoke = [], feel = (k, a, b, c, by) => { if (a == null) return; spoke[k] = 1; x.sense_felt(k, a * by, b * by, c * by); news() };
const all = [["devicemotion", ({accelerationIncludingGravity: a}) => { if (a) feel(0, a.x, a.y, a.z, 1000) }], ["devicemotion", ({rotationRate: r}) => { if (r) feel(1, r.beta, r.gamma, r.alpha, 100) }],
  ["deviceorientationabsolute", p => { if (p.absolute) feel(2, (360 - p.alpha) % 360, p.beta, p.gamma, 100) }]];
asks.sense = ([what, on]) => { works[what] = +on; const it = all[what]; if (it) (works[what] ? addEventListener : removeEventListener)(...it); if (!works[what]) return;
  // an iPhone asks the person, and only when a finger has just done something
  if (it) globalThis.DeviceMotionEvent?.requestPermission?.().catch(() => {});
  setTimeout(() => { if (works[what] && !spoke[what]) { x.sense_absent(what); news() } }, 1000) };
