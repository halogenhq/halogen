import type { Color } from '@halogenhq/core';

// Each mark at 3:1 or more on a card (`@halogenhq/core/tokens.css`). The warning solid is a fill beside its label
// only, so a warning series takes the palette's amber.
const colors: Record<Color, string> = {
    primary: 'var(--chart-1)',
    gray: 'var(--gray)',
    success: 'var(--success)',
    warning: 'var(--chart-3)',
    danger: 'var(--danger)',
    info: 'var(--info)',
};

/** The colors that datasets and slices without their own take, in turn. */
const palette = ['var(--chart-1)', 'var(--chart-2)', 'var(--chart-3)', 'var(--chart-4)', 'var(--chart-5)'];

/** The CSS color of `color`, or else the `index`th of the palette's. */
export function chartColor(color: Color | null | undefined, index: number) {
    return color ? colors[color] : palette[index % palette.length];
}
