// What a browser prints is this very page. So the pages lie in it, unseen on the screen, and on paper there is nothing else; until
// they are there, whoever prints by the menu of the browser gets the page as it is.
const place = new Intl.Locale(navigator.language).maximize().region, letter = /^(US|CA|MX|CL|CO|CR|DO|GT|NI|PA|PH|PR|SV|VE)$/.test(place);
x.print_can(window.print ? 1 + 2 * letter : 0);
const papers = document.createElement("div"); papers.id = "papers";
const how = document.createElement("style"); how.textContent = `#papers{display:none}@page{size:${letter ? "letter" : "A4"};margin:0}
@media print{html,body{height:auto;overflow:visible;background:#fff}body>*{display:none}#papers{display:block}#papers svg{display:block;break-after:page;white-space:pre}#papers svg:last-of-type{break-after:auto}#papers svg svg{display:inline}}`;
asks.print = ([pages]) => { if (pages == null) return news();
  papers.innerHTML = pages; document.body.append(how, papers);
  // a font or a picture that is not there yet would be missing on paper
  const fonts = [...document.fonts].filter(f => f.family.startsWith("paper")).map(f => f.load());
  const pictures = [...papers.querySelectorAll("image")].map(i => { const p = new Image(); p.src = i.getAttribute("href"); return p.decode() });
  Promise.allSettled([...fonts, ...pictures]).then(() => { window.print();
    // on a phone the window is only opening now; whoever touches the page has closed it
    addEventListener("pointerdown", () => { papers.replaceChildren(); how.remove(); papers.remove() }, {once: true}) }) };
