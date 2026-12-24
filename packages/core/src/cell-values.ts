import type { Column, ResourceRecord } from './contract.gen';
import { sameJson } from './json';
import { cellState } from './record';
import { isBlankText } from './whitespace';

export function isBlank(value: unknown) {
    return (
        value === null ||
        value === undefined ||
        (typeof value === 'string' && isBlankText(value)) ||
        (Array.isArray(value) && value.length === 0)
    );
}

// Such as a column's `colors`, keyed by the record's value.
export function forValue<T extends { value: unknown }>(entries: T[] | undefined, value: unknown): T | undefined {
    return entries?.find((entry) => sameJson(entry.value, value));
}

// The muted line under a cell's value: the server's own for the record, or another of its fields.
export function cellDescription(column: Column, record: ResourceRecord) {
    const field = 'description' in column && typeof column.description === 'string' ? column.description : undefined;
    const description = cellState(record, column.name)?.description ?? (field && record[field]);
    return isBlank(description) ? undefined : valueText(description);
}

export function valueText(value: unknown) {
    return typeof value === 'object' ? JSON.stringify(value) : String(value);
}
