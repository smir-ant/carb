// A browser holds the page only on a phone, and only over the whole screen: what is wanted before that begins with it.
let way = 3; const turns = async () => { const o = screen.orientation, mine = way;
  if (way > 2) o?.unlock?.();
  const is = way < 3 && await o?.lock?.([ "portrait", "landscape", o.type ][way]).then(() => 1, () => 0);
  if (mine == way) { x.turn_is(is ? 1 : 0); news() } };
asks.turn = ([n]) => { way = +n; turns() };
addEventListener("fullscreenchange", () => way < 3 && turns());
