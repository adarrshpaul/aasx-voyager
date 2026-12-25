# Third-Party Software Notices and Information

This project incorporates third-party open-source components, reference models, and specifications under various licenses. This document acknowledges the respective authors, licenses, and trademarks.

---

## 1. Eclipse ESMF / SAMM Benchmark Model (`crate/src/samm.rs`)

- **Component**: Eclipse Semantic Modeling Framework (ESMF) / SAMM Movement Example Aspect Model (`Movement.ttl`)
- **Copyright**: (c) Eclipse Foundation contributors
- **License**: Mozilla Public License 2.0 (<https://www.mozilla.org/MPL/2.0/>), the license of the ESMF repositories. The example text in `samm.rs` is based on that model and changed. MPL-2.0 applies to that text, and the project's own license applies to the rest
- **Source**: Eclipse ESMF Examples (`urn:samm:org.eclipse.examples:1.0.0#Movement`)
- **Scope**: Built in as a sample for validating SAMM Turtle (`.ttl`) to AAS V3.0 XML conversion.

---

## 2. Normative Standards & Metamodel Specifications

- **Asset Administration Shell (AAS) Part 1 & Part 2**:
  - **Publisher**: Industrial Digital Twin Association (IDTA) / Plattform Industrie 4.0
  - **License**: Creative Commons Attribution 4.0 International (CC-BY-4.0)
  - **Scope**: Metamodel specifications (IDTA-01001, IDTA-01002, IDTA-01005) independently implemented in pure Rust.

- **IEC 63278-1 / IEC 61360 / IEC 61406**:
  - **Publisher**: International Electrotechnical Commission (IEC)
  - **Notice**: IEC standards are referenced purely for normative numbering and semantic data structure compatibility.

- **Open Packaging Conventions (OPC)**:
  - **Standard**: ECMA-376 Part 2 / ISO/IEC 29500-2
  - **Patent Policy**: Microsoft Open Specification Promise (OSP)

- **Semantic Identifiers (eCl@ss / ECLASS)**:
  - **Notice**: "eCl@ss" and "ECLASS" are registered trademarks of ECLASS e.V.
  - **Scope**: International Registration Data Identifiers (IRDIs) such as `0173-1#02-AAO677#002` are referenced strictly as functional identifier strings per IDTA Submodel Templates (IDTA 02006). No proprietary dictionary definitions or copyrighted preferred names are redistributed.

---

## 3. Non-Affiliation Disclaimer

This project is an independent open-source implementation. It is **not affiliated with, endorsed by, or sponsored by**:
- Industrial Digital Twin Association (IDTA)
- Eclipse Foundation (Eclipse BaSyx, Eclipse AAS Package Explorer, Eclipse ESMF)
- ECLASS e.V.
- Festo SE & Co. KG
- Siemens AG

All company names, trademarks, and service marks are used strictly for normative specification identification, interoperability, and compatibility reference.
