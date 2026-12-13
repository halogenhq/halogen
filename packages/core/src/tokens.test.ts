import { oklch, parse, rgb, wcagContrast, wcagLuminance } from 'culori';
import { readFileSync } from 'node:fs';
import { compile } from 'tailwindcss';
import { describe, expect, it } from 'vitest';

const css = readFileSync(new URL('../css/tokens.css', import.meta.url), 'utf8');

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

function resolve(theme: Map<string, string>, token: string): string {
    const value = theme.get(token);
    if (value === undefined) throw new Error(`--${token} isn't defined`);
    const reference = /^var\(--([\w-]+)\)$/.exec(value);
    return reference ? resolve(theme, reference[1]) : value;
}

function contrast(theme: Map<string, string>, foreground: string, background: string): number {
    const [a, b] = [foreground, background].map((token) => {
        const color = parse(resolve(theme, token));
        if (!color) throw new Error(`--${token} isn't a CSS color`);
        return color;
    });
    return wcagContrast(a, b);
}

// Blended in sRGB, as the browser composites it.
function translucentContrast(theme: Map<string, string>, foreground: string, alpha: number, background: string) {
    const [top, below] = [foreground, background].map((token) => rgb(resolve(theme, token))!);
    const mix = (channel: 'r' | 'g' | 'b') => top[channel] * alpha + below[channel] * (1 - alpha);
    return wcagContrast({ mode: 'rgb', r: mix('r'), g: mix('g'), b: mix('b') }, below);
}

function rem(value: string): number {
    const match = /^([\d.]+)rem$/.exec(value);
    if (!match) throw new Error(`\`${value}\` isn't a length in rem`);
    return Number(match[1]);
}

type Mode = 'light' | 'dark';

// halogen::testing::assert_theme_conforms checks a theme's tokens by the same rules.
interface ContrastRule {
    description: string;
    ratio: number;
    opacity?: number;
    modes?: Mode[];
    pairs: [string, string][];
}

const { rules }: { rules: ContrastRule[] } = JSON.parse(
    readFileSync(new URL('../css/contrast.json', import.meta.url), 'utf8'),
);

const themes: [Mode, string, Map<string, string>][] = Object.entries(densities).flatMap(([density, overrides]) => [
    ['light', density, new Map([...light, ...overrides])],
    ['dark', density, new Map([...dark, ...overrides])],
]);

describe.each(themes)('the %s %s theme', (mode, _, theme) => {
    describe.each(rules.filter((rule) => rule.modes?.includes(mode) ?? true))(
        '$description',
        ({ ratio, opacity, pairs }) => {
            it.each(pairs)(`sets %s on %s at ${ratio}:1 or more`, (foreground, background) => {
                const measured =
                    opacity === undefined
                        ? contrast(theme, foreground, background)
                        : translucentContrast(theme, foreground, opacity, background);
                expect(measured).toBeGreaterThanOrEqual(ratio);
            });
        },
    );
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

    it("sizes the default, small and large controls as the registry's primitives in comfortable, smaller in compact", () => {
        const heights = (theme: Map<string, string>) =>
            ['control-h', 'control-h-sm', 'control-h-lg'].map((token) => theme.get(token));
        expect(heights(light)).toEqual(['2rem', '1.75rem', '2.25rem']);
        expect(heights(densities.compact)).toEqual(['1.75rem', '1.5rem', '2rem']);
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

describe('dark surfaces', () => {
    it('rise in lightness from the page to the inset, the card and the popover', () => {
        const luminances = ['background', 'inset', 'card', 'popover'].map((token) =>
            wcagLuminance(parse(resolve(dark, token))!),
        );
        expect(luminances).toEqual([...luminances].sort((a, b) => a - b));
    });

    it('step apart: a card from the page, a popover from a card, a hairline, a menu item and a chip from what they sit on', () => {
        expect(contrast(dark, 'card', 'background')).toBeGreaterThanOrEqual(1.1);
        expect(contrast(dark, 'popover', 'card')).toBeGreaterThanOrEqual(1.05);
        expect(contrast(dark, 'border', 'card')).toBeGreaterThanOrEqual(1.25);
        expect(contrast(dark, 'accent', 'popover')).toBeGreaterThanOrEqual(1.1);
        // A field shows the card under it, so an uncoloured chip in it rises above the card.
        expect(contrast(dark, 'secondary', 'card')).toBeGreaterThanOrEqual(1.1);
        expect(wcagLuminance(parse(resolve(dark, 'secondary'))!)).toBeGreaterThan(
            wcagLuminance(parse(resolve(dark, 'card'))!),
        );
    });

    it("soften the primary's chroma", () => {
        const chroma = (theme: Map<string, string>, token: string) => oklch(parse(resolve(theme, token))!)!.c;
        for (const token of ['primary', 'primary-hover'])
            expect(chroma(dark, token)).toBeLessThan(chroma(light, token));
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

    it('caps short fields below the width of a full column', () => {
        expect(light.get('field-width-number')).toBe('8rem');
        expect(light.get('field-width-code')).toBe('8rem');
        expect(light.get('field-width-money')).toBe('13rem');
        expect(light.get('field-width-time')).toBe('7rem');
        expect(light.get('field-width-date-time')).toBe('20rem');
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

    it("draws the action bar's hairline and tone only while it sticks, across the page's padding", async () => {
        const theme = readFileSync(new URL(import.meta.resolve('tailwindcss/theme.css')), 'utf8');
        const styles = await compile(`${theme}\n${pattern('sticky-action-bar')}\n@tailwind utilities;`);
        const built = styles.build(['sticky-action-bar', 'sticky-action-bar-row']);
        const bar = built.slice(built.indexOf('.sticky-action-bar {'), built.indexOf('.sticky-action-bar-row {'));
        expect(bar).toContain('container: sticky-action-bar / scroll-state;');
        expect(bar).toContain('--sticky-action-bar-bleed-start: var(--page-padding);');
        expect(bar).toContain(
            'margin-inline: calc(var(--sticky-action-bar-bleed-start) * -1) calc(var(--sticky-action-bar-bleed-end) * -1);',
        );
        const row = built.slice(built.indexOf('.sticky-action-bar-row {'));
        expect(row).toContain(
            'padding-inline: var(--sticky-action-bar-bleed-start) var(--sticky-action-bar-bleed-end);',
        );
        expect(pattern('sticky-action-bar'), 'beside a column, up to its gap').toMatch(
            /\[data-halogen-sub-navigation='start'\] \[data-sticky-action-bar\] \{\s*--sticky-action-bar-bleed-start: var\(--region-gap\);/,
        );
        expect(row).toContain('border-top: 1px solid transparent;');
        const stuck = /@container sticky-action-bar scroll-state\(stuck: bottom\) \{([^}]*)\}/.exec(row)?.[1] ?? '';
        expect(stuck).toContain('border-top-color: var(--border);');
        expect(stuck).toContain('background-color: var(--sticky-action-bar-tone);');
        expect(row, 'an engine without the query draws them at rest too').toMatch(
            /@supports not \(container-type: scroll-state\) \{[^}]*border-top-color: var\(--border\);/,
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
