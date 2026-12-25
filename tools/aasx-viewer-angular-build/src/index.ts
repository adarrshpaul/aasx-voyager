import { ChangeDetectionStrategy, Component, CUSTOM_ELEMENTS_SCHEMA, input, output } from '@angular/core';
import type { DigitalTwinViewModel } from 'aasx-viewmodel';
import '../index.js';
import type { AasxSelectDetail } from '../index.js';

/** Angular component for the <aasx-viewer> web component. */
@Component({
  selector: 'aasx-viewer-ng',
  standalone: true,
  schemas: [CUSTOM_ELEMENTS_SCHEMA],
  changeDetection: ChangeDetectionStrategy.OnPush,
  styles: ':host { display: block; }',
  template: `
    <aasx-viewer
      [model]="model() ?? viewModel()"
      [attr.sections]="sections()"
      [attr.src]="src()"
      [attr.theme]="theme()"
      (aasx-select)="onSelect($event)"></aasx-viewer>
  `,
})
export class AasxViewerComponent {
  /** The view model from aasx-viewmodel. */
  readonly model = input<DigitalTwinViewModel | null>(null);
  /** Alias for model. */
  readonly viewModel = input<DigitalTwinViewModel | null>(null);
  /** Names of the sections to show, with a space between them. */
  readonly sections = input<string>();
  /** URL of a view model in JSON. */
  readonly src = input<string>();
  /** 'light', 'dark' or 'auto'. */
  readonly theme = input<string>();

  /** The user clicked a value, a document or a tree node. */
  readonly nodeSelect = output<AasxSelectDetail>();
  /** Alias for nodeSelect. */
  readonly aasxSelect = output<AasxSelectDetail>();

  onSelect(event: Event): void {
    const detail = (event as CustomEvent<AasxSelectDetail>).detail;
    this.nodeSelect.emit(detail);
    this.aasxSelect.emit(detail);
  }
}

export default AasxViewerComponent;
