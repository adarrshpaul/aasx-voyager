import { AasxViewerElement } from "./element.js";
export { AasxViewerElement };

export function defineAasxViewer(tag = "aasx-viewer") {
  if (typeof customElements !== "undefined" && !customElements.get(tag)) {
    // One class can only be registered once, so other tag names get a subclass.
    customElements.define(tag, tag === "aasx-viewer" ? AasxViewerElement : class extends AasxViewerElement {});
  }
}

if (typeof customElements !== "undefined") defineAasxViewer();

export default AasxViewerElement;
