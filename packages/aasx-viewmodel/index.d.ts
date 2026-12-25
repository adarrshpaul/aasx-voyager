export interface HeadlessMarking {
  name: string;
  fileUrl: string | null;
}

export interface DigitalNameplateViewModel {
  submodelId: string;
  manufacturerName: string;
  productDesignation: string;
  serialNumber: string;
  yearOfConstruction: string;
  orderCode: string;
  markings: HeadlessMarking[];
}

export interface TechnicalDataProperty {
  key: string;
  label: string;
  value: string;
  unit: string;
  formatted: string;
  valueType: string;
}

export interface TechnicalDataSection {
  title: string;
  properties: TechnicalDataProperty[];
}

export interface TechnicalDataViewModel {
  submodelId: string;
  sections: TechnicalDataSection[];
}

export interface HandoverDocument {
  id: string;
  title: string;
  fileName: string;
  contentType: string;
  /** Data URL of an embedded file, web address of an external file, or an empty string when the file is missing. */
  dataUrl: string;
  path: string;
  status: AttachedFile['status'];
}

/** One part of a time series. The records are in the package, in a file, or in a database that only the endpoint names. */
export type TimeSeriesSegment = {
  name: string;
  description: string;
  state: string;
  startTime: string;
  endTime: string;
  recordCount: number;
} & (
  | { kind: 'internal'; columns: string[]; rows: string[][] }
  | { kind: 'external'; /** Index in `files`. */ file: number | null }
  | { kind: 'linked'; endpoint: string; query: string }
);

export interface TimeSeries {
  submodelId: string;
  name: string;
  description: string;
  segments: TimeSeriesSegment[];
}

/** Any file of the package, a Blob element, or a file that an element names. */
export interface AttachedFile {
  /** Path inside the package, or the web address of an external file. Empty for a Blob element. */
  path: string;
  name: string;
  /** Title of the document that uses the file. The file name when there is no title. */
  title: string;
  contentType: string;
  /** "text" is CSV, JSON, XML and other text. "other" has no preview, for example a CAD model. */
  kind: 'image' | 'pdf' | 'text' | 'audio' | 'video' | 'other';
  /** "package": the part only describes the package, for example its relationships or the AAS environment. */
  role: 'attachment' | 'package';
  /** "missing": an element names this file, but the package does not contain it. */
  status: 'embedded' | 'external' | 'missing' | 'damaged';
  /** The bytes as a data URL. Null when the file is external or missing. */
  dataUrl: string | null;
  /** Web address of an external file. */
  url: string | null;
  /** Elements that use the file, for example "HandoverDocumentation/Document01/DigitalFile". */
  usedBy: string[];
}

export interface HandoverDocumentationViewModel {
  submodelId: string;
  documents: HandoverDocument[];
}

export interface CarbonFootprintViewModel {
  submodelId: string;
  /** The first CO2 amount, as written in the file, or null when the submodel has no value. */
  totalCo2e: string | null;
  /** How many CO2 amounts the submodel has. They are not added up. */
  valueCount: number;
  /** Unit from the submodel, or an empty string. */
  unit: string;
  calculationMethod: string | null;
  hasData: boolean;
}

export interface TreeNode {
  id: string;
  label: string;
  type: string;
  value?: string;
  /** Index in `files`, when the element is a File or Blob with content. */
  file?: number;
  children?: TreeNode[];
}

export interface HeadlessAssetShell {
  id: string;
  idShort: string;
  displayName: string;
  description: string;
  assetKind: string;
  globalAssetId: string;
  specificAssetIds: Record<string, string>;
  thumbnailUrl: string | null;
}

export interface CustomSubmodelViewModel {
  id: string;
  idShort?: string;
  semanticId: string;
  elementsCount: number;
  tree: TreeNode[];
}

export interface DigitalTwinViewModel {
  shell: HeadlessAssetShell;
  nameplate: DigitalNameplateViewModel | null;
  technicalData: TechnicalDataViewModel | null;
  documentation: HandoverDocumentationViewModel | null;
  carbonFootprint: CarbonFootprintViewModel | null;
  customSubmodels: CustomSubmodelViewModel[];
  tree: TreeNode[];
  /** All files of the package, with attachments first. */
  files: AttachedFile[];
  /** Time series and event history (IDTA 02008), one for each submodel. */
  timeSeries: TimeSeries[];
  /** Number of parts in the package, with the parts that only describe the package. */
  filesCount: number;
}

export interface HeadlessOptions {
  /** Preferred language for multi-language strings (e.g. 'en', 'de', 'fr') */
  language?: string;
}

/**
 * Transforms an AASX package or AAS environment into an industry-standard, presentation-agnostic Headless ViewModel.
 * Perfectly decouples data resolution from any UI design system (React, Vue, Svelte, Tailwind, or custom UI).
 *
 * @param pkg An open file from aasx-parser, or an AAS V3 environment object
 * @param options Configuration options
 */
export declare function toHeadlessViewModel(
  pkg: Record<string, any>,
  options?: HeadlessOptions
): DigitalTwinViewModel;

/**
 * Transforms an AASX package or AAS environment into an industry-standard, presentation-ready ViewModel.
 * Alias for toHeadlessViewModel.
 */
export declare const toViewModel: typeof toHeadlessViewModel;

/**
 * Helper to select the preferred language string with automatic fallback.
 */
export declare function getLocalizedText(
  val: Array<{ language: string; text: string }> | string,
  prefLang?: string
): string;

declare const _default: {
  toHeadlessViewModel: typeof toHeadlessViewModel;
  toViewModel: typeof toViewModel;
  getLocalizedText: typeof getLocalizedText;
};

export default _default;
