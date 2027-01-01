import type { Color } from './contract.gen';

// The roles a schema `Color` plays. Each reads the `--tone` variables, which `.color-{name}` in `css/tokens.css` binds
// to a built-in colour's tokens and the panel's nonced style binds to a registered colour's under
// `.custom-color-{name}`, so one table draws every colour and a colour means the same everywhere. The tints are those
// of the registry's destructive variants, and coloured text always takes `--tone-text`, which holds 4.5:1 on them.
const ROLES = {
    // Text and icons in the colour, on a surface or on its tint.
    text: 'text-(--tone-text)',
    // A mark drawn in the solid, such as a switch's thumb icon.
    solidText: 'text-(--tone)',
    // The tint with the colour's text on it, as a badge.
    subtle: 'bg-(--tone)/10 text-(--tone-text) dark:bg-(--tone)/20',
    // The tint alone, behind content that keeps its own colours, such as a table's row.
    tint: 'bg-(--tone)/10',
    // The tint as an image, over an opaque surface of the element's own.
    tintOver: 'bg-linear-to-r from-(--tone)/10 to-(--tone)/10',
    // A tinted surface with its boundary and text: a banner or a callout.
    surface: 'border-(--tone)/30 bg-(--tone)/10 text-(--tone-text)',
    // The same over the page, such as a toast, where the element's own opaque surface hides what is behind it.
    floating: 'border-(--tone)/30 bg-linear-to-r from-(--tone)/10 to-(--tone)/10 text-(--tone-text)',
    // A record on a calendar, with the edge in its mark's colour. Its text is the page's, as the tint is a strong one.
    event: 'border-s-(--tone-text) bg-(--tone)/30 dark:bg-(--tone)/20',
    // A small mark that stands alone, such as a day's dot, which holds 3:1 in the colour's text.
    mark: 'bg-(--tone-text)',
    // A filled control, as the registry's default button.
    solid: 'bg-(--tone) text-(--tone-foreground) hover:bg-(--tone)/80',
    // An outlined control, whose boundary and hover beat the registry's own dark ones.
    outline:
        'border-(--tone)/50 text-(--tone-text) hover:bg-(--tone)/10 hover:text-(--tone-text) dark:border-(--tone)/50 dark:hover:bg-(--tone)/20',
    // A pressed toggle, filled as a button in the colour is.
    pressed:
        'data-pressed:border-(--tone) data-pressed:bg-(--tone) data-pressed:text-(--tone-foreground) hover:data-pressed:bg-(--tone)/80',
    // A switch's track while it is on, and while it is off.
    checked: 'data-checked:bg-(--tone)',
    // Dark too, where the registry gives an unchecked track a fill of its own.
    unchecked: 'data-unchecked:bg-(--tone) dark:data-unchecked:bg-(--tone)',
};

type ColorRole = keyof typeof ROLES | 'chart';

type BuiltinColor = Exclude<Color, `custom:${string}`>;

// Gray is the registry's own neutral, and an unchecked gray track the input's boundary. A record in the primary keeps to
// a light tint, since the palette's own is ink, whose strong one is a heavy gray.
const OVERRIDES: Partial<Record<BuiltinColor, Partial<typeof ROLES>>> = {
    primary: { event: 'border-s-(--tone-text) bg-(--tone)/10 dark:bg-(--tone)/20' },
    gray: {
        subtle: 'bg-secondary text-secondary-foreground',
        tint: 'bg-muted',
        tintOver: 'bg-linear-to-r from-muted to-muted',
        surface: 'border-border bg-muted text-foreground',
        floating: 'border-border bg-muted text-foreground',
        unchecked: 'data-unchecked:bg-input',
    },
};

// The CSS colour of a chart's mark, at 3:1 or more on a card. A chart's primary is its first series' tone, and its
// warning the palette's amber, since the warning's own fill is too light for a mark.
const CHART: Record<BuiltinColor, string> = {
    primary: 'var(--chart-1)',
    gray: 'var(--gray)',
    success: 'var(--success)',
    warning: 'var(--chart-3)',
    danger: 'var(--destructive)',
    info: 'var(--info)',
};

const CUSTOM = 'custom:';
const CUSTOM_COLOR = /^custom:[a-z0-9]+(-[a-z0-9]+)*$/;

export function isCustomColor(color: Color): color is `custom:${string}` {
    return color.startsWith(CUSTOM);
}

export function isColor(value: unknown): value is Color {
    return typeof value === 'string' && (Object.hasOwn(CHART, value) || CUSTOM_COLOR.test(value));
}

// The classes of `color` in `role`, with the class that binds its tone, or the CSS colour of its chart mark. An element
// has one tone, so a renderer's class merge keeps the last colour's.
export function colorClass(color: Color, role: ColorRole): string {
    if (isCustomColor(color)) {
        const name = color.slice(CUSTOM.length);
        return role === 'chart' ? `var(--custom-${name})` : `${ROLES[role]} custom-color-${name}`;
    }
    if (role === 'chart') return CHART[color];
    return `${OVERRIDES[color]?.[role] ?? ROLES[role]} color-${color}`;
}

// The muted text's unless a text or an icon sets one.
/** @internal */
export function textColor(color: Color | null | undefined): string {
    return color ? colorClass(color, 'text') : 'text-muted-foreground';
}

// The marks that a chart's datasets and slices without a colour of their own take, in turn.
export const CHART_PALETTE = ['var(--chart-1)', 'var(--chart-2)', 'var(--chart-3)', 'var(--chart-4)', 'var(--chart-5)'];

export function chartColor(color: Color | null | undefined, index: number): string {
    return color ? colorClass(color, 'chart') : CHART_PALETTE[index % CHART_PALETTE.length];
}
