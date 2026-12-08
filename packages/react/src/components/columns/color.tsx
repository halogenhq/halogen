import type { JsonValue } from '@halogenhq/core';

/** The entry of `entries`, such as a column's `colors`, that is keyed by the record's `value`. */
export function forValue<T extends { value: JsonValue }>(entries: T[] | undefined, value: unknown): T | undefined {
    const key = JSON.stringify(value);
    return entries?.find((entry) => JSON.stringify(entry.value) === key);
}
