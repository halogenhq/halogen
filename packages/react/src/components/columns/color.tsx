import { colorClass, type Color, type JsonValue } from '@halogenhq/core';

/** A colour's text classes in core's colour map. */
export function textColor(value: Color) {
    return colorClass(value, 'text');
}

/** A colour's subtle tint with its text in core's colour map. */
export function badgeColor(value: Color) {
    return colorClass(value, 'subtle');
}

/** The entry of `entries`, such as a column's `colors`, that is keyed by the record's `value`. */
export function forValue<T extends { value: JsonValue }>(entries: T[] | undefined, value: unknown): T | undefined {
    const key = JSON.stringify(value);
    return entries?.find((entry) => JSON.stringify(entry.value) === key);
}
