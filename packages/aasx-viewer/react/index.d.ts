import * as React from 'react';
import type { DigitalTwinViewModel } from 'aasx-viewmodel';
import type { AasxViewerElement, AasxSelectDetail } from '../index.js';

export interface AasxViewerProps extends Omit<React.HTMLAttributes<HTMLElement>, 'onSelect'> {
  /** The parsed AAS ViewModel object (from aasx-viewmodel). */
  model?: DigitalTwinViewModel | null;

  /** Alias for model. */
  viewModel?: DigitalTwinViewModel | null;

  /** Space-delimited sections to render ('identification nameplate technical timeseries documentation files hierarchy passport'). */
  sections?: string;

  /** URL of a view model in JSON. */
  src?: string;

  /** Color theme ('light' | 'dark' | 'auto'). */
  theme?: 'light' | 'dark' | 'auto';

  /** Event triggered when an asset property, marking, or document is clicked. */
  onNodeSelect?: (detail: AasxSelectDetail, event: CustomEvent<AasxSelectDetail>) => void;

  /** Alias for onNodeSelect. */
  onSelect?: (detail: AasxSelectDetail, event: CustomEvent<AasxSelectDetail>) => void;
}

export declare const AasxViewer: React.ForwardRefExoticComponent<
  AasxViewerProps & React.RefAttributes<AasxViewerElement>
>;

export default AasxViewer;
