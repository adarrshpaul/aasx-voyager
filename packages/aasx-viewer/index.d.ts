import type { AttachedFile, DigitalTwinViewModel } from 'aasx-viewmodel';

export type AasViewModel = DigitalTwinViewModel;

export interface AasxSelectDetail {
  id: string;
  target?: HTMLElement;
}

export declare class AasxViewerElement extends HTMLElement {
  static readonly observedAttributes: string[];

  /** The parsed AAS ViewModel instance to render. */
  model: DigitalTwinViewModel | null;

  /** Alias for model. */
  viewModel: DigitalTwinViewModel | null;

  connectedCallback(): void;
  disconnectedCallback(): void;
  attributeChangedCallback(name: string, oldValue: string | null, newValue: string | null): void;
}

export declare function defineAasxViewer(tagName?: string): void;

declare global {
  interface HTMLElementTagNameMap {
    'aasx-viewer': AasxViewerElement;
  }
  interface HTMLElementEventMap {
    'aasx-select': CustomEvent<AasxSelectDetail>;
    'aasx-error': CustomEvent<Error>;
    /** Before an image or PDF opens. Call preventDefault() to show it in your own way. */
    'aasx-open-file': CustomEvent<AttachedFile>;
    /** Before a file downloads. Call preventDefault() to handle it in your own way. */
    'aasx-download-file': CustomEvent<AttachedFile>;
  }
}

export default AasxViewerElement;
