/** A `Color` from the Rust builders, as Filament names them. */
export type Color = 'primary' | 'gray' | 'success' | 'warning' | 'danger' | 'info';

const colors: Record<Color, { text: string; badge: string }> = {
    primary: { text: 'text-primary', badge: 'bg-primary text-primary-foreground' },
    gray: { text: 'text-muted-foreground', badge: 'bg-secondary text-secondary-foreground' },
    success: {
        text: 'text-emerald-600 dark:text-emerald-400',
        badge: 'bg-emerald-500/10 text-emerald-700 dark:bg-emerald-500/20 dark:text-emerald-300',
    },
    warning: {
        text: 'text-amber-600 dark:text-amber-400',
        badge: 'bg-amber-500/15 text-amber-800 dark:bg-amber-500/20 dark:text-amber-300',
    },
    danger: { text: 'text-destructive', badge: 'bg-destructive/10 text-destructive dark:bg-destructive/20' },
    info: {
        text: 'text-sky-600 dark:text-sky-400',
        badge: 'bg-sky-500/10 text-sky-700 dark:bg-sky-500/20 dark:text-sky-300',
    },
};

/** Reads a color prop, falling back when it is missing or unknown. */
export function color(value: unknown, fallback: Color): Color {
    return typeof value === 'string' && Object.hasOwn(colors, value) ? (value as Color) : fallback;
}

export function textColor(value: Color) {
    return colors[value].text;
}

export function badgeColor(value: Color) {
    return colors[value].badge;
}
