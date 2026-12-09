// dropfx.js — Ablegen auf einer Active Zone (DESIGN.md 4.3, 4.13): wie die
// Karte zeigt, dass etwas angekommen ist. Seit 0.52.0 fest die Miniatur
// (Lukas 08.12., DESIGN 4.24b). Gleich in der Leiste der App (app.js)
// und der Zonenleiste am ganzen Mac (dropbar.js).

(function () {
  const EASE = "cubic-bezier(0.2, 0.7, 0.2, 1)"; // --sheet-ease
  const MOVE = 280;

  function el(tag, cls, text) {
    const node = document.createElement(tag);
    if (cls) node.className = cls;
    if (text != null) node.textContent = text;
    return node;
  }

  // Stehzeit nach dem Ablegen (0.40.24): zwischen „sofort weg“ (0.35 s) und
  // „kurz stehen“ (1.2 s), danach 0.28 s ausblenden
  const LEAVE = 700;
  const reduced = () => matchMedia("(prefers-reduced-motion: reduce)").matches;

  // Bild der ersten Datei; null, wenn es keins gibt oder es nicht schnell lädt
  async function preview(opts) {
    const path = opts.paths[0];
    try {
      // opts.url: schon bekanntes Vorschaubild (eigene Objekte in der App)
      if (!opts.url && !(await opts.invoke("dropbar_preview", { path }))) return null;
      const img = new Image();
      img.src = opts.url || opts.src(path);
      await Promise.race([img.decode(), new Promise((_, no) => setTimeout(no, 250))]);
      return img;
    } catch {
      return null;
    }
  }

  // Miniatur: vom Zeiger (Punkte im Fenster) in die Ecke der Karte
  function stamp(card, img, pos, more) {
    const s = el("div", "fx-stamp");
    s.appendChild(img);
    if (more > 0) s.appendChild(el("span", "fx-mono fx-more", "+" + more));
    card.appendChild(s);
    if (!pos || reduced()) return;
    const r = img.getBoundingClientRect();
    const dx = pos.x - (r.left + r.width / 2);
    const dy = pos.y - (r.top + r.height / 2);
    img.animate([{ transform: `translate(${dx}px, ${dy}px) scale(2.4)` }, { transform: "none" }], { duration: MOVE, easing: EASE });
  }

  // Beim Loslassen, bevor gesichert ist. parts: { num, name, hint };
  // opts: { paths, pos, invoke, src, url? }. Gibt das Spiel für land() zurück.
  async function begin(card, parts, opts) {
    const play = { card };
    card.classList.add("fx", "fx-is-mini");
    const img = await preview(opts);
    if (img) stamp(card, img, opts.pos, opts.paths.length - 1);
    return play;
  }

  // Gesichert: dann darf die Leiste gehen
  async function land(play) {
    play.card.classList.add("fx-landed");
    return LEAVE;
  }

  function fail(play) {
    play.card.querySelector(".fx-stamp")?.remove();
  }

  window.ArchiverDropFx = { begin, land, fail };
})();
