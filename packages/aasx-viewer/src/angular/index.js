import { ChangeDetectionStrategy, Component, CUSTOM_ELEMENTS_SCHEMA, input, output } from '@angular/core';
import '../index.js';
import * as i0 from "@angular/core";
/** Angular component for the <aasx-viewer> web component. */
export class AasxViewerComponent {
    /** The view model from aasx-viewmodel. */
    model = input(null);
    /** Alias for model. */
    viewModel = input(null);
    /** Names of the sections to show, with a space between them. */
    sections = input();
    /** URL of a view model in JSON. */
    src = input();
    /** 'light', 'dark' or 'auto'. */
    theme = input();
    /** The user clicked a value, a document or a tree node. */
    nodeSelect = output();
    /** Alias for nodeSelect. */
    aasxSelect = output();
    onSelect(event) {
        const detail = event.detail;
        this.nodeSelect.emit(detail);
        this.aasxSelect.emit(detail);
    }
    static ɵfac = i0.ɵɵngDeclareFactory({ minVersion: "12.0.0", version: "18.2.14", ngImport: i0, type: AasxViewerComponent, deps: [], target: i0.ɵɵFactoryTarget.Component });
    static ɵcmp = i0.ɵɵngDeclareComponent({ minVersion: "17.1.0", version: "18.2.14", type: AasxViewerComponent, isStandalone: true, selector: "aasx-viewer-ng", inputs: { model: { classPropertyName: "model", publicName: "model", isSignal: true, isRequired: false, transformFunction: null }, viewModel: { classPropertyName: "viewModel", publicName: "viewModel", isSignal: true, isRequired: false, transformFunction: null }, sections: { classPropertyName: "sections", publicName: "sections", isSignal: true, isRequired: false, transformFunction: null }, src: { classPropertyName: "src", publicName: "src", isSignal: true, isRequired: false, transformFunction: null }, theme: { classPropertyName: "theme", publicName: "theme", isSignal: true, isRequired: false, transformFunction: null } }, outputs: { nodeSelect: "nodeSelect", aasxSelect: "aasxSelect" }, ngImport: i0, template: `
    <aasx-viewer
      [model]="model() ?? viewModel()"
      [attr.sections]="sections()"
      [attr.src]="src()"
      [attr.theme]="theme()"
      (aasx-select)="onSelect($event)"></aasx-viewer>
  `, isInline: true, styles: [":host { display: block; }"], changeDetection: i0.ChangeDetectionStrategy.OnPush });
}
i0.ɵɵngDeclareClassMetadata({ minVersion: "12.0.0", version: "18.2.14", ngImport: i0, type: AasxViewerComponent, decorators: [{
            type: Component,
            args: [{ selector: 'aasx-viewer-ng', standalone: true, schemas: [CUSTOM_ELEMENTS_SCHEMA], changeDetection: ChangeDetectionStrategy.OnPush, template: `
    <aasx-viewer
      [model]="model() ?? viewModel()"
      [attr.sections]="sections()"
      [attr.src]="src()"
      [attr.theme]="theme()"
      (aasx-select)="onSelect($event)"></aasx-viewer>
  `, styles: [":host { display: block; }"] }]
        }] });
export default AasxViewerComponent;
