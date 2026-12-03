import type { Color } from '@/types';

const colors: Record<Color, string> = {
    primary: 'var(--primary)',
    gray: 'var(--muted-foreground)',
    danger: 'var(--destructive)',
    // Tailwind's 500 shades, which read on both the light and the dark theme.
    success: 'oklch(69.6% 0.17 162.48)',
    warning: 'oklch(76.9% 0.188 70.08)',
    info: 'oklch(68.5% 0.169 237.323)',
};

/** The colors that datasets and slices without their own take, in turn. */
const palette = [
    colors.primary,
    colors.info,
    colors.success,
    colors.warning,
    'oklch(60.6% 0.25 292.717)',
    'oklch(64.5% 0.246 16.439)',
];

/** The CSS color of `color`, or else the `index`th of the palette's. */
export function chartColor(color: Color | null | undefined, index: number) {
    return color ? colors[color] : palette[index % palette.length];
}
