import { html } from "./html.js";
import { CSS } from "./styles.js";
import * as render from "./render/sections.js";
import { openFile, downloadFile } from "./preview.js";

const SECTIONS = [
  "identification",
  "nameplate",
  "technical",
  "timeseries",
  "documentation",
  "files",
  "hierarchy",
  "passport",
];
// On a server there is no HTMLElement. An empty class lets the module load there.
const Base = typeof globalThis !== "undefined" && globalThis.HTMLElement ? globalThis.HTMLElement : class {};
let sharedSheet = null;

export class AasxViewerElement extends Base {
  static get observedAttributes() {
    return ["sections", "src", "theme"];
  }
  #model = null;
  #root = null;
  #openNodes = new Set();
  #renderQueued = false;
  #request = null;

  constructor() {
    super();
    if (typeof this.attachShadow != "function") return;
    this.#root = this.attachShadow({ mode: "open" });
    if (typeof Document !== "undefined" && "adoptedStyleSheets" in Document.prototype) {
      if (!sharedSheet) {
        sharedSheet = new CSSStyleSheet();
        sharedSheet.replaceSync(CSS);
      }
      this.#root.adoptedStyleSheets = [sharedSheet];
    } else {
      const style = document.createElement("style");
      style.textContent = CSS;
      this.#root.appendChild(style);
    }
    this.#root.addEventListener("click", (event) => this.#onClick(event));
    // Remembers which tree nodes are open, so that a new render keeps them open.
    this.#root.addEventListener(
      "toggle",
      (event) => {
        const node = event.target;
        if (node && node.dataset && node.dataset.id) {
          if (node.open) this.#openNodes.add(node.dataset.id);
          else this.#openNodes.delete(node.dataset.id);
        }
      },
      true,
    );
  }

  #onClick(event) {
    const fileButton = event.target.closest("[data-open],[data-download]");
    if (fileButton) {
      const isOpen = fileButton.dataset.open !== undefined;
      const index = +(isOpen ? fileButton.dataset.open : fileButton.dataset.download);
      const file = this.#model && this.#model.files && this.#model.files[index];
      if (!file) return;
      const allowed = this.dispatchEvent(
        new CustomEvent(isOpen ? "aasx-open-file" : "aasx-download-file", {
          detail: file,
          bubbles: true,
          composed: true,
          cancelable: true,
        }),
      );
      if (allowed) {
        if (isOpen) openFile(this.#root, file);
        else downloadFile(file);
      }
      return;
    }
    const target = event.target.closest("[data-select]");
    if (target) {
      const id = target.dataset.select || target.textContent;
      this.dispatchEvent(
        new CustomEvent("aasx-select", { detail: { id, target }, bubbles: true, composed: true }),
      );
    }
  }

  get model() {
    return this.#model;
  }
  set model(value) {
    this.#model = value;
    this.#queueRender();
  }
  get viewModel() {
    return this.#model;
  }
  set viewModel(value) {
    this.model = value;
  }

  connectedCallback() {
    // A framework can set the property before the element is defined. Pass that value to the setter.
    if (Object.hasOwn(this, "model")) {
      const value = this.model;
      delete this.model;
      this.model = value;
    }
    if (Object.hasOwn(this, "viewModel")) {
      const value = this.viewModel;
      delete this.viewModel;
      this.viewModel = value;
    }
    this.#queueRender();
  }
  disconnectedCallback() {
    if (this.#request) this.#request.abort();
  }
  attributeChangedCallback(name, oldValue, newValue) {
    if (oldValue === newValue) return;
    if (name === "src" && newValue) this.#load(newValue);
    else this.#queueRender();
  }

  async #load(url) {
    if (this.#request) this.#request.abort();
    this.#request = new AbortController();
    try {
      const response = await fetch(url, { signal: this.#request.signal });
      if (!response.ok) throw new Error(`${url}: HTTP ${response.status}`);
      this.model = await response.json();
    } catch (error) {
      if (error.name !== "AbortError") {
        this.dispatchEvent(new CustomEvent("aasx-error", { detail: error, bubbles: true, composed: true }));
      }
    }
  }

  #queueRender() {
    if (this.#renderQueued) return;
    this.#renderQueued = true;
    const run = () => {
      this.#renderQueued = false;
      this.#render();
    };
    if (typeof queueMicrotask == "function") queueMicrotask(run);
    else setTimeout(run, 0);
  }

  #render() {
    if (!this.#root) return;
    const model = this.#model;
    if (!model) {
      this.#root.innerHTML =
        '<div class="empty-state" part="empty"><slot name="empty">Waiting for AAS Digital Twin data...</slot></div>';
      return;
    }
    const attribute = this.getAttribute("sections");
    const wanted = new Set((attribute || SECTIONS.join(" ")).split(/[\s,]+/));
    const renderers = {
      identification: () => render.identification(model),
      nameplate: () => render.nameplate(model),
      technical: () => render.technicalData(model),
      timeseries: () => render.timeseries(model),
      documentation: () => render.documentation(model),
      files: () => render.files(model, wanted.has("documentation")),
      hierarchy: () => render.hierarchy(model, this.#openNodes),
      passport: () => render.passport(model),
    };
    const parts = SECTIONS.filter((name) => wanted.has(name) && renderers[name]).map((name) => renderers[name]());
    this.#root.innerHTML = html`<div class="root" part="root">${parts}</div>`.v;
  }
}
