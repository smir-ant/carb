// A browser gives a lock on the screen, and takes it back whenever it likes: when the page is hidden, when the battery is low.
let lock, turn = 0; const is = l => { lock = l; x.awake_is(!!l); news() };
asks.awake = async ([on]) => { const mine = ++turn, old = lock; lock = null; old?.release(); if (on == 0) return;
  const l = await navigator.wakeLock?.request("screen").catch(() => null); if (!l) return;
  // nobody wants it any more: it came too late
  if (mine != turn) return l.release();
  l.onrelease = () => { if (lock == l) is(null) }; is(l) };
