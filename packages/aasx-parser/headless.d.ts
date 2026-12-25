import type { AasxPackage } from './index.js';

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
  dataUrl: string;
}

export interface HandoverDocumentationViewModel {
  submodelId: string;
  documents: HandoverDocument[];
}

export interface CarbonFootprintViewModel {
  submodelId: string;
  elements: Array<Record<string, any>>;
}

export interface TreeNode {
  id: string;
  label: string;
  type: string;
  value?: string;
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
 * @param pkg An opened AasxPackage instance or environment object
 * @param options Configuration options
 */
export declare function toHeadlessViewModel(
  pkg: AasxPackage | Record<string, any>,
  options?: HeadlessOptions
): DigitalTwinViewModel;

/**
 * Transforms a raw AAS V3 JSON Environment into a standardized Headless ViewModel.
 *
 * @param env Raw AAS V3 Environment object
 * @param options Configuration options
 */
export declare function fromEnvironment(
  env: Record<string, any>,
  options?: HeadlessOptions
): DigitalTwinViewModel;

/**
 * Helper to select the preferred language string with automatic fallback.
 */
export declare function getLocalizedText(
  val: Array<{ language: string; text: string }> | string,
  prefLang?: string
): string;

declare const _default: {
  toHeadlessViewModel: typeof toHeadlessViewModel;
  fromEnvironment: typeof fromEnvironment;
  getLocalizedText: typeof getLocalizedText;
};

export default _default;
