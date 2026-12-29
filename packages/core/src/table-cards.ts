import { cellDescription, forValue, isBlank } from './cell-values';
import { isBuiltinColumn } from './components';
import type { Column, ResourceRecord, TextColumn, ContainerSize } from './contract.gen';
import { cellState } from './record';
import { isEditableColumn } from './table-columns';
import { awaitsLazyState } from './table-lazy';
import { recordLinkColumn } from './table-rows';

export type ImageColumn = Extract<Column, { component: 'ImageColumn' }>;

// A value without text has no baseline but its bottom edge, which would lift it over its label, so it centres on it.
export const WITHOUT_TEXT = new Set<Column['component']>([
    'IconColumn',
    'ImageColumn',
    'ToggleColumn',
    'CheckboxColumn',
]);

export const isControlColumn = ({ component }: Column) =>
    component === 'SelectColumn' || component === 'TextInputColumn';

// A date without its end reads as another one, so it wraps.
export const isDateColumn = (column: Column) => column.component === 'TextColumn' && !!(column as TextColumn).format;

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

// A column without a place stays off the card, but for the one that titles it and the one that holds the link. The
// card's end holds one badge, so the others join the facts.
export function cardPlaces(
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
    const isFact = (column: Column) => column.card === 'meta' || (column.card === 'badge' && column !== badge);
    const meta = columns.filter(
        (column) =>
            column !== title &&
            (column.name === recordLink ? !column.card || isFact(column) : isFact(column) && hasValue(column, record)),
    );
    // The title's own second line.
    const under = title && cellDescription(title, record);
    return { title, badge, description, meta, under };
}

// Without a line between the title and the facts, the row's action under the menu would be too near for a finger, so it
// stands beside it on the title's line.
export function actsOnTitleLine({ under, description }: ReturnType<typeof cardPlaces>) {
    return !under && !description;
}

// The one on the card's first line.
export function firstColumn(...card: Parameters<typeof cardPlaces>) {
    const { title, badge, description, meta } = cardPlaces(...card);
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

export type PlainColumn = Extract<Column, { component: 'TextColumn' }>;

// What a value says of itself, so that two of a kind on a card need their labels, and `null` for one that says nothing
// alone, such as a bare number.
export function factKind(column: Column, record: ResourceRecord): string | null {
    if (WITHOUT_TEXT.has(column.component)) return null;
    if (column.component !== 'TextColumn') return column.component === 'SelectColumn' ? 'text' : null;
    const { format, numeric, prefix, suffix } = column as PlainColumn;
    if (format) return 'date';
    if (!numeric) return 'text';
    return numeric.currency || cellState(record, column.name)?.currency || prefix || suffix ? 'number' : null;
}

// The label that the card doesn't print, with the value that it may cut.
export function factTip(column: Column, value: unknown) {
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

export const SPLIT_FROM: Record<ContainerSize, string> = {
    xs: 'flex-col @xs:flex-row @xs:items-center',
    sm: 'flex-col @sm:flex-row @sm:items-center',
    md: 'flex-col @md:flex-row @md:items-center',
    lg: 'flex-col @lg:flex-row @lg:items-center',
    xl: 'flex-col @xl:flex-row @xl:items-center',
    '2xl': 'flex-col @2xl:flex-row @2xl:items-center',
    '3xl': 'flex-col @3xl:flex-row @3xl:items-center',
    '4xl': 'flex-col @4xl:flex-row @4xl:items-center',
    '5xl': 'flex-col @5xl:flex-row @5xl:items-center',
    '6xl': 'flex-col @6xl:flex-row @6xl:items-center',
    '7xl': 'flex-col @7xl:flex-row @7xl:items-center',
};
