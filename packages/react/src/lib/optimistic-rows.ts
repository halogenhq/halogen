import { withRecordsPatch, type Records } from '@halogenhq/core';
import type { OptimisticCallback } from '@inertiajs/core';

/**
 * What a page shows at once as an optimistic action runs on the records whose route key `patched` takes: their rows in
 * the table that lists them, with `patch` over their values. That is the page's `records` on a list, or the records of
 * the embedded table in `tableProp`, such as a relation manager's, and nothing on a page that lists no records, such as
 * a record's View page.
 */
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
