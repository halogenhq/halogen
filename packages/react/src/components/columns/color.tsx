import type { Color, JsonValue } from '@halogenhq/core';

// Each color's text and subtle tokens (`@halogenhq/core/tokens.css`), which pass 4.5:1 on every surface and on each
// other.
const colors: Record<Color, { text: string; badge: string }> = {
    primary: { text: 'text-primary-text', badge: 'bg-primary-subtle text-primary-text' },
    gray: { text: 'text-gray-text', badge: 'bg-gray-subtle text-gray-text' },
    success: { text: 'text-success-text', badge: 'bg-success-subtle text-success-text' },
    warning: { text: 'text-warning-text', badge: 'bg-warning-subtle text-warning-text' },
    danger: { text: 'text-danger-text', badge: 'bg-danger-subtle text-danger-text' },
    info: { text: 'text-info-text', badge: 'bg-info-subtle text-info-text' },
};

export function textColor(value: Color) {
    return colors[value].text;
}

export function badgeColor(value: Color) {
    return colors[value].badge;
}

/** The entry of `entries`, such as a column's `colors`, that is keyed by the record's `value`. */
export function forValue<T extends { value: JsonValue }>(entries: T[] | undefined, value: unknown): T | undefined {
    const key = JSON.stringify(value);
    return entries?.find((entry) => JSON.stringify(entry.value) === key);
}
