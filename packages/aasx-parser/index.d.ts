/**
 * Embedded file reference inside an .aasx Open Packaging Conventions (OPC) container.
 */
export interface AasxFile {
  /** Relative path of the part inside the AASX container (e.g. '/aasx/files/spec.pdf') */
  path: string;
  /** MIME content type (e.g. 'application/pdf', 'image/png') */
  contentType: string;
}

/**
 * IEC 63278-1 Administrative Information (versioning and revision).
 */
export interface AasAdministrativeInformation {
  version?: string;
  revision?: string;
}

/**
 * Single key in an IEC 63278 Reference structure.
 */
export interface AasKey {
  type: string;
  value: string;
}

/**
 * IEC 63278 Reference (ModelReference or ExternalReference).
 */
export interface AasReference {
  type: 'ModelReference' | 'ExternalReference' | string;
  keys: AasKey[];
}

/**
 * IEC 63278-1 Specific Asset Identifier (e.g. SerialNumber, PartNumber, MAC).
 * Mandatory in EU DPP and Catena-X digital product passport profiles.
 */
export interface AasSpecificAssetId {
  name: string;
  value: string;
  externalSubjectId?: AasReference;
}

/**
 * IEC 63278-1 Qualifier (operational constraint, lifecycle state, or tolerance).
 */
export interface AasQualifier {
  type: string;
  valueType?: string;
  value?: string;
  valueId?: AasReference;
}

/**
 * Multi-language string entry.
 */
export interface AasLangString {
  language: string;
  text: string;
}

/**
 * Asset Information attached to an Asset Administration Shell.
 */
export interface AasAssetInformation {
  assetKind: 'Type' | 'Instance' | string;
  globalAssetId?: string;
  specificAssetIds?: AasSpecificAssetId[];
  assetType?: string;
  defaultThumbnail?: {
    path: string;
    contentType?: string;
  };
}

/**
 * Asset Administration Shell (IEC 63278-1 Part 1).
 */
export interface AasShell {
  id: string;
  idShort?: string;
  administration?: AasAdministrativeInformation;
  displayName?: AasLangString[];
  description?: AasLangString[];
  derivedFrom?: AasReference;
  assetInformation: AasAssetInformation;
  submodels: AasReference[];
}

/**
 * Submodel representing a specific technical domain or facet (IDTA).
 */
export interface AasSubmodel {
  id: string;
  idShort?: string;
  administration?: AasAdministrativeInformation;
  displayName?: AasLangString[];
  description?: AasLangString[];
  kind?: 'Template' | 'Instance' | string;
  semanticId?: AasReference;
  qualifiers?: AasQualifier[];
  submodelElements: Array<Record<string, any>>;
}

/**
 * Concept Description representing semantic data dictionaries (IEC 61360 / eCl@ss).
 */
export interface AasConceptDescription {
  id: string;
  idShort?: string;
  displayName?: AasLangString[];
  description?: AasLangString[];
  embeddedDataSpecifications?: Array<Record<string, any>>;
  isCaseOf?: AasReference[];
}

/**
 * Configuration options for initializing the WebAssembly runtime.
 */
export interface AasxInitOptions {
  /**
   * Custom WebAssembly source. Can be a pre-compiled `WebAssembly.Module`,
   * a `Response` from `fetch()`, a binary `ArrayBuffer`/`Uint8Array`, or a URL string.
   * If omitted, the runtime loads the embedded `aasx_bg.wasm` automatically.
   */
  wasm?: WebAssembly.Module | BufferSource | Response | string | URL;
}

/**
 * Handle to an opened Asset Administration Shell package (.aasx).
 * Supports explicit disposal via `.free()` or ECMAScript `using` statement (`Symbol.dispose`).
 */
export declare class AasxPackage {
  /**
   * The complete deserialized Asset Administration Shell Environment.
   * Follows IEC 63278 / IDTA 01005 specification.
   */
  readonly environment: {
    assetAdministrationShells?: AasShell[];
    submodels?: AasSubmodel[];
    conceptDescriptions?: AasConceptDescription[];
  };

  /**
   * List of Asset Administration Shells defined in the package.
   */
  readonly shells: AasShell[];

  /**
   * List of Submodels (e.g. Digital Nameplate, Technical Data, Carbon Footprint).
   */
  readonly submodels: AasSubmodel[];

  /**
   * List of Concept Descriptions (IEC 61360 / eCl@ss semantic definitions).
   */
  readonly conceptDescriptions: AasConceptDescription[];

  /**
   * Returns a list of all embedded binary files and documents inside the package manifest.
   */
  files(): AasxFile[];

  /**
   * Extracts raw bytes of an embedded file (e.g., manual PDF, CAD model, XML).
   * @param path Normalized path inside the package (e.g., '/aasx/files/manual.pdf')
   */
  file(path: string): Uint8Array;

  /**
   * Returns a Base64 data URI string for an embedded file.
   * Convenient for direct `<img src="...">` or `<iframe src="...">` rendering.
   * @param path Normalized path inside the package
   */
  fileDataUrl(path: string): string;

  /**
   * Returns the Base64 data URI of the primary asset thumbnail, if one is packaged.
   */
  thumbnailDataUrl(): string | null;

  /**
   * Serializes the environment to standard, pretty-printed AAS V3 JSON.
   */
  toJSON(): string;

  /**
   * Converts the package environment into an object directly verifiable with `@aas-core-works/aas-core3.0-typescript`.
   */
  toAasCore(): Record<string, any>;

  /**
   * Explicitly frees the WebAssembly linear memory allocations for this package.
   */
  free(): void;

  /**
   * ECMAScript Explicit Resource Management hook.
   * Allows automatic cleanup using `using pkg = await open(bytes);`.
   */
  [Symbol.dispose](): void;
}

/**
 * Pre-initializes the WebAssembly module.
 * Calling this directly is optional; `open()` automatically initializes WASM on first call.
 */
export declare function init(options?: AasxInitOptions): Promise<void>;

/**
 * Opens and parses an .aasx package buffer.
 * Automatically initializes the WebAssembly engine if not already loaded.
 *
 * @param input Raw file bytes (Uint8Array, ArrayBuffer) or a browser Blob / File object
 * @returns A promise resolving to an `AasxPackage` instance
 *
 * @example
 * ```typescript
 * import { open } from 'aasx';
 *
 * const response = await fetch('/passport.aasx');
 * const pkg = await open(await response.arrayBuffer());
 *
 * for (const sm of pkg.submodels) {
 *   console.log(sm.idShort);
 * }
 *
 * pkg.free();
 * ```
 */
export declare function open(input: Uint8Array | ArrayBuffer | Blob): Promise<AasxPackage>;

/**
 * Returns raw bytes of the built-in sample package, a fictional ACME actuator.
 * Useful for instant unit testing, benchmarks, and interactive prototyping.
 */
export declare function getSampleAasx(): Promise<Uint8Array>;

declare const _default: {
  open: typeof open;
  init: typeof init;
  getSampleAasx: typeof getSampleAasx;
  AasxPackage: typeof AasxPackage;
};

export default _default;
