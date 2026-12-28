import type { FontFamily, Records, TextSize } from '@halogenhq/core';
import { inject, type InjectionKey } from 'vue';

export const TEXT_SIZES: Record<TextSize, string> = { xs: 'text-xs', sm: 'text-sm', md: 'text-base', lg: 'text-lg' };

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
