import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const css = readFileSync(new URL('../css/app.css', import.meta.url), 'utf8');

/** The declarations of the top-level rule whose selector is `selector`, outside any `@media`. */
function declarations(selector: string): Map<string, string> {
    const body = new RegExp(`^${selector.replace('.', '\\.')} \\{([^}]*)\\}`, 'm').exec(css)?.[1];
    if (body === undefined) throw new Error(`app.css has no \`${selector}\` rule`);
    const values = new Map<string, string>();
    for (const [, name, value] of body.matchAll(/--([\w-]+):\s*([^;]+);/g)) values.set(name, value.trim());
    return values;
}

const light = declarations(':root');
const dark = new Map([...light, ...declarations('.dark')]);

/** The token's value in `theme`, through the `var()`s it refers to. */
function resolve(theme: Map<string, string>, token: string): string {
    const value = theme.get(token);
    if (value === undefined) throw new Error(`--${token} isn't defined`);
    const reference = /^var\(--([\w-]+)\)$/.exec(value);
    return reference ? resolve(theme, reference[1]) : value;
}

/** WCAG 2.x relative luminance of a `#rrggbb` color. */
function luminance(hex: string): number {
    const match = /^#([0-9a-f]{6})$/i.exec(hex);
    if (!match) throw new Error(`\`${hex}\` isn't a #rrggbb color`);
    const [r, g, b] = [0, 2, 4].map((offset) => {
        const channel = parseInt(match[1].slice(offset, offset + 2), 16) / 255;
        return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(theme: Map<string, string>, foreground: string, background: string): number {
    const [a, b] = [luminance(resolve(theme, foreground)), luminance(resolve(theme, background))];
    return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

const surfaces = ['background', 'inset', 'card', 'popover', 'input'];
const colors = ['primary', 'success', 'warning', 'info', 'danger', 'gray'];

/** Text, and what reads as text such as icons beside it: 4.5:1 (WCAG 1.4.3). */
const text: [string, string][] = [
    ...surfaces.flatMap((surface): [string, string][] => [
        ['foreground', surface],
        ['muted-foreground', surface],
        ['destructive', surface],
    ]),
    ['foreground', 'primary-subtle'],
    ['muted-foreground', 'primary-subtle'],
    ['inverse-foreground', 'inverse'],
    ['secondary-foreground', 'secondary'],
    ['accent-foreground', 'accent'],
    ['sidebar-foreground', 'sidebar'],
    ['sidebar-muted', 'sidebar'],
    ['sidebar-accent-foreground', 'sidebar-accent'],
    ['sidebar-muted', 'sidebar-accent'],
    ['sidebar-primary-foreground', 'sidebar-primary'],
    ['primary-text', 'sidebar-accent'],
    ...colors.flatMap((color): [string, string][] => [
        [`${color}-foreground`, color],
        [`${color}-foreground`, `${color}-hover`],
        [`${color}-text`, `${color}-subtle`],
        ...['background', 'inset', 'card', 'popover'].map((surface): [string, string] => [`${color}-text`, surface]),
    ]),
];

/**
 * Boundaries of controls, focus rings, selected fills and chart marks: 3:1 (WCAG 1.4.11). `--border` is a decorative
 * hairline, which no control relies on, so it has no minimum. The warning solid is a fill beside its text only, so
 * charts draw warning in `--chart-3`.
 */
const nonText: [string, string][] = [
    ...surfaces.flatMap((surface): [string, string][] => [
        ['input-border', surface],
        ['ring', surface],
    ]),
    ['border-strong', 'card'],
    ['border-strong', 'inset'],
    ['ring', 'sidebar'],
    ['ring', 'primary-subtle'],
    ['primary', 'primary-subtle'],
    ...['primary', 'success', 'info', 'danger', 'gray'].map((color): [string, string] => [color, 'card']),
    ...['chart-1', 'chart-2', 'chart-3', 'chart-4', 'chart-5'].map((chart): [string, string] => [chart, 'card']),
];

describe.each([
    ['light', light],
    ['dark', dark],
])('the %s theme', (_, theme) => {
    it.each(text)('sets %s on %s at 4.5:1 or more', (foreground, background) => {
        expect(contrast(theme, foreground, background)).toBeGreaterThanOrEqual(4.5);
    });

    it.each(nonText)('sets %s on %s at 3:1 or more', (foreground, background) => {
        expect(contrast(theme, foreground, background)).toBeGreaterThanOrEqual(3);
    });
});
