export const CSS=`
:host {
  display: block;
  font-family: var(--aasx-font, -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif);
  color: var(--aasx-fg, #0f172a);
  background: var(--aasx-bg, #ffffff);
  border: 1px solid var(--aasx-border, #e2e8f0);
  border-radius: var(--aasx-radius, 12px);
  overflow: hidden;
  box-sizing: border-box;
  line-height: 1.5;
}

:host([theme="dark"]) {
  color: var(--aasx-fg, #f8fafc);
  background: var(--aasx-bg, #0b1120);
  border-color: var(--aasx-border, #1e293b);
}

@media (prefers-color-scheme: dark) {
  :host(:not([theme="light"])) {
    color: var(--aasx-fg, #f8fafc);
    background: var(--aasx-bg, #0b1120);
    border-color: var(--aasx-border, #1e293b);
  }
}

*, *::before, *::after {
  box-sizing: inherit;
}

.root {
  display: flex;
  flex-direction: column;
  width: 100%;
}

/* Header & Identification Hero */
.hero {
  display: flex;
  align-items: center;
  gap: 1.25rem;
  padding: 1.25rem;
  background: var(--aasx-hero-bg, rgba(2, 132, 199, 0.05));
  border-bottom: 1px solid var(--aasx-border, #e2e8f0);
}

.hero-thumb {
  width: 64px;
  height: 64px;
  border-radius: 8px;
  object-fit: contain;
  background: #ffffff;
  border: 1px solid var(--aasx-border, #cbd5e1);
  padding: 4px;
  flex-shrink: 0;
}

.hero-thumb-placeholder {
  width: 64px;
  height: 64px;
  border-radius: 8px;
  background: var(--aasx-accent, #0369a1);
  color: #ffffff;
  display: flex;
  align-items: center;
  justify-content: center;
  font-weight: 700;
  font-size: 1.5rem;
  flex-shrink: 0;
}

.hero-meta {
  flex: 1;
  min-width: 0;
}

.hero-title {
  margin: 0;
  font-size: 1.25rem;
  font-weight: 700;
  line-height: 1.3;
  color: var(--aasx-fg, inherit);
  overflow-wrap: anywhere;
}

.hero-subtitle {
  margin: 0.25rem 0 0.5rem;
  font-size: 0.875rem;
  color: var(--aasx-muted, #64748b);
}

.hero-badges {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
  align-items: center;
}

.badge {
  display: inline-flex;
  align-items: center;
  padding: 0.2rem 0.5rem;
  font-size: 0.75rem;
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-weight: 600;
  border-radius: 4px;
  background: var(--aasx-badge-bg, rgba(2, 132, 199, 0.1));
  color: var(--aasx-accent, #0369a1);
  border: 1px solid rgba(2, 132, 199, 0.2);
  max-width: 100%;
  overflow-wrap: anywhere;
}

.badge-neutral {
  background: rgba(100, 116, 139, 0.1);
  color: var(--aasx-muted, #64748b);
  border-color: rgba(100, 116, 139, 0.2);
}

/* Sections */
.section {
  padding: 1.25rem;
  border-bottom: 1px solid var(--aasx-border, #e2e8f0);
}

.section:last-child {
  border-bottom: none;
}

.section-title {
  margin: 0 0 1rem;
  font-size: 0.875rem;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.05em;
  color: var(--aasx-accent, #0369a1);
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

/* Key-Value Grid */
.kv-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(220px, 1fr));
  gap: 0.875rem;
}

.kv-item {
  padding: 0.75rem;
  background: var(--aasx-card-bg, rgba(148, 163, 184, 0.06));
  border: 1px solid var(--aasx-card-border, rgba(148, 163, 184, 0.15));
  border-radius: 6px;
}

.kv-label {
  font-size: 0.75rem;
  color: var(--aasx-muted, #64748b);
  margin-bottom: 0.25rem;
}

.kv-value {
  font-size: 0.9375rem;
  font-weight: 600;
  color: var(--aasx-fg, inherit);
  word-break: break-word;
}

/* Markings (CE, UKCA) */
.markings-row {
  display: flex;
  gap: 0.75rem;
  align-items: center;
  margin-top: 1rem;
}

.marking-img {
  height: 28px;
  object-fit: contain;
}

/* Documents List */
.doc-list {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.doc-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0.625rem 0.875rem;
  background: var(--aasx-card-bg, rgba(148, 163, 184, 0.06));
  border: 1px solid var(--aasx-card-border, rgba(148, 163, 184, 0.15));
  border-radius: 6px;
}

.doc-link {
  font-size: 0.875rem;
  font-weight: 600;
  color: var(--aasx-accent, #0369a1);
  text-decoration: none;
  cursor: pointer;
}

.doc-link:hover {
  text-decoration: underline;
}

.doc-meta {
  font-size: 0.75rem;
  color: var(--aasx-muted, #64748b);
  font-family: ui-monospace, monospace;
}

/* Hierarchy Tree */
.tree-container {
  font-size: 0.875rem;
}

.tree-node {
  margin: 0.25rem 0;
  cursor: pointer;
}

details > summary {
  padding: 0.35rem 0.5rem;
  border-radius: 4px;
  cursor: pointer;
  user-select: none;
}

details > summary:hover {
  background: rgba(148, 163, 184, 0.1);
}

details > ul {
  list-style: none;
  padding-left: 1.25rem;
  margin: 0.25rem 0;
  border-left: 1px dashed var(--aasx-border, #cbd5e1);
}

.tree-leaf {
  padding: 0.25rem 0.5rem;
  border-radius: 4px;
  display: flex;
  justify-content: space-between;
}

.tree-leaf:hover {
  background: rgba(148, 163, 184, 0.1);
}

.empty-state {
  padding: 3rem 1.5rem;
  text-align: center;
  color: var(--aasx-muted, #64748b);
  font-size: 0.875rem;
}

/* Attached files */
.doc-item {
  gap: 0.75rem;
  flex-wrap: wrap;
}

.doc-text {
  flex: 1 1 12rem;
  min-width: 0;
  overflow-wrap: anywhere;
}

.doc-title {
  font-size: 0.875rem;
  font-weight: 600;
}

.file-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
}

.file-btn {
  display: inline-flex;
  align-items: center;
  min-height: 40px;
  padding: 0 0.875rem;
  font-family: inherit;
  font-size: 0.8125rem;
  font-weight: 600;
  color: var(--aasx-accent, #0369a1);
  background: transparent;
  border: 1px solid currentColor;
  border-radius: 6px;
  text-decoration: none;
  cursor: pointer;
}

.file-btn:hover {
  background: rgba(148, 163, 184, 0.15);
}

.file-btn:focus-visible, .image-btn:focus-visible, .tree-file:focus-visible {
  outline: 2px solid var(--aasx-accent, #0369a1);
  outline-offset: 2px;
}

.file-missing {
  font-size: 0.8125rem;
  color: var(--aasx-muted, #64748b);
}

.image-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(140px, 1fr));
  gap: 0.75rem;
}

.image-grid + .doc-list {
  margin-top: 0.75rem;
}

.image-btn {
  display: flex;
  flex-direction: column;
  gap: 0.375rem;
  padding: 0.5rem;
  min-width: 0;
  font: inherit;
  font-size: 0.75rem;
  color: inherit;
  text-align: left;
  background: var(--aasx-card-bg, rgba(148, 163, 184, 0.06));
  border: 1px solid var(--aasx-card-border, rgba(148, 163, 184, 0.3));
  border-radius: 6px;
  cursor: zoom-in;
}

.image-btn img {
  width: 100%;
  height: 100px;
  object-fit: contain;
  background: #ffffff;
  border-radius: 4px;
}

.image-btn span {
  overflow-wrap: anywhere;
}

.tree-leaf {
  gap: 0.75rem;
}

.tree-value {
  min-width: 0;
  text-align: right;
  overflow-wrap: anywhere;
  font-family: ui-monospace, monospace;
  color: var(--aasx-muted, #64748b);
}

.tree-file {
  padding: 0.25rem 0;
  font: inherit;
  color: var(--aasx-accent, #0369a1);
  background: none;
  border: 0;
  text-decoration: underline;
  overflow-wrap: anywhere;
  text-align: right;
  cursor: pointer;
}

.preview {
  width: min(960px, calc(100vw - 24px));
  max-width: none;
  max-height: calc(100vh - 24px);
  padding: 0;
  color: #0f172a;
  background: #ffffff;
  border: 1px solid #cbd5e1;
  border-radius: 10px;
  --aasx-accent: #0369a1;
}

.preview::backdrop {
  background: rgba(2, 6, 23, 0.7);
}

.preview-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem 1rem;
  padding: 0.75rem 1rem;
  border-bottom: 1px solid #e2e8f0;
  overflow-wrap: anywhere;
}

.preview-body img {
  display: block;
  width: 100%;
  max-height: calc(100vh - 140px);
  object-fit: contain;
}

.preview-body iframe {
  display: block;
  width: 100%;
  height: calc(100vh - 140px);
  border: 0;
}

.preview-note {
  margin: 0;
  padding: 2rem 1rem;
  text-align: center;
}

/* Time series and tables */
.segment + .segment {
  margin-top: 1.25rem;
}

.chart-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(220px, 100%), 1fr));
  gap: 0.75rem;
  margin: 0.75rem 0;
}

.chart {
  margin: 0;
  padding: 0.625rem 0.75rem;
  border: 1px solid var(--aasx-card-border, rgba(148, 163, 184, 0.3));
  border-radius: 6px;
}

.chart figcaption {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  gap: 0 0.5rem;
  font-size: 0.8125rem;
  font-weight: 600;
  overflow-wrap: anywhere;
}

.chart figcaption span {
  font-weight: 400;
  color: var(--aasx-muted, #64748b);
}

.chart svg {
  display: block;
  width: 100%;
  height: 64px;
  margin-top: 0.375rem;
}

.chart polyline {
  fill: none;
  stroke: var(--aasx-accent, #0369a1);
  stroke-width: 1.5;
}

.table-scroll {
  max-height: 320px;
  margin: 0.5rem 0;
  overflow: auto;
  border: 1px solid var(--aasx-card-border, rgba(148, 163, 184, 0.3));
  border-radius: 6px;
}

table {
  width: 100%;
  border-collapse: collapse;
  font-size: 0.8125rem;
  font-variant-numeric: tabular-nums;
}

th, td {
  padding: 0.5rem 0.75rem;
  text-align: left;
  border-bottom: 1px solid var(--aasx-card-border, rgba(148, 163, 184, 0.2));
}

td:first-child {
  white-space: nowrap;
}

th {
  position: sticky;
  top: 0;
  white-space: nowrap;
  background: var(--aasx-bg, #ffffff);
}

.linked {
  font-size: 0.8125rem;
  overflow-wrap: anywhere;
}

.parts {
  margin-top: 0.75rem;
  font-size: 0.875rem;
}

.preview-text {
  padding: 0.75rem 1rem;
  --aasx-bg: #ffffff;
  --aasx-muted: #64748b;
}

.preview-text .table-scroll {
  max-height: calc(100vh - 260px);
}

.preview-text pre {
  margin: 0;
  max-height: calc(100vh - 180px);
  overflow: auto;
  font: 0.8125rem/1.5 ui-monospace, SFMono-Regular, Menlo, monospace;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
}

.preview-body video, .preview-body audio {
  display: block;
  width: 100%;
  max-height: calc(100vh - 140px);
}
`;
