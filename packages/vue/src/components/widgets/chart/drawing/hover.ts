import type { Point } from '@halogenhq/core/chart-layout';

// What the pointer or the keyboard is on, and where its tooltip points. `row` is the place of a category, a slice or a
// point, and `url` the list of the records behind the bar or the slice under the pointer.
export type Hover = Point & { row: number; url?: string };

export type Tip = {
    title?: string;
    entries: { key: string; label: string; value: string; color: string }[];
};
