import type { Point } from '@halogenhq/core/chart-layout';

// What the pointer or the keyboard is on, and where its tooltip points. `row` is the place of a category, a slice or a
// point.
export type Hover = Point & { row: number };

export type Tip = {
    title?: string;
    entries: { key: string; label: string; value: string; color: string }[];
};
