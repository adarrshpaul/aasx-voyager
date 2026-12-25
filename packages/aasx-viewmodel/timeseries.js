// Time series and event history, as in the IDTA 02008 "Time Series Data" submodel: machine values, alarms, energy data.
import { childElements, nameOf } from './attachments.js';

const semantic = (el) => (((el.semanticId && el.semanticId.keys) || [])[0] || {}).value || '';
const TEMPLATE = /admin-shell\.io\/idta\/TimeSeries\//i;
const is = (el, name) => new RegExp(`/${name}/\\d`, 'i').test(TEMPLATE.test(semantic(el)) ? semantic(el) : '') || new RegExp(`^${name}(_*\\d+_*)?$`, 'i').test(el.idShort || '');

export const isTimeSeries = (submodel) => TEMPLATE.test(semantic(submodel)) || /^TimeSeries/i.test(submodel.idShort || '');

/**
 * One segment holds its records ("internal"), names a file ("external": `file` is an index in the file list), or names a
 * database ("linked": `endpoint` and `query`). The library never contacts the endpoint.
 */
function segmentOf(el, index, path, files, valueOf) {
  const children = childElements(el);
  const child = (name) => children.find((c) => is(c, name));
  const value = (name) => { const found = child(name); return found ? valueOf(found).trim() : ''; };
  const segment = { name: value('Name') || nameOf(el, index), description: value('Description'), state: value('State'), startTime: value('StartTime'), endTime: value('EndTime'), recordCount: Number(value('RecordCount')) || 0 };
  const records = child('Records');
  if (records) {
    const columns = [];
    const rows = childElements(records).map((record) => {
      const row = [];
      childElements(record).forEach((cell, i) => {
        const name = nameOf(cell, i);
        if (!columns.includes(name)) columns.push(name);
        row[columns.indexOf(name)] = valueOf(cell);
      });
      return row;
    });
    for (const row of rows) for (let i = 0; i < columns.length; i++) row[i] ??= '';
    return { kind: 'internal', ...segment, recordCount: rows.length, columns, rows };
  }
  if (child('Endpoint') || child('Query')) return { kind: 'linked', ...segment, endpoint: value('Endpoint'), query: value('Query') };
  const file = files.findIndex((f) => f.usedBy.some((u) => u.startsWith(`${path}/`)));
  return { kind: 'external', ...segment, file: file < 0 ? null : file };
}

export function timeSeriesOf(submodel, files, valueOf) {
  const top = childElements(submodel);
  const metadata = top.find((e) => is(e, 'Metadata'));
  const about = (name) => { const found = metadata && childElements(metadata).find((e) => is(e, name)); return found ? valueOf(found) : ''; };
  const segments = top.find((e) => is(e, 'Segments'));
  const path = `${submodel.idShort || 'Submodel'}/${segments ? nameOf(segments, 0) : ''}`;
  return { submodelId: submodel.id, name: about('Name') || submodel.idShort || 'Time series', description: about('Description'),
    segments: segments ? childElements(segments).map((el, i) => segmentOf(el, i, `${path}/${nameOf(el, i)}`, files, valueOf)) : [] };
}
