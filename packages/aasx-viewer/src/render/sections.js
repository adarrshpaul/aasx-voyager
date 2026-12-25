import { html, raw, safeUrl } from '../html.js';
import { toCharts } from '../table.js';

export function identification(vm) {
  const shell = vm.shell || {};
  const specificIds = shell.specificAssetIds || {};
  const specificIdKeys = Object.keys(specificIds);

  return html`
    <div class="hero" part="hero">
      ${shell.thumbnailUrl
        ? html`<img class="hero-thumb" src="${safeUrl(shell.thumbnailUrl)}" alt="${shell.displayName || 'Asset'}" />`
        : html`<div class="hero-thumb-placeholder">AAS</div>`}
      <div class="hero-meta">
        <h2 class="hero-title" part="hero-title">${shell.displayName || shell.idShort || 'Asset Administration Shell'}</h2>
        <div class="hero-subtitle">${shell.description || shell.id || ''}</div>
        <div class="hero-badges">
          <span class="badge" part="badge">Kind: ${shell.assetKind || 'Instance'}</span>
          ${shell.globalAssetId ? html`<span class="badge badge-neutral" part="badge">Asset ID: ${shell.globalAssetId}</span>` : ''}
          ${specificIdKeys.map(k => html`<span class="badge badge-neutral" part="badge">${k}: ${specificIds[k]}</span>`)}
        </div>
      </div>
    </div>
  `;
}

export function nameplate(vm) {
  const np = vm.nameplate;
  if (!np) return '';

  const rows = [
    ['Manufacturer', np.manufacturerName],
    ['Product Designation', np.productDesignation],
    ['Serial Number', np.serialNumber],
    ['Year of Construction', np.yearOfConstruction],
    ['Order Code', np.orderCode]
  ].filter(([, v]) => v != null && v !== '');

  const markings = np.markings || [];

  return html`
    <div class="section" part="section">
      <div class="section-title" part="section-title">
        <span>🏷️ Digital Nameplate (IDTA 02006)</span>
      </div>
      <div class="kv-grid">
        ${rows.map(([k, v]) => html`
          <div class="kv-item">
            <div class="kv-label">${k}</div>
            <div class="kv-value" data-select="${k}">${v}</div>
          </div>
        `)}
      </div>
      ${markings.length ? html`
        <div class="markings-row">
          ${markings.map(m => html`
            <img class="marking-img" src="${safeUrl(m.fileUrl)}" alt="${m.name}" title="${m.name} Conformity" />
          `)}
        </div>
      ` : ''}
    </div>
  `;
}

export function technicalData(vm) {
  const td = vm.technicalData;
  // Entities and operations have no value of their own. They stay visible in the hierarchy.
  const hasValue = p => p.value != null && p.value !== '';
  const sections = ((td && td.sections) || [])
    .map(s => ({ title: s.title, properties: (s.properties || []).filter(hasValue) }))
    .filter(s => s.properties.length);
  if (!sections.length) return '';

  return html`
    <div class="section" part="section">
      <div class="section-title" part="section-title">
        <span>⚙️ Technical Data (IDTA 02003)</span>
      </div>
      ${sections.map(s => html`
        <div style="margin-bottom: 1rem;">
          <h4 style="margin: 0.5rem 0; font-size: 0.8125rem; color: var(--aasx-muted, #64748b); text-transform: uppercase;">${s.title}</h4>
          <div class="kv-grid">
            ${s.properties.map(p => html`
              <div class="kv-item">
                <div class="kv-label">${p.label || p.key}</div>
                <div class="kv-value" data-select="${p.key}">${p.formatted || `${p.value} ${p.unit || ''}`.trim()}</div>
              </div>
            `)}
          </div>
        </div>
      `)}
    </div>
  `;
}

const TYPE_NAMES = { pdf: 'PDF', image: 'Image', audio: 'Audio', video: 'Video' };
const ROWS = 200;
const size = (dataUrl) => {
  const bytes = Math.round(((dataUrl || '').length - (dataUrl || '').indexOf(',') - 1) * 0.75);
  return bytes > 1048576 ? `${(bytes / 1048576).toFixed(1)} MB` : `${Math.max(1, Math.round(bytes / 1024))} KB`;
};
const details = (f) => [f.name === f.title ? '' : f.name, TYPE_NAMES[f.kind] || f.contentType, f.dataUrl ? size(f.dataUrl) : ''].filter(Boolean).join(' · ');

/** Open and Download for one file. `index` is its place in vm.files. */
function fileActions(f, index) {
  if (f.status === 'external') return html`<a class="file-btn" href="${safeUrl(f.url)}" target="_blank" rel="noopener noreferrer">Open website</a>`;
  if (f.status === 'missing') return html`<span class="file-missing">Not in this package</span>`;
  if (f.status === 'damaged') return html`<span class="file-missing">This file is damaged</span>`;
  return html`
    ${f.kind === 'other' ? '' : html`<button type="button" class="file-btn" data-open="${index}" aria-label="Open ${f.title}">Open</button>`}
    <button type="button" class="file-btn" data-download="${index}" aria-label="Download ${f.title}">Download</button>`;
}

const fileRow = (f, index) => html`
  <div class="doc-item" part="file">
    <div class="doc-text">
      <div class="doc-title">${f.title}</div>
      <div class="doc-meta">${details(f)}</div>
    </div>
    <div class="file-actions">${fileActions(f, index)}</div>
  </div>`;

/** Rows for a view model made by hand or by aasx-viewmodel 0.3.1, which has no `files`. */
const linkRow = (d) => html`
  <div class="doc-item">
    <div class="doc-text">
      ${d.dataUrl
        ? html`<a class="doc-link" href="${safeUrl(d.dataUrl)}" download="${d.fileName || d.title || 'document'}" data-select="${d.id || d.title}">${d.title || d.fileName}</a>`
        : html`<div class="doc-title">${d.title || d.fileName}</div>`}
      <div class="doc-meta">${d.fileName || ''} ${d.contentType ? `(${d.contentType})` : ''}</div>
    </div>
  </div>`;

const documentIndexes = (vm) => ((vm.documentation && vm.documentation.documents) || [])
  .map(d => (vm.files || []).findIndex(f => f.path && f.path === d.path)).filter(i => i >= 0);

/** Charts for the numbers and a table for all values. A long table shows its first rows only. */
export function dataTable(table) {
  const charts = toCharts(table);
  return html`
    ${charts.length ? html`<div class="chart-grid">${charts.map(c => html`
      <figure class="chart">
        <figcaption>${c.name} <span>${c.low} to ${c.high}</span></figcaption>
        <svg viewBox="0 0 300 60" preserveAspectRatio="none" role="img" aria-label="${`${c.name}: lowest ${c.low}, highest ${c.high}, last ${c.last}`}"><polyline points="${c.points}" vector-effect="non-scaling-stroke"></polyline></svg>
      </figure>`)}</div>` : ''}
    <div class="table-scroll" tabindex="0" role="region" aria-label="Records">
      <table>
        <thead><tr>${table.columns.map(c => html`<th scope="col">${c}</th>`)}</tr></thead>
        <tbody>${table.rows.slice(0, ROWS).map(r => html`<tr>${table.columns.map((_, i) => html`<td>${r[i] ?? ''}</td>`)}</tr>`)}</tbody>
      </table>
    </div>
    ${table.rows.length > ROWS ? html`<p class="doc-meta">First ${ROWS} of ${table.rows.length} records.</p>` : ''}`;
}

function segment(vm, s) {
  const facts = [s.recordCount ? `${s.recordCount} records` : '', [s.startTime, s.endTime].filter(Boolean).join(' to '), s.state].filter(Boolean).join(' · ');
  const file = s.kind === 'external' && s.file != null ? (vm.files || [])[s.file] : null;
  return html`
    <div class="segment">
      <div class="doc-title">${s.name}</div>
      ${s.description ? html`<div class="doc-meta">${s.description}</div>` : ''}
      ${facts ? html`<div class="doc-meta">${facts}</div>` : ''}
      ${s.kind === 'internal' ? (s.rows.length ? dataTable(s) : html`<p class="doc-meta">No records.</p>`) : ''}
      ${s.kind === 'external' ? (file ? fileRow(file, s.file) : html`<p class="doc-meta">The file is not given.</p>`) : ''}
      ${s.kind === 'linked' ? html`<div class="linked">
        <div class="doc-meta">The records are in an outside database. This viewer does not connect to it.</div>
        ${s.endpoint ? html`<div>Endpoint <code>${s.endpoint}</code></div>` : ''}
        ${s.query ? html`<div>Query <code>${s.query}</code></div>` : ''}
      </div>` : ''}
    </div>`;
}

/** Time series and event history, for example alarms (IDTA 02008). */
export function timeseries(vm) {
  const series = (vm.timeSeries || []).filter(t => t.segments.length);
  return series.length ? series.map(t => html`
    <div class="section" part="section">
      <div class="section-title" part="section-title"><span>📈 ${t.name} (IDTA 02008)</span></div>
      ${t.description ? html`<p class="doc-meta">${t.description}</p>` : ''}
      ${t.segments.map(s => segment(vm, s))}
    </div>`) : '';
}

export function documentation(vm) {
  const documents = (vm.documentation && vm.documentation.documents) || [];
  if (!documents.length) return '';
  const files = vm.files || [];
  return html`
    <div class="section" part="section">
      <div class="section-title" part="section-title">
        <span>📄 Handover Documentation (IDTA 02004 / VDI 2770)</span>
      </div>
      <div class="doc-list">
        ${files.length ? documentIndexes(vm).map(i => fileRow(files[i], i)) : documents.map(linkRow)}
      </div>
    </div>
  `;
}

/** Images and files that are not in the documentation section. */
export function files(vm, documentationShown) {
  const listed = new Set(documentationShown ? documentIndexes(vm) : []);
  const parts = (vm.files || []).map((f, i) => [f, i]).filter(([f]) => f.role === 'package');
  const rest = (vm.files || []).map((f, i) => [f, i]).filter(([f, i]) => !listed.has(i) && f.role !== 'package');
  if (!rest.length && !parts.length) return '';
  const images = rest.filter(([f]) => f.kind === 'image' && f.dataUrl);
  const others = rest.filter(([f]) => !(f.kind === 'image' && f.dataUrl));
  return html`
    <div class="section" part="section">
      <div class="section-title" part="section-title">
        <span>📎 Images and attached files</span>
      </div>
      ${images.length ? html`<div class="image-grid">${images.map(([f, i]) => html`
        <button type="button" class="image-btn" part="image" data-open="${i}" aria-label="Open image ${f.title}">
          <img src="${safeUrl(f.dataUrl)}" alt="" loading="lazy" />
          <span>${f.name}</span>
        </button>`)}</div>` : ''}
      ${others.length ? html`<div class="doc-list">${others.map(([f, i]) => fileRow(f, i))}</div>` : ''}
      ${parts.length ? html`<details class="parts"><summary>Files that describe the package (${parts.length})</summary><div class="doc-list">${parts.map(([f, i]) => fileRow(f, i))}</div></details>` : ''}
    </div>
  `;
}

function renderTreeNode(n, openSet, vm, parent = '') {
  const key = `${parent}/${n.id}`;
  if (n.children && n.children.length) {
    const isOpen = openSet.has(key);
    return html`
      <li class="tree-node">
        <details data-id="${key}" ${isOpen ? raw('open') : ''}>
          <summary data-select="${n.id}">
            <strong>${n.label || n.id}</strong> <small style="color: var(--aasx-muted, #64748b);">(${n.type})</small>
          </summary>
          <ul>
            ${n.children.slice(0, ROWS).map(c => renderTreeNode(c, openSet, vm, key))}
            ${n.children.length > ROWS ? html`<li class="tree-leaf">and ${n.children.length - ROWS} more</li>` : ''}
          </ul>
        </details>
      </li>
    `;
  }
  const file = n.file == null ? null : (vm.files || [])[n.file];
  const value = file && file.dataUrl
    ? html`<button type="button" class="tree-file" ${raw(file.kind === 'other' ? 'data-download' : 'data-open')}="${n.file}" aria-label="${file.kind === 'other' ? 'Download' : 'Open'} ${file.name}">${file.name}</button>`
    : file && file.status === 'missing' ? `${file.name} (not in this package)` : file && file.status === 'damaged' ? `${file.name} (damaged)` : n.value || (/^(Operation|Capability)$/.test(n.type) ? n.type : '');
  return html`
    <li class="tree-leaf" data-select="${n.id}">
      <span>${n.label || n.id}</span>
      <span class="tree-value">${value}</span>
    </li>
  `;
}

export function hierarchy(vm, openSet) {
  const tree = vm.tree;
  if (!tree || !tree.length) return '';

  return html`
    <div class="section" part="section">
      <div class="section-title" part="section-title">
        <span>🌳 Submodel & Asset Hierarchy</span>
      </div>
      <div class="tree-container">
        <ul style="list-style: none; padding: 0; margin: 0;">
          ${tree.map(n => renderTreeNode(n, openSet, vm))}
        </ul>
      </div>
    </div>
  `;
}

export function passport(vm) {
  const cf = vm.carbonFootprint;
  if (!cf) return '';

  // Render only fields actually present in the data. This viewer does not perform
  // conformity validation, so it must never say that the data is "validated".
  const rows = [
    ['Submodel ID', cf.submodelId],
    ['Calculation Method', cf.calculationMethod],
    ['Carbon Footprint (CO2e)', cf.totalCo2e != null ? `${cf.totalCo2e} ${cf.unit || ''}`.trim() + (cf.valueCount > 1 ? ` (first of ${cf.valueCount} values in this file)` : '') : null]
  ].filter(([, v]) => v != null && v !== '');

  return html`
    <div class="section" part="section">
      <div class="section-title" part="section-title">
        <span>🌱 Carbon Footprint (IDTA 02023)</span>
      </div>
      <div class="kv-grid">
        ${rows.map(([k, v]) => html`
          <div class="kv-item">
            <div class="kv-label">${k}</div>
            <div class="kv-value" style="font-size: 0.8125rem;">${v}</div>
          </div>
        `)}
      </div>
      <div class="dpp-note" style="font-size: 0.72rem; color: var(--aasx-muted, #64748b); margin-top: 0.5rem;">
        This viewer shows the submodel as supplied. It does not certify or validate conformity.
      </div>
    </div>
  `;
}
