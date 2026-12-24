import { cellState, isBuiltinColumn, type Column, type ResourceRecord, type TextColumn } from '@halogenhq/core';
import { awaitsLazyState, isEditableColumn, recordLinkColumn } from '@halogenhq/core/table';
import { isBlank } from '@/components/columns/placeholder';

export type ImageColumn = Extract<Column, { component: 'ImageColumn' }>;

// A value without text has no baseline but its bottom edge, which would lift it over its label, so it centres on it.
export const WITHOUT_TEXT = new Set<Column['component']>([
    'IconColumn',
    'ImageColumn',
    'ToggleColumn',
    'CheckboxColumn',
]);

export const isControl = ({ component }: Column) => component === 'SelectColumn' || component === 'TextInputColumn';

// A date without its end reads as another one, so it wraps.
export const isDate = (column: Column) => column.component === 'TextColumn' && !!(column as TextColumn).format;

export function hasSwatch(column: Column, record: ResourceRecord) {
    return column.component === 'SelectColumn' && !!cellState(record, column.name)?.color;
}

export function showsMark(column: Column, record: ResourceRecord) {
    return hasSwatch(column, record) || (column.component === 'TextColumn' && !!(column as TextColumn).avatar);
}

// An image that titles its card, as its only column does, holds the card's link and shows there alone.
export function cardImage(columns: Column[], linkColumn: string | undefined) {
    const image = columns.find(
        (column): column is ImageColumn => column.card === 'image' && column.component === 'ImageColumn',
    );
    const titles = image?.name === linkColumn && !columns.some((column) => column.card === 'title');
    return titles ? undefined : image;
}

// A column without a place stays off the card, but for the one that titles it and the one that holds the link.
export function placesOf(
    columns: Column[],
    linkColumn: string | undefined,
    linkColumns: string[],
    record: ResourceRecord,
) {
    const recordLink = recordLinkColumn(linkColumns, record);
    const title = columns.find((column) => column.card === 'title') ?? columns.find(({ name }) => name === linkColumn);
    // A card's only column titles it, and takes no second place beside or under itself.
    const badge = columns.find((column) => column !== title && column.card === 'badge' && hasValue(column, record));
    const description = columns.find((column) => column !== title && column.card === 'description');
    const meta = columns.filter(
        (column) =>
            column !== title &&
            (column.name === recordLink
                ? !column.card || column.card === 'meta'
                : column.card === 'meta' && hasValue(column, record)),
    );
    return { title, badge, description, meta };
}

// The one on the card's first line.
export function firstColumn(...card: Parameters<typeof placesOf>) {
    const { title, badge, description, meta } = placesOf(...card);
    return title ?? description ?? badge ?? meta[0];
}

// A card names what its record holds, so a blank value stays off it unless its column stands something in for the blank.
function hasValue(column: Column, record: ResourceRecord) {
    const { placeholder, default: value, defaultUrl } = column as Partial<Record<string, unknown>>;
    return (
        !isBuiltinColumn(column) ||
        isEditableColumn(column) ||
        awaitsLazyState(column, record) ||
        ![record[column.name], placeholder, value, defaultUrl].every(isBlank)
    );
}
