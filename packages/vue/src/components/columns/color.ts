import { sameJson } from '@halogenhq/core';

// Such as a column's `colors`, keyed by the record's value.
export function forValue<T extends { value: unknown }>(entries: T[] | undefined, value: unknown): T | undefined {
    return entries?.find((entry) => sameJson(entry.value, value));
}
