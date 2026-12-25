/** Markup that is already safe. Everything else that goes into html`...` is escaped. */
export class Raw {
  constructor(value) {
    this.v = value;
  }
}
export const raw = (value) => new Raw(value);

const ENTITIES = { "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" };

export function fmt(value) {
  if (value instanceof Raw) return value.v;
  if (Array.isArray(value)) return value.map(fmt).join("");
  if (value == null || value === false) return "";
  return String(value).replace(/[&<>"']/g, (char) => ENTITIES[char]);
}

export function html(strings, ...values) {
  const text = strings.reduce((out, part, i) => out + part + (i < values.length ? fmt(values[i]) : ""), "");
  return raw(text);
}

/** Returns the URL if its scheme is http, https, blob or data. Returns "" for all others, such as javascript:. */
export function safeUrl(url) {
  if (!url) return "";
  try {
    const parsed = new URL(url, typeof location !== "undefined" ? location.href : "http://localhost");
    return /^(https?:|blob:|data:)/i.test(parsed.protocol) ? url : "";
  } catch {
    return "";
  }
}
