import type { DigitalTwinViewModel } from 'aasx-viewmodel';
import '../index.js';
import type { AasxSelectDetail } from '../index.js';
import * as i0 from "@angular/core";
/** Angular component for the <aasx-viewer> web component. */
export declare class AasxViewerComponent {
    /** The view model from aasx-viewmodel. */
    readonly model: import("@angular/core").InputSignal<DigitalTwinViewModel | null>;
    /** Alias for model. */
    readonly viewModel: import("@angular/core").InputSignal<DigitalTwinViewModel | null>;
    /** Names of the sections to show, with a space between them. */
    readonly sections: import("@angular/core").InputSignal<string | undefined>;
    /** URL of a view model in JSON. */
    readonly src: import("@angular/core").InputSignal<string | undefined>;
    /** 'light', 'dark' or 'auto'. */
    readonly theme: import("@angular/core").InputSignal<string | undefined>;
    /** The user clicked a value, a document or a tree node. */
    readonly nodeSelect: import("@angular/core").OutputEmitterRef<AasxSelectDetail>;
    /** Alias for nodeSelect. */
    readonly aasxSelect: import("@angular/core").OutputEmitterRef<AasxSelectDetail>;
    onSelect(event: Event): void;
    static ɵfac: i0.ɵɵFactoryDeclaration<AasxViewerComponent, never>;
    static ɵcmp: i0.ɵɵComponentDeclaration<AasxViewerComponent, "aasx-viewer-ng", never, { "model": { "alias": "model"; "required": false; "isSignal": true; }; "viewModel": { "alias": "viewModel"; "required": false; "isSignal": true; }; "sections": { "alias": "sections"; "required": false; "isSignal": true; }; "src": { "alias": "src"; "required": false; "isSignal": true; }; "theme": { "alias": "theme"; "required": false; "isSignal": true; }; }, { "nodeSelect": "nodeSelect"; "aasxSelect": "aasxSelect"; }, never, never, true, never>;
}
export default AasxViewerComponent;
