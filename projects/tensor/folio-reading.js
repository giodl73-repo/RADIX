/** Apply reader settings sent by the Folio host without reloading the lesson. */
const root = document.documentElement;
window.addEventListener("message", (event) => {
  const settings = event.data;
  if (window.parent === window || event.source !== window.parent ||
      settings?.type !== "folio.lesson-reading.v1" ||
      !Number.isInteger(settings.textScale) || settings.textScale < 65 || settings.textScale > 115 ||
      !["auto", "one", "two"].includes(settings.columns)) return;

  root.style.setProperty("--lesson-text-size", settings.textScale + "%");
  root.dataset.folioColumns = settings.columns;
  root.toggleAttribute("data-folio-compact", settings.textScale <= 85);
});

if (window.parent !== window) {
  document.addEventListener("click", event => {
    const link = event.target.closest("a[data-folio-link]");
    if (!link) return;
    event.preventDefault();
    window.parent.postMessage({type:"folio.lesson-link.v1", id:link.dataset.folioLink}, "*");
  });
  let lastHeight = 0;
  const reportHeight = () => {
    const height = Math.ceil(Math.max(document.body.offsetHeight, document.body.scrollHeight));
    if (height === lastHeight) return;
    lastHeight = height;
    window.parent.postMessage({type:"folio.lesson-height.v1", height}, "*");
  };
  const sizeObserver = new ResizeObserver(reportHeight);
  sizeObserver.observe(document.body);
  window.addEventListener("load", reportHeight);
  reportHeight();
}
