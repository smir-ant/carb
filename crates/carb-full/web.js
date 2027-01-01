// The person leaves it with `Esc` or a finger, and the page hears of that.
const full = () => { x.full_is(document.fullscreenEnabled ? +!!document.fullscreenElement : -1); news() };
document.onfullscreenchange = full; x.full_is(document.fullscreenEnabled ? 0 : -1);
asks.full = ([on]) => { on == 1 ? document.documentElement.requestFullscreen().catch(full) : document.fullscreenElement && document.exitFullscreen() };
