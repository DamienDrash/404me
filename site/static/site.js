// Optional extras: filter in the company list and a copy button. Everything works without them.
"use strict";
const fold = (s) => s.toLowerCase().normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/ß/g, "ss");

const box = document.getElementById("search");
if (box) {
  const input = document.getElementById("q");
  const status = document.getElementById("found");
  const rows = [...document.querySelectorAll("[data-q]")].map((el) => [el, fold(el.dataset.q)]);
  const groups = [...document.querySelectorAll(".group")];
  const filter = () => {
    const words = fold(input.value).split(/\s+/).filter(Boolean);
    let n = 0;
    for (const [el, text] of rows) {
      el.hidden = !words.every((w) => text.includes(w));
      if (!el.hidden) n++;
    }
    for (const g of groups) g.hidden = !g.querySelector("[data-q]:not([hidden])");
    status.textContent = !words.length ? "" : n ? status.dataset.found.replace("{n}", n) : status.dataset.none;
  };
  box.hidden = false;
  input.addEventListener("input", filter);
  if (input.value) filter(); // value kept by the browser after going back
}

const copy = document.getElementById("copy");
if (copy && navigator.clipboard) {
  const label = copy.textContent;
  copy.hidden = false;
  copy.setAttribute("aria-live", "polite");
  copy.addEventListener("click", async () => {
    await navigator.clipboard.writeText(document.getElementById("letter-text").textContent);
    copy.textContent = copy.dataset.done;
    setTimeout(() => (copy.textContent = label), 2000);
  });
}
