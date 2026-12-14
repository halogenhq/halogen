import type { Color } from './contract.gen';

/**
 * A schema `Color` in each role it plays, as the classes of its tokens (`css/tokens.css`), which every pattern and
 * component of a renderer draws with, so that a colour means the same everywhere. Coloured text always takes the
 * `-text` token, which holds 4.5:1 on every surface and on the colour's subtle tint, because the solid is tuned to 3:1
 * for fills and boundaries.
 */
export interface ColorClasses {
    /** Text and icons in the colour, on a surface or on its subtle tint. */
    text: string;
    /** An icon or a mark drawn in the solid, such as a switch's thumb icon. */
    solidText: string;
    /** The subtle tint with the colour's text on it: a badge, a chip, a tag or a count. */
    subtle: string;
    /** The subtle tint alone, behind content that keeps its own colours, such as a table's row. */
    tint: string;
    /** A tinted surface with its boundary and text: a banner, a callout or a toast. */
    surface: string;
    /** A filled control: the solid, as its fill and its border, the text on it, and its hover. */
    solid: string;
    /** An outlined control: the boundary and the text in the colour, the subtle tint on hover, in both modes. */
    outline: string;
    /** A toggle's pressed state, filled with the solid. */
    pressed: string;
    /** A switch's track while it is on. */
    checked: string;
    /** A switch's track while it is off. */
    unchecked: string;
    /** The CSS colour of a chart's mark, at 3:1 or more on a card. */
    chart: string;
}

export type BuiltinColor = Exclude<Color, `custom:${string}`>;

export const COLOR_CLASSES: Record<BuiltinColor, ColorClasses> = {
    primary: {
        text: 'text-primary-text',
        solidText: 'text-primary',
        subtle: 'bg-primary-subtle text-primary-text',
        tint: 'bg-primary-subtle',
        surface: 'border-primary/30 bg-primary-subtle text-primary-text',
        solid: 'border-primary bg-primary text-primary-foreground hover:border-primary-hover hover:bg-primary-hover',
        outline:
            'border-primary text-primary-text hover:bg-primary-subtle dark:border-primary dark:hover:bg-primary-subtle',
        pressed: 'data-pressed:border-primary data-pressed:bg-primary data-pressed:text-primary-foreground',
        checked: 'data-checked:bg-primary',
        unchecked: 'data-unchecked:bg-primary',
        chart: 'var(--chart-1)',
    },
    gray: {
        text: 'text-gray-text',
        solidText: 'text-gray',
        subtle: 'bg-gray-subtle text-gray-text',
        tint: 'bg-gray-subtle',
        surface: 'border-border bg-gray-subtle text-gray-text',
        solid: 'border-gray bg-gray text-gray-foreground hover:border-gray-hover hover:bg-gray-hover',
        outline: 'border-gray text-gray-text hover:bg-gray-subtle dark:border-gray dark:hover:bg-gray-subtle',
        pressed: 'data-pressed:border-gray data-pressed:bg-gray data-pressed:text-gray-foreground',
        checked: 'data-checked:bg-gray',
        unchecked: 'data-unchecked:bg-input',
        chart: 'var(--gray)',
    },
    success: {
        text: 'text-success-text',
        solidText: 'text-success',
        subtle: 'bg-success-subtle text-success-text',
        tint: 'bg-success-subtle',
        surface: 'border-success/30 bg-success-subtle text-success-text',
        solid: 'border-success bg-success text-success-foreground hover:border-success-hover hover:bg-success-hover',
        outline:
            'border-success text-success-text hover:bg-success-subtle dark:border-success dark:hover:bg-success-subtle',
        pressed: 'data-pressed:border-success data-pressed:bg-success data-pressed:text-success-foreground',
        checked: 'data-checked:bg-success',
        unchecked: 'data-unchecked:bg-success',
        chart: 'var(--success)',
    },
    // The warning solid is a fill beside its label only, so a warning mark takes the palette's amber.
    warning: {
        text: 'text-warning-text',
        solidText: 'text-warning',
        subtle: 'bg-warning-subtle text-warning-text',
        tint: 'bg-warning-subtle',
        surface: 'border-warning/40 bg-warning-subtle text-warning-text',
        solid: 'border-warning bg-warning text-warning-foreground hover:border-warning-hover hover:bg-warning-hover',
        outline:
            'border-warning text-warning-text hover:bg-warning-subtle dark:border-warning dark:hover:bg-warning-subtle',
        pressed: 'data-pressed:border-warning data-pressed:bg-warning data-pressed:text-warning-foreground',
        checked: 'data-checked:bg-warning',
        unchecked: 'data-unchecked:bg-warning',
        chart: 'var(--chart-3)',
    },
    danger: {
        text: 'text-danger-text',
        solidText: 'text-danger',
        subtle: 'bg-danger-subtle text-danger-text',
        tint: 'bg-danger-subtle',
        surface: 'border-danger/30 bg-danger-subtle text-danger-text',
        solid: 'border-danger bg-danger text-danger-foreground hover:border-danger-hover hover:bg-danger-hover',
        outline: 'border-danger text-danger-text hover:bg-danger-subtle dark:border-danger dark:hover:bg-danger-subtle',
        pressed: 'data-pressed:border-danger data-pressed:bg-danger data-pressed:text-danger-foreground',
        checked: 'data-checked:bg-danger',
        unchecked: 'data-unchecked:bg-danger',
        chart: 'var(--danger)',
    },
    info: {
        text: 'text-info-text',
        solidText: 'text-info',
        subtle: 'bg-info-subtle text-info-text',
        tint: 'bg-info-subtle',
        surface: 'border-info/30 bg-info-subtle text-info-text',
        solid: 'border-info bg-info text-info-foreground hover:border-info-hover hover:bg-info-hover',
        outline: 'border-info text-info-text hover:bg-info-subtle dark:border-info dark:hover:bg-info-subtle',
        pressed: 'data-pressed:border-info data-pressed:bg-info data-pressed:text-info-foreground',
        checked: 'data-checked:bg-info',
        unchecked: 'data-unchecked:bg-info',
        chart: 'var(--info)',
    },
};

// A registered colour has no utilities of its own: its classes read the `--tone` variables, which the panel's nonced
// style binds to the colour's tokens under `.custom-color-{name}`.
const CUSTOM_COLOR_CLASSES: Omit<ColorClasses, 'chart'> = {
    text: 'text-(--tone-text)',
    solidText: 'text-(--tone)',
    subtle: 'bg-(--tone-subtle) text-(--tone-text)',
    tint: 'bg-(--tone-subtle)',
    surface: 'border-(--tone)/30 bg-(--tone-subtle) text-(--tone-text)',
    solid: 'border-(--tone) bg-(--tone) text-(--tone-foreground) hover:border-(--tone-hover) hover:bg-(--tone-hover)',
    outline:
        'border-(--tone) text-(--tone-text) hover:bg-(--tone-subtle) dark:border-(--tone) dark:hover:bg-(--tone-subtle)',
    pressed: 'data-pressed:border-(--tone) data-pressed:bg-(--tone) data-pressed:text-(--tone-foreground)',
    checked: 'data-checked:bg-(--tone)',
    unchecked: 'data-unchecked:bg-(--tone)',
};

const CUSTOM = 'custom:';
const CUSTOM_COLOR = /^custom:[a-z0-9]+(-[a-z0-9]+)*$/;

export function isCustomColor(color: Color): color is `custom:${string}` {
    return color.startsWith(CUSTOM);
}

export function isColor(value: unknown): value is Color {
    return typeof value === 'string' && (Object.hasOwn(COLOR_CLASSES, value) || CUSTOM_COLOR.test(value));
}

export function colorClass(color: Color, role: keyof ColorClasses): string {
    if (!isCustomColor(color)) return COLOR_CLASSES[color][role];
    const name = color.slice(CUSTOM.length);
    return role === 'chart' ? `var(--custom-${name})` : `${CUSTOM_COLOR_CLASSES[role]} custom-color-${name}`;
}

/** The marks that a chart's datasets and slices without a colour of their own take, in turn. */
export const CHART_PALETTE = ['var(--chart-1)', 'var(--chart-2)', 'var(--chart-3)', 'var(--chart-4)', 'var(--chart-5)'];

export function chartColor(color: Color | null | undefined, index: number): string {
    return color ? colorClass(color, 'chart') : CHART_PALETTE[index % CHART_PALETTE.length];
}
