// Opens an attached file, and downloads any attached file. Nothing is sent anywhere: the bytes are in the page.

import { fmt } from './html.js';
import { dataTable } from './render/sections.js';
import { toTable } from './table.js';

const LONG = 200000;

export function toBlob(file) {
  const comma = file.dataUrl.indexOf(',');
  const head = file.dataUrl.slice(0, comma);
  const body = file.dataUrl.slice(comma + 1);
  const text = /;base64$/i.test(head) ? atob(body) : decodeURIComponent(body);
  const bytes = /;base64$/i.test(head) ? Uint8Array.from(text, (c) => c.charCodeAt(0)) : new TextEncoder().encode(text);
  // A PDF gets a fixed type. A file that only says it is a PDF must not run as a web page.
  return new Blob([bytes], { type: file.kind === 'pdf' ? 'application/pdf' : file.contentType });
}

export function downloadFile(file) {
  const url = URL.createObjectURL(toBlob(file));
  const link = document.createElement('a');
  link.href = url;
  link.download = file.name || 'file';
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 60000);
}

const el = (tag, props, ...children) => {
  const node = Object.assign(document.createElement(tag), props);
  node.append(...children);
  return node;
};

/** Text is always shown as text. HTML and scripts in a file never run. */
function textBody(file) {
  const node = el('div', { className: 'preview-text' });
  toBlob(file).arrayBuffer().then((bytes) => {
    const head = new Uint8Array(bytes.slice(0, 2));
    const content = new TextDecoder(head[0] === 0xff && head[1] === 0xfe ? 'utf-16le' : head[0] === 0xfe && head[1] === 0xff ? 'utf-16be' : 'utf-8').decode(bytes);
    const table = toTable(file, content);
    if (table) { node.innerHTML = fmt(dataTable(table)); return; }
    let shown = content;
    if (/json/i.test(file.contentType) && content.length < LONG) try { shown = JSON.stringify(JSON.parse(content), null, 2); } catch { /* shown as it is */ }
    node.append(el('pre', { tabIndex: 0, textContent: shown.slice(0, LONG) }));
    if (shown.length > LONG) node.append(el('p', { className: 'preview-note', textContent: 'This is the start of a long file. Download it to see all of it.' }));
  });
  return node;
}

/** Phones show at most the first page of a PDF inside a page, so there the PDF gets its own tab. */
const canEmbedPdf = () => navigator.pdfViewerEnabled !== false && !matchMedia('(pointer: coarse)').matches;

export function openFile(root, file) {
  const url = URL.createObjectURL(toBlob(file));
  const inTab = file.kind === 'pdf' ? el('a', { className: 'file-btn', href: url, target: '_blank', rel: 'noopener', textContent: 'Open in new tab' }) : '';
  const download = el('button', { type: 'button', className: 'file-btn', textContent: 'Download', onclick: () => downloadFile(file) });
  const close = el('button', { type: 'button', className: 'file-btn', textContent: 'Close', onclick: () => dialog.close() });
  const body = file.kind === 'text' ? textBody(file)
    : /^(audio|video)$/.test(file.kind) ? el(file.kind, { src: url, controls: true })
    : file.kind === 'image' ? el('img', { src: url, alt: file.title })
    : canEmbedPdf() ? el('iframe', { src: url, title: file.title })
      : el('p', { className: 'preview-note', textContent: 'This device shows PDFs in their own tab. Use “Open in new tab”.' });
  const dialog = el('dialog', { className: 'preview' },
    el('div', { className: 'preview-bar' }, el('strong', { textContent: file.title }), el('div', { className: 'file-actions' }, inTab, download, close)),
    el('div', { className: 'preview-body' }, body));
  dialog.setAttribute('part', 'preview');
  dialog.setAttribute('aria-label', file.title);
  dialog.addEventListener('click', (event) => { if (event.target === dialog) dialog.close(); });
  dialog.addEventListener('close', () => { dialog.remove(); setTimeout(() => URL.revokeObjectURL(url), 60000); });
  root.append(dialog);
  dialog.showModal();
}
