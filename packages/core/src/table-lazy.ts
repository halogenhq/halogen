import { isLazyColumn } from './table-columns';
import type { Column, Records, ResourceRecord, ResourcesIndexProps, TextColumn } from './contract.gen';

// The query-string key whose list names the records whose lazy columns' values a page asks for, as `lazy[]=7`.
export const LAZY = 'lazy';

// By route key and then by column name, as the list's page holds them.
export type LazyStates = NonNullable<ResourcesIndexProps['lazyStates']>;

// A lazy column's row leaves its value out until the page has it.
export function awaitsLazyState(column: Pick<TextColumn, 'name' | 'lazy'>, record: ResourceRecord) {
    return column.lazy === true && !Object.hasOwn(record, column.name);
}

// The record that each route key's values were asked for, which they belong to while the row holds it: a reload that
// brings the row anew, as a refresh or a cell's write does, makes it wait for its values again.
export type LazyStateRows = ReadonlyMap<string, ResourceRecord>;

// With `asked`, only the rows that still hold the record whose values they asked for take them.
export function withLazyStates(
    records: Records,
    states: LazyStates | null | undefined,
    routeKey: string,
    asked?: LazyStateRows,
): Records {
    if (!states) return records;
    return {
        ...records,
        data: records.data.map((record) => {
            const key = String(record[routeKey]);
            return asked && asked.get(key) !== record ? record : { ...record, ...states[key] };
        }),
    };
}

// The records whose route keys `keys` names join `asked` as the answer to a request for their values comes.
export function withAskedLazyStates(
    asked: LazyStateRows,
    records: ResourceRecord[],
    keys: string[],
    routeKey: string,
): LazyStateRows {
    const wanted = new Set(keys);
    const next = new Map(asked);
    for (const record of records) {
        const key = String(record[routeKey]);
        if (wanted.has(key)) next.set(key, record);
    }
    return next;
}

export function awaitingLazyStates(columns: Column[], records: ResourceRecord[], routeKey: string): string[] {
    const lazy = columns.filter(isLazyColumn) as TextColumn[];
    return records
        .filter((record) => lazy.some((column) => awaitsLazyState(column, record)))
        .map((record) => String(record[routeKey]));
}
