// The links and ordered lesson numbers work without scripting. On one web
// origin the same lesson keeps its checkmark across the standalone guides.
(() => {
  const panel = document.querySelector("[data-study]");
  const key = "tensor.study.v1.";
  if (!panel) {
    // Each short path follows its own lesson order.
    // The fragment also selects the path navigation with scripts disabled.
    const path = document.querySelector("#tensor-track, #proof-track");
    if (!path) return;
    const name = location.pathname.split("/").pop();
    const bottom = path.cloneNode(true);
    bottom.removeAttribute("id");
    bottom.setAttribute("aria-label", "Continue the " + (path.id === "proof-track" ? "proof" : "tensor") + " path");
    const label = document.createElement("label");
    const done = document.createElement("input");
    done.type = "checkbox";
    label.append(done, " Mark this lesson complete");
    bottom.prepend(label);
    document.querySelector("main").append(bottom);
    const sync = () => {
      bottom.hidden = location.hash !== "#" + path.id;
      try { done.checked = localStorage.getItem(key + name) === "1"; }
      catch { label.hidden = true; }
    };
    done.addEventListener("change", () => {
      try {
        if (done.checked) localStorage.setItem(key + name, "1");
        else localStorage.removeItem(key + name);
      } catch {
        label.textContent = "This browser could not save the checkmark.";
      }
    });
    window.addEventListener("pageshow", sync);
    window.addEventListener("storage", sync);
    window.addEventListener("hashchange", sync);
    sync();
    return;
  }
  const search = panel.querySelector("input[type=search]");
  const progress = panel.querySelector("progress");
  const status = panel.querySelector("output");
  const next = panel.querySelector("[data-next]");
  const groups = Array.from(document.querySelectorAll("[data-lessons]"));
  const lessons = [];
  let stored = true;
  const read = name => {
    try { return localStorage.getItem(key + name) === "1"; }
    catch { stored = false; return false; }
  };
  const normalize = text => text.trim().toLocaleLowerCase().normalize("NFD").replace(/\p{M}/gu, "");
  for (const group of groups) {
    for (const list of group.querySelectorAll("ol")) {
      for (const [index, item] of Array.from(list.children).entries()) {
        const link = item.querySelector("a");
        const name = link.getAttribute("href").split("#")[0];
        const number = String(item.value || list.start + index);
        const title = link.textContent;
        const label = document.createElement("label");
        const check = document.createElement("input");
        check.type = "checkbox";
        check.setAttribute("aria-label", "Read lesson " + number + " · " + title);
        check.checked = read(name);
        check.addEventListener("change", () => {
          try {
            if (check.checked) localStorage.setItem(key + name, "1");
            else localStorage.removeItem(key + name);
          } catch { stored = false; }
          refresh();
        });
        label.append(check);
        item.prepend(label);
        lessons.push({name, number, group, item, link, check,
          words: normalize([number, title, item.dataset.terms || "", group.querySelector("h2").textContent].join(" "))});
      }
    }
  }

  function refresh() {
    const terms = normalize(search.value).split(/\s+/).filter(Boolean);
    let done = 0, matches = 0, resume;
    for (const {item, link, check, number, words} of lessons) {
      const visible = terms.every(term => /^\d+$/.test(term) ? number === term : words.includes(term));
      item.hidden = !visible;
      item.classList.toggle("done", check.checked);
      if (check.checked) done++;
      if (visible) {
        matches++;
        if (!check.checked && !resume) resume = {link, number};
      }
    }
    for (const group of groups) group.hidden = !group.querySelector("ol li:not([hidden])");
    for (const volume of document.querySelectorAll("[data-volume]")) {
      volume.hidden = !volume.querySelector("[data-lessons]:not([hidden])");
    }
    progress.max = lessons.length;
    progress.value = done;
    status.textContent = done + " of " + lessons.length + " read" +
      (terms.length ? " · " + matches + (matches === 1 ? " match" : " matches") : "");
    panel.querySelector("[data-no-match]").hidden = matches !== 0;
    panel.querySelector("[data-finished]").hidden = !matches || !!resume;
    panel.querySelector("[data-reset]").hidden = !search.value;
    if (resume) {
      next.href = resume.link.href;
      next.textContent = "Next unread · " + resume.number + " · " + resume.link.textContent;
    }
    next.hidden = !resume;
    panel.querySelector("small").textContent = stored
      ? "Check a lesson as you finish. This browser keeps your marks on this site. Folio saves its own route progress."
      : "Storage is unavailable. Checkmarks last while this page stays open.";
  }

  search.addEventListener("input", refresh);
  panel.querySelector("[data-reset]").addEventListener("click", () => {
    search.value = "";
    refresh();
    search.focus();
  });
  function revealTarget() {
    const target = document.getElementById(location.hash.slice(1));
    if (target?.closest("[hidden]") && search.value) {
      search.value = "";
      refresh();
      target.scrollIntoView();
    }
  }
  window.addEventListener("hashchange", revealTarget);
  function sync() {
    if (stored) for (const entry of lessons) entry.check.checked = read(entry.name);
    refresh();
  }
  window.addEventListener("storage", sync);
  window.addEventListener("pageshow", sync);
  panel.hidden = false;
  refresh();
  revealTarget();
})();
