import {
    cellState,
    type Column,
    type FontFamily,
    type FontWeight,
    type Records,
    type ResourceRecord,
    type TextColumn,
    type TextSize,
} from '@halogenhq/core';
import { inject, type InjectionKey } from 'vue';
import { isBlank } from '@/components/columns/placeholder';

// How a text column or a text entry shows each of its values.
export type TextFormat = Pick<
    TextColumn,
    | 'avatar'
    | 'badge'
    | 'color'
    | 'colors'
    | 'labels'
    | 'nameOf'
    | 'format'
    | 'numeric'
    | 'phone'
    | 'prefix'
    | 'suffix'
    | 'limit'
    | 'words'
    | 'timezone'
    | 'dateStyle'
    | 'timeStyle'
> & {
    // The codes that `nameOf` names beside the value's, whose name one of them may share.
    codes?: string[];
    // Whether a link or a button holds the value, where a phone number can't be a link of its own.
    linked?: boolean;
    // The icon of the badge's value, which the badge holds.
    badgeIcon?: TextColumn['icon'];
};

export const TEXT_SIZES: Record<TextSize, string> = { xs: 'text-xs', sm: 'text-sm', md: 'text-base', lg: 'text-lg' };

export const FONT_WEIGHTS: Record<FontWeight, string> = {
    thin: 'font-thin',
    extralight: 'font-extralight',
    light: 'font-light',
    normal: 'font-normal',
    medium: 'font-medium',
    semibold: 'font-semibold',
    bold: 'font-bold',
    extrabold: 'font-extrabold',
    black: 'font-black',
};

export const FONT_FAMILIES: Record<FontFamily, string> = { sans: 'font-sans', serif: 'font-serif', mono: 'font-mono' };

// The records of the list around a cell. How long ago a moment was counts again as a response brings them, even in a row
// that doesn't render since its record is the same.
export const RECORDS: InjectionKey<() => Records | null> = Symbol('halogen-records');

export function useRecords(): () => Records | null {
    return inject(RECORDS, () => null);
}

// Cuts a text after the lines that the style of `lines` sets.
export const LINE_CLAMP = 'line-clamp-(--lines)';

export const lines = (count: number) => ({ '--lines': count });

// A cell's `text-align` doesn't reach the items of a flex box, so each box follows the alignment that its cell states.
export const CELL_ITEMS =
    'items-start group-data-[align=center]/cell:items-center group-data-[align=end]/cell:items-end';

// A crowded table would squeeze a description to its longest word, so it keeps to the title's measure.
export const CELL_DESCRIPTION =
    'whitespace-normal group-data-fluid/cell:w-max group-data-fluid/cell:max-w-48 @3xl:group-data-fluid/cell:max-w-80';

// The muted line under a cell's value: the server's own for the record, or another of its fields.
export function cellDescription(column: Column, record: ResourceRecord) {
    const field = 'description' in column && typeof column.description === 'string' ? column.description : undefined;
    const description = cellState(record, column.name)?.description ?? (field && record[field]);
    return isBlank(description) ? undefined : valueText(description);
}

export function valueText(value: unknown) {
    return typeof value === 'object' ? JSON.stringify(value) : String(value);
}
