import type { Column, Records, ResourceRecord, ResourcesIndexProps, TextColumn } from './contract.gen';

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

/** The page of `records` with the values that `states` holds for each, by the route key that `routeKey` names. */
export function withLazyStates(records: Records, states: LazyStates | null | undefined, routeKey: string): Records {
    if (!states) return records;
    return { ...records, data: records.data.map((record) => ({ ...record, ...states[String(record[routeKey])] })) };
}

/** The route keys of the `records` whose rows wait for the value of one of the lazy `columns`. */
export function awaitingLazyStates(columns: Column[], records: ResourceRecord[], routeKey: string): string[] {
    const lazy = columns.filter(isLazyColumn) as TextColumn[];
    return records
        .filter((record) => lazy.some((column) => awaitsLazyState(column, record)))
        .map((record) => String(record[routeKey]));
}
