import type { OptimisticCallback } from '@inertiajs/core';
import type { Records } from './contract.gen';
import { withRecordsPatch } from './writes';

// `patched` takes the route keys of the records that an optimistic action runs on. The rows are the page's `records` on
// a list, or those of the embedded table in `tableProp`, such as a relation manager's, and none on a page that lists no
// records, such as a record's View page.
export function optimisticRows(
    keyName: string,
    patched: (key: string) => boolean,
    patch: Record<string, unknown>,
    tableProp: string | undefined,
): OptimisticCallback {
    const rows = (records: Records) => withRecordsPatch(records, keyName, patched, patch);
    if (tableProp === undefined)
        return (props) => (props.records ? { records: rows(props.records as Records) } : undefined);
    return (props) => {
        const table = props[tableProp] as { records: Records } | undefined;
        return table ? { [tableProp]: { ...table, records: rows(table.records) } } : undefined;
    };
}
