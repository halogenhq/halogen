import type { OptimisticCallback } from '@inertiajs/core';
import type { Records, Resource } from './contract.gen';
import { withRecordsPatch } from './writes';

// `patched` takes the route keys of the records that an optimistic action runs on. The rows are the page's `records` on
// a list, or those of the embedded table in `tableProp`, such as a relation manager's, and none on a page that lists no
// records, such as a record's View page. The cell of a column with Markdown or HTML waits for the server, which renders it.
export function optimisticRows(
    { recordRouteKeyName, table }: Pick<Resource, 'recordRouteKeyName'> & Partial<Pick<Resource, 'table'>>,
    patched: (key: string) => boolean,
    patch: Record<string, unknown>,
    tableProp: string | undefined,
): OptimisticCallback {
    const html = table?.columns.filter((column) => 'html' in column && column.html) ?? [];
    const rendered = new Set(html.map(({ name }) => name));
    const shown = Object.fromEntries(Object.entries(patch).filter(([name]) => !rendered.has(name)));
    const rows = (records: Records) => withRecordsPatch(records, recordRouteKeyName, patched, shown);
    if (tableProp === undefined)
        return (props) => (props.records ? { records: rows(props.records as Records) } : undefined);
    return (props) => {
        const table = props[tableProp] as { records: Records } | undefined;
        return table ? { [tableProp]: { ...table, records: rows(table.records) } } : undefined;
    };
}
