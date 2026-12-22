import type { Color } from './contract.gen';

// The roles a schema `Color` plays. Each reads the `--tone` variables, which `.color-{name}` in `css/tokens.css` binds
// to a built-in colour's tokens and the panel's nonced style binds to a registered colour's under
// `.custom-color-{name}`, so one table draws every colour and a colour means the same everywhere. Coloured text always
// takes `--tone-text`, which holds 4.5:1 on every surface and on the subtle tint, since the solid is tuned to 3:1 for
// fills and boundaries.
const ROLES = {
    // Text and icons in the colour, on a surface or on its subtle tint.
    text: 'text-(--tone-text)',
    // An icon or a mark drawn in the solid, such as a switch's thumb icon.
    solidText: 'text-(--tone)',
    // The subtle tint with the colour's text on it: a badge, a chip, a tag or a count.
    subtle: 'bg-(--tone-subtle) text-(--tone-text)',
    // The subtle tint alone, behind content that keeps its own colours, such as a table's row.
    tint: 'bg-(--tone-subtle)',
    // A tinted surface with its boundary and text: a banner, a callout or a toast.
    surface: 'border-(--tone)/30 bg-(--tone-subtle) text-(--tone-text)',
    // A filled control, painted to its edge: the solid as its fill and its border, the text on it, and its hover.
    solid: 'border-(--tone) bg-(--tone) text-(--tone-foreground) hover:border-(--tone-hover) hover:bg-(--tone-hover)',
    // An outlined control, whose boundary and hover beat the registry's own dark ones.
    outline:
        'border-(--tone) text-(--tone-text) hover:bg-(--tone-subtle) dark:border-(--tone) dark:hover:bg-(--tone-subtle)',
    pressed: 'data-pressed:border-(--tone) data-pressed:bg-(--tone) data-pressed:text-(--tone-foreground)',
    // A switch's track while it is on, and while it is off.
    checked: 'data-checked:bg-(--tone)',
    // Dark too, where the registry gives an unchecked track a fill of its own.
    unchecked: 'data-unchecked:bg-(--tone) dark:data-unchecked:bg-(--tone)',
};

type ColorRole = keyof typeof ROLES | 'chart';

type BuiltinColor = Exclude<Color, `custom:${string}`>;

// A gray surface keeps the hairline and an unchecked gray track the input's boundary, and the warning's lighter amber
// takes a stronger border on its surface.
const OVERRIDES: Partial<Record<BuiltinColor, Partial<typeof ROLES>>> = {
    gray: { surface: 'border-border bg-(--tone-subtle) text-(--tone-text)', unchecked: 'data-unchecked:bg-input' },
    warning: { surface: 'border-(--tone)/40 bg-(--tone-subtle) text-(--tone-text)' },
};

// The CSS colour of a chart's mark, at 3:1 or more on a card. The warning solid is a fill beside its label only, so a
// warning mark takes the palette's amber.
const CHART: Record<BuiltinColor, string> = {
    primary: 'var(--chart-1)',
    gray: 'var(--gray)',
    success: 'var(--success)',
    warning: 'var(--chart-3)',
    danger: 'var(--danger)',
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

// The marks that a chart's datasets and slices without a colour of their own take, in turn.
export const CHART_PALETTE = ['var(--chart-1)', 'var(--chart-2)', 'var(--chart-3)', 'var(--chart-4)', 'var(--chart-5)'];

export function chartColor(color: Color | null | undefined, index: number): string {
    return color ? colorClass(color, 'chart') : CHART_PALETTE[index % CHART_PALETTE.length];
}
