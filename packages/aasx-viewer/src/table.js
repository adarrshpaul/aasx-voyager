// Reads CSV and JSON into rows, and draws numbers over time.

function parseCsv(text) {
  const line = text.slice(0, text.search(/\r?\n|$/));
  const separator = [',', ';', '\t'].sort((a, b) => line.split(b).length - line.split(a).length)[0];
  const rows = [[]];
  let cell = '', quoted = false;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (quoted) { if (c !== '"') cell += c; else if (text[i + 1] === '"') { cell += c; i++; } else quoted = false; }
    else if (c === '"' && !cell) quoted = true;
    else if (c === separator) { rows.at(-1).push(cell); cell = ''; }
    else if (c === '\n') { rows.at(-1).push(cell.replace(/\r$/, '')); cell = ''; rows.push([]); }
    else cell += c;
  }
  rows.at(-1).push(cell);
  return rows.filter((r) => r.length > 1 || r[0].trim());
}

const text = (v) => (v == null ? '' : typeof v === 'object' ? JSON.stringify(v) : String(v));

/** { columns, rows } when the file is a table, or null. */
export function toTable(file, content) {
  if (/csv|tab-separated/i.test(file.contentType) || /\.(csv|tsv)$/i.test(file.name)) {
    const [columns, ...rows] = parseCsv(content);
    return columns && columns.length > 1 && rows.length ? { columns, rows } : null;
  }
  if (!/json/i.test(file.contentType)) return null;
  let data;
  try { data = JSON.parse(content); } catch { return null; }
  if (data && !Array.isArray(data)) data = Object.values(data).find((v) => Array.isArray(v) && v.length && typeof v[0] === 'object');
  if (!Array.isArray(data) || !data.length || !data.every((r) => r && typeof r === 'object')) return null;
  if (data.every(Array.isArray)) return { columns: data[0].map((_, i) => `Column ${i + 1}`), rows: data.map((r) => r.map(text)) };
  const columns = [...new Set(data.flatMap(Object.keys))];
  return { columns, rows: data.map((r) => columns.map((c) => text(r[c]))) };
}

const number = (v) => (String(v).trim() === '' ? NaN : Number(v));
const isTime = (name) => /time|date|zeit|datum|^ts$|^t$/i.test(name);
const short = (n) => String(Number(n.toPrecision(4)));

/** One small chart for each column of numbers, at most six. Returns what the renderer needs. */
export function toCharts({ columns, rows }) {
  if (rows.length < 3) return [];
  const timeColumn = columns.findIndex(isTime);
  const at = (row, i) => { const v = row[timeColumn]; const n = number(v); return Number.isNaN(n) ? Date.parse(v) : n; };
  let xs = timeColumn < 0 ? [] : rows.map(at);
  if (!xs.length || xs.some(Number.isNaN)) xs = rows.map((_, i) => i);
  const x0 = Math.min.apply(null, bounds(xs)), x1 = Math.max.apply(null, bounds(xs));
  return columns.map((name, c) => [name, c]).filter(([name, c]) => c !== timeColumn && !/(^|[^a-z])(id|code|no|nr)$/i.test(name) && !/[a-z](Id|Code|No|Nr)$/.test(name) && rows.every((r) => !Number.isNaN(number(r[c]))))
    .slice(0, 6).map(([name, c]) => {
      const ys = rows.map((r) => number(r[c]));
      const [low, high] = bounds(ys);
      const step = Math.max(1, Math.ceil(ys.length / 600));
      const points = [];
      // Each group keeps its lowest and highest value, so a short peak stays visible.
      for (let i = 0; i < ys.length; i += step) {
        let a = i, b = i;
        for (let k = i; k < Math.min(i + step, ys.length); k++) { if (ys[k] < ys[a]) a = k; if (ys[k] > ys[b]) b = k; }
        for (const k of a === b ? [a] : [Math.min(a, b), Math.max(a, b)]) points.push(`${(((xs[k] - x0) / (x1 - x0 || 1)) * 300).toFixed(1)},${(58 - ((ys[k] - low) / (high - low || 1)) * 56).toFixed(1)}`);
      }
      return { name, low: short(low), high: short(high), last: short(ys.at(-1)), points: points.join(' ') };
    });
}

function bounds(values) {
  let low = Infinity, high = -Infinity;
  for (const v of values) { if (v < low) low = v; if (v > high) high = v; }
  return [low, high];
}
