import { parse, rgb, wcagContrast } from 'culori';
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';

const css = readFileSync(new URL('../css/tokens.css', import.meta.url), 'utf8');

/** The declarations of the rule whose selector list is `selector`, at the top level or inside `@media (media)`. */
function declarations(selector: string, media?: string): Map<string, string> {
    const escaped = selector.replace(/[.[\]'=]/g, '\\$&').replace(/,\s*/g, ',\\s*');
    const rule = media
        ? new RegExp(`@media \\(${media.replace(/[()]/g, '\\$&')}\\) \\{\\s*${escaped} \\{([^}]*)\\}`)
        : new RegExp(`^${escaped} \\{([^}]*)\\}`, 'm');
    const body = rule.exec(css)?.[1];
    if (body === undefined)
        throw new Error(`tokens.css has no \`${selector}\` rule${media ? ` in @media (${media})` : ''}`);
    const values = new Map<string, string>();
    for (const [, name, value] of body.matchAll(/--([\w-]+):\s*([^;]+);/g)) values.set(name, value.trim());
    return values;
}

const light = declarations(':root');
const dark = new Map([...light, ...declarations('.dark')]);
const densities = {
    comfortable: declarations("[data-halogen-density='comfortable']"),
    compact: declarations("[data-halogen-density='compact']"),
};
const coarse = declarations(':root,\n    [data-halogen-density]', 'pointer: coarse');

/** The token's value in `theme`, through the `var()`s it refers to. */
function resolve(theme: Map<string, string>, token: string): string {
    const value = theme.get(token);
    if (value === undefined) throw new Error(`--${token} isn't defined`);
    const reference = /^var\(--([\w-]+)\)$/.exec(value);
    return reference ? resolve(theme, reference[1]) : value;
}

/** The WCAG 2.x contrast ratio of two tokens in `theme`. */
function contrast(theme: Map<string, string>, foreground: string, background: string): number {
    const [a, b] = [foreground, background].map((token) => {
        const color = parse(resolve(theme, token));
        if (!color) throw new Error(`--${token} isn't a CSS color`);
        return color;
    });
    return wcagContrast(a, b);
}

/** The contrast of `foreground` drawn at `alpha` over `background`, blended in sRGB as the browser composites it. */
function translucentContrast(theme: Map<string, string>, foreground: string, alpha: number, background: string) {
    const [top, below] = [foreground, background].map((token) => rgb(resolve(theme, token))!);
    const mix = (channel: 'r' | 'g' | 'b') => top[channel] * alpha + below[channel] * (1 - alpha);
    return wcagContrast({ mode: 'rgb', r: mix('r'), g: mix('g'), b: mix('b') }, below);
}

/** A length in rem, as the tokens write sizes. */
function rem(value: string): number {
    const match = /^([\d.]+)rem$/.exec(value);
    if (!match) throw new Error(`\`${value}\` isn't a length in rem`);
    return Number(match[1]);
}

const surfaces = ['background', 'inset', 'card', 'popover'];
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
    ['foreground', 'row-hover'],
    ['muted-foreground', 'row-hover'],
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
        ...surfaces.map((surface): [string, string] => [`${color}-text`, surface]),
    ]),
];

/** Text that the registry draws at an opacity: an inactive tab's `text-foreground/60` on its list's `bg-muted`. */
const translucentText: [string, number, string][] = [['foreground', 0.6, 'muted']];

/**
 * Boundaries of controls, focus rings, selected fills and chart marks: 3:1 (WCAG 1.4.11). `--border` is a decorative
 * hairline, which no control relies on, so it has no minimum. The warning solid is a fill beside its text only, so
 * charts draw warning in `--chart-3`.
 */
const nonText: [string, string][] = [
    ...surfaces.flatMap((surface): [string, string][] => [
        ['input', surface],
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

/**
 * The focus ring as the registry draws it, at half opacity (`ring-ring/50`), at 3:1: it alone shows the focus of a
 * control without a border, such as a toggle, or whose border another state colors, such as a pressed toggle, or an
 * outlined control in dark mode, whose `dark:border-input` follows its `focus-visible:border-ring`.
 */
const translucentNonText: [string, number, string][] = [...surfaces, 'sidebar', 'primary-subtle'].map((surface) => [
    'ring',
    0.5,
    surface,
]);

/** An unchecked switch's track in dark mode (`dark:data-unchecked:bg-input/80`), at 3:1. */
const darkTranslucentNonText: [string, number, string][] = surfaces.map((surface) => ['input', 0.8, surface]);

describe.each(
    Object.entries(densities).flatMap(([density, overrides]) => [
        [`light ${density}`, new Map([...light, ...overrides])],
        [`dark ${density}`, new Map([...dark, ...overrides])],
    ]),
)('the %s theme', (_, theme) => {
    it.each(text)('sets %s on %s at 4.5:1 or more', (foreground, background) => {
        expect(contrast(theme, foreground, background)).toBeGreaterThanOrEqual(4.5);
    });

    it.each(translucentText)('sets %s at %d on %s at 4.5:1 or more', (foreground, alpha, background) => {
        expect(translucentContrast(theme, foreground, alpha, background)).toBeGreaterThanOrEqual(4.5);
    });

    it.each(nonText)('sets %s on %s at 3:1 or more', (foreground, background) => {
        expect(contrast(theme, foreground, background)).toBeGreaterThanOrEqual(3);
    });

    it.each(translucentNonText)('sets %s at %d on %s at 3:1 or more', (foreground, alpha, background) => {
        expect(translucentContrast(theme, foreground, alpha, background)).toBeGreaterThanOrEqual(3);
    });

    it("sets the row under the pointer apart from a striped row's inset", () => {
        expect(contrast(theme, 'row-hover', 'inset')).toBeGreaterThanOrEqual(1.05);
    });
});

describe.each(Object.entries(densities))('the dark %s theme', (_, overrides) => {
    const theme = new Map([...dark, ...overrides]);
    it.each(darkTranslucentNonText)('sets %s at %d on %s at 3:1 or more', (foreground, alpha, background) => {
        expect(translucentContrast(theme, foreground, alpha, background)).toBeGreaterThanOrEqual(3);
    });
});

describe('density', () => {
    it('overrides sizes, gaps and paddings alone, the same tokens in both densities', () => {
        const sizes = [
            'control-h',
            'control-h-sm',
            'control-h-lg',
            'row-h',
            'nav-item-h',
            'section-padding',
            'field-gap-y',
        ];
        expect([...densities.comfortable.keys()].sort()).toEqual([...sizes].sort());
        expect([...densities.compact.keys()].sort()).toEqual([...sizes].sort());
    });

    it('restates the defaults as comfortable and makes compact smaller', () => {
        for (const [token, value] of densities.comfortable) {
            expect(light.get(token)).toBe(value);
            expect(rem(densities.compact.get(token)!)).toBeLessThan(rem(value));
        }
    });

    it('keeps every control and hit area at least 24 px with a mouse in either density', () => {
        for (const theme of [light, densities.compact]) {
            for (const token of ['control-h-sm', 'nav-item-h'])
                expect(rem(theme.get(token)!)).toBeGreaterThanOrEqual(1.5);
        }
        expect(rem(light.get('hit')!)).toBeGreaterThanOrEqual(1.5);
    });

    it('grows every control and hit area to 44 px on a coarse pointer, whatever the density', () => {
        for (const token of ['control-h', 'control-h-sm', 'control-h-lg', 'hit', 'nav-item-h', 'row-h']) {
            expect(rem(coarse.get(token)!)).toBeGreaterThanOrEqual(2.75);
        }
    });
});

describe('layout', () => {
    it('pads the page by 16 px on a phone, 24 px from `sm` and 32 px from `xl`', () => {
        expect(light.get('page-padding')).toBe('1rem');
        expect(declarations(':root', 'width >= --theme(--breakpoint-sm)').get('page-padding')).toBe('1.5rem');
        expect(declarations(':root', 'width >= --theme(--breakpoint-xl)').get('page-padding')).toBe('2rem');
    });

    it('keeps a column at least 14 rem wide, the aside at 320 px and the content at 1280 px', () => {
        expect(light.get('column-min')).toBe('14rem');
        expect(light.get('aside-width')).toBe('20rem');
        expect(light.get('content-width')).toBe('80rem');
        expect(light.get('topbar-height')).toBe('3.5rem');
    });

    it('stacks the layers in order: raised, sticky, the shell, overlays, toasts', () => {
        const layers = ['raised', 'sticky', 'shell', 'overlay', 'toast'].map((layer) =>
            Number(light.get(`layer-${layer}`)),
        );
        expect(layers).toEqual([...layers].sort((a, b) => a - b));
    });
});

describe('sticky layers', () => {
    const pattern = (name: string) => readFileSync(new URL(`../css/patterns/${name}.css`, import.meta.url), 'utf8');

    it('scrolls a focused control clear of the top bar, the section links and the action bar (UX-006, UX-019)', () => {
        const root = /^:root \{\s*--sticky-offset:[^}]*\}/m.exec(css)?.[0] ?? '';
        expect(root).toContain('--sticky-offset: var(--topbar-height);');
        expect(root).toMatch(/scroll-padding-block: calc\(var\(--sticky-offset\)[^;]*var\(--sticky-offset-bottom\)/);
        expect(css).toMatch(
            /:root:has\(\[data-section-links\]\) \{\s*--sticky-offset: calc\(var\(--topbar-height\) \+ var\(--section-links-height\)\);/,
        );
        expect(css).toMatch(/:root:has\(\[data-halogen-layout\]\[data-without-topbar\]\) \{\s*--topbar-height: 0px;/);
        expect(pattern('sticky-action-bar')).toMatch(
            /:root:has\(\[data-sticky-action-bar\]\) \{\s*--sticky-offset-bottom:/,
        );
    });

    it("mixes the action bar's tone in Oklab, where every engine keeps the page colour's hue (UX-082)", () => {
        expect(pattern('sticky-action-bar')).toContain('color-mix(in oklab, var(--background) 92%, transparent)');
        expect(pattern('sticky-action-bar')).not.toContain('in oklch');
    });

    it("keeps a banner's actions on its text's row while the row holds them, whatever its container (UX-084)", () => {
        expect(pattern('banner')).toContain('flex-wrap: wrap;');
        expect(pattern('banner')).not.toContain('@container');
    });
});
