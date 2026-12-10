'use strict';

// A page may not paint a surface without the family contour. The runtime already refuses any painted element
// that carries no contour (surface-not-nine-slice) — it strips the paint, names the code and records it — but
// only when something asks it to look. This is that ask: once when the drawing is loaded, and again whenever
// the log grows, so a message bubble is held to the same rule as the buttons in the markup.
(async function audit() {
  const contour = await import('./contour.js');
  await contour.loadContour('./contour.json');
  const run = () => {
    contour.fillContours(document);
    const refused = contour.auditSurfaces(document);
    // The audit result belongs in the log, not on the page: a player reads the page, and a
    // refusal count is not something they can act on. The body dataset stays, so a probe
    // reads the same result without the page painting it.
    document.body.dataset.contourAudit = refused ? 'refused:' + refused : 'held';
    if (refused) console.warn('contour refused: ' + refused + ' painted surface(s) carry no contour');
  };
  if (document.readyState === 'complete') run();
  else window.addEventListener('load', run, { once: true });
  const log = document.getElementById('log');
  if (log) new MutationObserver(run).observe(log, { childList: true, subtree: true });
})();
