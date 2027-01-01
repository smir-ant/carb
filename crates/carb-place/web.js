// A browser asks the person as soon as a page looks for its place. So nobody looks before the app asks, unless the person has
// said yes on an earlier day.
const geo = isSecureContext && navigator.geolocation, found = ({coords: c, timestamp}) => { x.place_found(c.latitude, c.longitude, c.accuracy, timestamp / 1e3); news() };
const says = n => { x.place_is(n); news() };
let watch;
if (!geo) x.place_is(4);
else allowed("geolocation", says);
asks.place = ([on]) => { geo.clearWatch(watch); if (on == 0) return;
  geo.getCurrentPosition(found, () => {}, {maximumAge: 6e5});
  // 1: the person has said no; else nothing here knows the place just now
  watch = geo.watchPosition(found, e => says(e.code == 1 ? 3 : 6), {enableHighAccuracy: true}) };
