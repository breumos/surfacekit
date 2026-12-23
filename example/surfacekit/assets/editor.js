// The admin's side of the editor. The page being edited is in a frame, and the two only exchange
// messages, so it doesn't matter which server or framework rendered the page.
const $ = (selector) => document.querySelector(selector);
const frame = $("#page");
const settings = $("#settings");
const origin = frame && new URL(frame.src).origin;
const status = $("#status");
let selected = null;

async function request(method, url, body) {
  const response = await fetch(url, {
    method,
    headers: {
      Accept: "application/json",
      "Content-Type": "application/json",
      "X-CSRF-TOKEN": $('meta[name="csrf-token"]').content,
    },
    body: body && JSON.stringify(body),
  });
  if (!response.ok) {
    const { message } = await response.json().catch(() => ({}));
    throw new Error(message || `The server answered ${response.status}.`);
  }
  return response;
}

// Requests run one at a time, so our own saves never conflict with each other.
let queue = Promise.resolve();
function run(task, done = "") {
  queue = queue.then(async () => {
    try {
      await task();
      status.classList.remove("failed");
      status.textContent = done;
    } catch (error) {
      status.classList.add("failed");
      status.textContent = error.message;
    }
  });
  return queue;
}

// Typing is saved after a short pause, with every change since the last save in one request.
let pending = null;
function patch(url, changes) {
  if (pending && pending.url !== url) flush();
  clearTimeout(pending?.timer);
  pending = { url, changes: { ...pending?.changes, ...changes }, timer: setTimeout(flush, 250) };
}
function flush() {
  if (!pending) return;
  const { url, changes, timer } = pending;
  clearTimeout(timer);
  pending = null;
  run(async () => {
    const { html } = await (await request("PATCH", url, changes)).json();
    const id = url.split("/").pop();
    if (html) tell({ type: "replace", id, html });
    else if (html === null) tell({ type: "reload" });
  }, "Draft saved");
}

function tell(message) {
  frame?.contentWindow.postMessage({ surface: message }, origin);
}

function select(id) {
  flush();
  selected = id;
  document.querySelectorAll("[data-select]").forEach((button) => {
    button.setAttribute("aria-current", button.dataset.select === id);
  });
  tell({ type: "select", id });
  run(async () => {
    settings.innerHTML = await (await request("GET", `${frame.dataset.blocks}/${id}`)).text();
  });
}

const value = (input) =>
  input.type === "checkbox" ? input.checked : input.type === "number" ? input.valueAsNumber : input.value;

document.addEventListener("submit", (event) => {
  if (event.target.dataset.patch) event.preventDefault();
});

document.addEventListener("input", ({ target }) => {
  if (target.form?.dataset.patch && target.checkValidity()) {
    patch(target.form.dataset.patch, { [target.name]: value(target) });
  }
});

document.addEventListener("click", ({ target }) => {
  const { dataset } = target;
  const change = (method, path, body) => {
    flush();
    run(async () => {
      const { id } = await (await request(method, frame.dataset.blocks + path, body)).json();
      // The list and the page both change, so start over with the block selected.
      location.hash = id ?? "";
      location.reload();
    });
  };

  if (dataset.publish) {
    flush();
    run(() => request("POST", dataset.publish), "Published");
  } else if (dataset.select) select(dataset.select);
  else if (dataset.add) change("POST", "", { kind: dataset.add });
  else if (dataset.move) change("POST", `/${selected}/move`, { by: Number(dataset.move) });
  else if ("remove" in dataset) change("DELETE", `/${selected}`);
});

addEventListener("message", ({ source, origin: from, data }) => {
  if (!frame || source !== frame.contentWindow || from !== origin || !data?.surface) return;
  const { type, id, name, text } = data.surface;

  if (type === "ready" && selected) tell({ type: "select", id: selected });
  if (type === "select" && id !== selected) select(id);
  if (type === "edit") {
    const input = selected === id && settings.querySelector(`[name="${CSS.escape(name)}"]`);
    if (input) input.value = text;
    patch(`${frame.dataset.blocks}/${encodeURIComponent(id)}`, { [name]: text });
  }
});

if (frame && location.hash) select(location.hash.slice(1));
