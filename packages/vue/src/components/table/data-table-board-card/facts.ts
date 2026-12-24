import type { Column } from '@halogenhq/core';
import { forValue } from '@/components/columns/color';
import { WITHOUT_TEXT } from '@/components/table/data-table-cards';

export type PlainColumn = Extract<Column, { component: 'TextColumn' }>;

// What a value says of itself, so that two of a kind on a card need their labels, and `null` for one that says nothing
// alone, such as a bare number.
export function kindOf(column: Column): string | null {
    if (WITHOUT_TEXT.has(column.component)) return null;
    if (column.component !== 'TextColumn') return column.component === 'SelectColumn' ? 'text' : null;
    const { format, numeric, prefix, suffix } = column as PlainColumn;
    if (format) return 'date';
    if (!numeric) return 'text';
    return numeric.currency || prefix || suffix ? 'number' : null;
}

// The label that the card doesn't print, with the value that it may cut.
export function tipOf(column: Column, value: unknown) {
    if (typeof value !== 'string' || ('tooltip' in column && column.tooltip) || column.component !== 'TextColumn')
        return undefined;
    const { labels, nameOf } = column as PlainColumn;
    const shown = forValue(labels, value)?.label ?? (nameOf ? undefined : value);
    return shown === undefined ? undefined : `${column.label}: ${shown}`;
}

// A date whose format the host left to the panel.
export function isPlainDate(column: Column): column is PlainColumn {
    if (column.component !== 'TextColumn') return false;
    const { format, dateStyle, timeStyle, badge, prefix, suffix, list, separator } = column as PlainColumn;
    return (
        (format === 'date' || format === 'dateTime') &&
        !(dateStyle || timeStyle || badge || prefix || suffix || list || separator)
    );
}
