// Behind the page's own address stands what is meant, and it is said once: a page that is loaded anew does not hear it again.
const say = s => load(new TextEncoder().encode(s)), plain = location.href.split("#")[0];
const look = () => { if (!location.hash.startsWith("#/")) return; say(location.hash.slice(2)); x.link_came(); history.replaceState(0, "", plain); news() };
say(plain); x.link_here(); addEventListener("hashchange", look); look();
