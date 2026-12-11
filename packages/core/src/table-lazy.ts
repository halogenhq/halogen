import type { Column, Records, ResourceRecord, ResourcesIndexProps, TextColumn } from './contract.gen';

/** The query-string key whose list names the records whose lazy columns' values a page asks for, as `lazy[]=7`. */
export const LAZY = 'lazy';

/** The values of a list's lazy columns, by route key and then by column name, as its page holds them. */
export type LazyStates = NonNullable<ResourcesIndexProps['lazyStates']>;

/** Whether `column` is a lazy `TextColumn`, whose values the list's page asks for once its table shows. */
export function isLazyColumn(column: Column) {
    return column.component === 'TextColumn' && (column as TextColumn).lazy === true;
}

/** Whether the cell of `column` waits for `record`'s value, which the row of a lazy column leaves out until then. */
export function awaitsLazyState(column: Pick<TextColumn, 'name' | 'lazy'>, record: ResourceRecord) {
    return column.lazy === true && !Object.hasOwn(record, column.name);
}

/**
 * The record that the values of each route key were asked for, which they belong to while the row holds it: a reload
 * that brings the row anew, as a refresh or a cell's write does, makes it wait for its values again.
 */
export type LazyStateRows = ReadonlyMap<string, ResourceRecord>;

/**
 * The page of `records` with the values that `states` holds for each, by the route key that `routeKey` names: with
 * `asked`, only for the rows that still hold the record whose values they asked for.
 */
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

/** `asked` with the `records` whose route keys `keys` names, as the answer to a request for their values comes. */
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

/** The route keys of the `records` whose rows wait for the value of one of the lazy `columns`. */
export function awaitingLazyStates(columns: Column[], records: ResourceRecord[], routeKey: string): string[] {
    const lazy = columns.filter(isLazyColumn) as TextColumn[];
    return records
        .filter((record) => lazy.some((column) => awaitsLazyState(column, record)))
        .map((record) => String(record[routeKey]));
}
