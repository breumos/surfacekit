// The page's side of the editor. Any frontend works if it marks each block with `data-sk-block`
// and each text it lets people type into with `data-sk-field`.
(() => {
  const editor = document.currentScript.dataset.editor || location.origin;
  const tell = (message) => parent.postMessage({ surface: message }, editor);
  const find = (id) => document.querySelector(`[data-sk-block="${CSS.escape(id)}"]`);

  // A block's wrapper has no box of its own, so its children carry the outline.
  const style = document.createElement("style");
  style.textContent = `
    [data-sk-block] > * { cursor: pointer; }
    [data-sk-block]:hover > * { outline: 1px dashed #1f4fd8; outline-offset: -1px; }
    [data-sk-block][data-sk-selected] > * { outline: 2px solid #1f4fd8; outline-offset: -2px; }
    [data-sk-field] { cursor: text; }`;
  document.head.append(style);

  const arm = () =>
    document.querySelectorAll("[data-sk-field]").forEach((field) => {
      field.contentEditable = "plaintext-only";
    });

  // Text being typed on the page is already right there, so rendering it again would only move
  // the cursor.
  let typing = null;

  document.addEventListener("click", (event) => {
    const block = event.target.closest("[data-sk-block]");
    if (event.target.closest("a")) event.preventDefault();
    if (block) tell({ type: "select", id: block.dataset.skBlock });
  });

  document.addEventListener("input", ({ target }) => {
    const block = target.closest("[data-sk-block]");
    if (!block || !target.dataset.skField) return;
    typing = target;
    tell({ type: "edit", id: block.dataset.skBlock, name: target.dataset.skField, text: target.textContent });
  });
  document.addEventListener("focusout", () => (typing = null));

  addEventListener("message", ({ source, origin, data }) => {
    if (source !== parent || origin !== editor || !data?.surface) return;
    const { type, id, html } = data.surface;

    if (type === "select") {
      document.querySelectorAll("[data-sk-selected]").forEach((block) => block.removeAttribute("data-sk-selected"));
      find(id)?.setAttribute("data-sk-selected", "");
      find(id)?.firstElementChild?.scrollIntoView({ block: "nearest" });
    } else if (type === "replace" && !typing) {
      const template = document.createElement("template");
      template.innerHTML = html;
      find(id)?.replaceChildren(...template.content.firstElementChild.childNodes);
      arm();
    } else if (type === "reload" && !typing) {
      location.reload();
    }
  });

  arm();
  tell({ type: "ready" });
})();
