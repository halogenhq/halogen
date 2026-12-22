import { oklch, parse, rgb, wcagContrast, wcagLuminance } from 'culori';
import { describe, expect, it } from 'vitest';
import contrastRules from '../css/contrast.json';
import { declarations, stylesheet } from '../test/stylesheet';

const css = await stylesheet();

const light = declarations(css, ':root');
const dark = new Map([...light, ...declarations(css, '.dark')]);
const densities = {
    comfortable: declarations(css, "[data-halogen-density='comfortable']"),
    compact: declarations(css, "[data-halogen-density='compact']"),
};
const coarse = declarations(css, ':root, [data-halogen-density]', '@media (pointer: coarse)');

function resolve(theme: Map<string, string>, token: string): string {
    const value = theme.get(`--${token}`);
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

// Each backend's test kit checks a theme's tokens by the same rules.
interface ContrastRule {
    description: string;
    ratio: number;
    opacity?: number;
    modes?: Mode[];
    pairs: [string, string][];
}

const rules = contrastRules.rules as ContrastRule[];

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

describe('charts', () => {
    it("draw their first series in the text's own tone, never the primary, which marks only what is current", () => {
        for (const theme of [light, dark]) {
            expect(resolve(theme, 'chart-1')).not.toBe(resolve(theme, 'primary'));
            expect(wcagContrast(parse(resolve(theme, 'chart-1'))!, parse(resolve(theme, 'foreground'))!)).toBeLessThan(
                1.5,
            );
        }
    });
});

describe('density', () => {
    it('overrides sizes, gaps and paddings alone, the same tokens in both densities', () => {
        const sizes = [
            '--control-h',
            '--control-h-sm',
            '--control-h-lg',
            '--row-h',
            '--nav-item-h',
            '--section-padding',
            '--field-gap-y',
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
            ['--control-h', '--control-h-sm', '--control-h-lg'].map((token) => theme.get(token));
        expect(heights(light)).toEqual(['2rem', '1.75rem', '2.25rem']);
        expect(heights(densities.compact)).toEqual(['1.75rem', '1.5rem', '2rem']);
    });

    it('keeps every control and hit area at least 24 px with a mouse in either density', () => {
        for (const theme of [light, densities.compact]) {
            for (const token of ['--control-h-sm', '--nav-item-h'])
                expect(rem(theme.get(token)!)).toBeGreaterThanOrEqual(1.5);
        }
        expect(rem(light.get('--hit')!)).toBeGreaterThanOrEqual(1.5);
    });

    it('grows every control and hit area to 44 px on a coarse pointer, whatever the density', () => {
        for (const token of ['--control-h', '--control-h-sm', '--control-h-lg', '--hit', '--nav-item-h', '--row-h']) {
            expect(rem(coarse.get(token)!)).toBeGreaterThanOrEqual(2.75);
        }
    });
});

describe('text entries', () => {
    it('read 16 px or more on a coarse pointer at any width, where iOS zooms into a smaller one as it takes the focus', async () => {
        const entries = "input, textarea, select, [contenteditable]:not([contenteditable='false'])";
        const coarseEntries = declarations(css, entries, '@media (pointer: coarse)');
        expect(coarseEntries.get('--text-xs')).toBe('1rem');
        expect(coarseEntries.get('--text-sm')).toBe('1rem');
        expect(coarseEntries.get('font-size'), 'and one that inherits its size never drops below').toBe(
            'max(1rem, 1em)',
        );
        // The registry's fields are `md:text-sm`, and a field of Halogen's own may be `text-sm` at any width.
        const built = await stylesheet(['text-sm', 'md:text-sm']);
        expect(declarations(built, '.text-sm').get('font-size')).toBe('var(--text-sm)');
        expect(declarations(built, '.md\\:text-sm', '@media (width >= 48rem)').get('font-size')).toBe('var(--text-sm)');
    });
});

describe('skeletons', () => {
    it('hold their room unseen for 200 ms, and stand still under reduced motion', async () => {
        const built = await stylesheet(['animate-pulse']);
        const animation = declarations(built, '.animate-pulse').get('animation');
        expect(animation).toContain('var(--skeleton-delay, 200ms) backwards');
        expect(built).toContain('var(--skeleton-pulse, skeleton-pulse');
        expect(built).toContain('@keyframes skeleton-appear');
        expect(built).toContain('@keyframes skeleton-pulse');
        const reduced = declarations(css, ':root', '@media (prefers-reduced-motion: reduce)');
        expect(reduced.get('--skeleton-pulse')).toBe('none');
        expect(reduced.get('--animate-spin')).toBe('none');
    });
});

describe('dark surfaces', () => {
    it('rise in lightness from the page to the inset, the card and the popover', () => {
        const luminances = ['background', 'inset', 'card', 'popover'].map((token) =>
            wcagLuminance(parse(resolve(dark, token))!),
        );
        expect(luminances).toEqual([...luminances].sort((a, b) => a - b));
    });

    it('step apart: a card from the page, a popover from a card, a hairline and a chip from what they sit on', () => {
        expect(contrast(dark, 'card', 'background')).toBeGreaterThanOrEqual(1.1);
        expect(contrast(dark, 'popover', 'card')).toBeGreaterThanOrEqual(1.05);
        expect(contrast(dark, 'border', 'card')).toBeGreaterThanOrEqual(1.25);
        // A field shows the card under it, so an uncoloured chip in it rises above the card.
        expect(contrast(dark, 'secondary', 'card')).toBeGreaterThanOrEqual(1.1);
        expect(wcagLuminance(parse(resolve(dark, 'secondary'))!)).toBeGreaterThan(
            wcagLuminance(parse(resolve(dark, 'card'))!),
        );
    });
});

describe('the primary', () => {
    it("fills a control with ink on a light surface and with the brand's chlorine on a dark one", () => {
        const chroma = (theme: Map<string, string>) => oklch(parse(resolve(theme, 'primary'))!)!.c;
        expect(chroma(light)).toBeLessThan(0.02);
        expect(chroma(dark)).toBeGreaterThan(0.2);
        for (const theme of [light, dark]) expect(contrast(theme, 'primary', 'card')).toBeGreaterThanOrEqual(12);
    });
});

describe('the sidebar', () => {
    it('is a step darker than the page, whose sheet lies on it, in both modes', () => {
        const luminance = (theme: Map<string, string>, token: string) => wcagLuminance(parse(resolve(theme, token))!);
        for (const theme of [light, dark]) {
            expect(luminance(theme, 'sidebar')).toBeLessThan(luminance(theme, 'background'));
            expect(contrast(theme, 'background', 'sidebar')).toBeGreaterThanOrEqual(1.05);
        }
    });
});

describe('layout', () => {
    it('pads the page by 16 px on a phone, 24 px from `sm` and 32 px from `xl`', () => {
        expect(light.get('--page-padding')).toBe('1rem');
        expect(declarations(css, ':root', '@media (width >= 40rem)').get('--page-padding')).toBe('1.5rem');
        expect(declarations(css, ':root', '@media (width >= 80rem)').get('--page-padding')).toBe('2rem');
    });

    it('keeps a column at least 14 rem wide, the aside at 320 px and the content at 1280 px', () => {
        expect(light.get('--column-min')).toBe('14rem');
        expect(light.get('--aside-width')).toBe('20rem');
        expect(light.get('--form-width')).toBe('48rem');
        expect(light.get('--content-width')).toBe('80rem');
        expect(light.get('--topbar-height')).toBe('3.5rem');
    });

    it('caps short fields below the width of a full column', () => {
        expect(light.get('--field-width-number')).toBe('8rem');
        expect(light.get('--field-width-code')).toBe('8rem');
        expect(light.get('--field-width-money')).toBe('13rem');
        expect(light.get('--field-width-time')).toBe('7rem');
        expect(light.get('--field-width-date-time')).toBe('20rem');
        expect(light.get('--field-width-select')).toBe('20rem');
    });

    it('stacks the layers in order: raised, sticky, the shell, overlays, toasts', () => {
        const layers = ['raised', 'sticky', 'shell', 'overlay', 'toast'].map((layer) =>
            Number(light.get(`--layer-${layer}`)),
        );
        expect(layers).toEqual([...layers].sort((a, b) => a - b));
    });
});

describe('tones', () => {
    it("bind each built-in colour's class to the colour's tokens", () => {
        for (const color of ['primary', 'gray', 'success', 'warning', 'danger', 'info']) {
            const tones = ['', '-foreground', '-hover', '-subtle', '-text'].map((suffix) => [
                `--tone${suffix}`,
                `var(--${color}${suffix})`,
            ]);
            expect([...declarations(css, `.color-${color}`)], color).toEqual(tones);
        }
    });
});

describe('safe areas', () => {
    it("keeps the page and a layer fixed at the window's edges clear of a notch and the home indicator", async () => {
        const body = declarations(css, 'body', '@layer base');
        expect(body.get('padding-left')).toBe('env(safe-area-inset-left)');
        expect(body.get('padding-right')).toBe('env(safe-area-inset-right)');
        const layer = declarations(await stylesheet(['safe-area-pad']), '.safe-area-pad');
        expect(layer.get('padding')).toBe(
            'env(safe-area-inset-top) env(safe-area-inset-right) env(safe-area-inset-bottom) env(safe-area-inset-left)',
        );
    });
});

describe('toasts', () => {
    it('narrow to the room that a side panel leaves beside it', () => {
        expect(light.get('--toast-max-width')).toBe(
            'min(var(--container-sm), 100% - var(--toast-offset-end) - calc(var(--spacing) * 4))',
        );
    });
});

describe('sticky layers', () => {
    it('scrolls a focused control clear of the top bar, the section links and the action bar (UX-006, UX-019)', () => {
        expect(light.get('--sticky-offset')).toBe('var(--topbar-height)');
        expect(light.get('scroll-padding-block')).toBe(
            'calc(var(--sticky-offset) + 0.5rem) calc(var(--sticky-offset-bottom) + 0.5rem)',
        );
        expect(declarations(css, ':root:has([data-section-links])').get('--sticky-offset')).toBe(
            'calc(var(--topbar-height) + var(--section-links-height))',
        );
        const withoutTopbar = ':root:has([data-halogen-layout][data-without-topbar])';
        expect(declarations(css, withoutTopbar).get('--topbar-height')).toBe('0px');
        expect(declarations(css, ':root:has([data-sticky-action-bar])').get('--sticky-offset-bottom')).toContain(
            'var(--control-h)',
        );
    });

    it("draws the action bar's hairline and colour only while it sticks, from side to side of its frame", async () => {
        const built = await stylesheet(['sticky-action-bar', 'sticky-action-bar-frame']);
        const bar = declarations(built, '.sticky-action-bar');
        expect(bar.get('position')).toBe('sticky');
        expect(bar.has('background-color')).toBe(false);
        expect(bar.has('border-top-color')).toBe(false);
        const stuck = declarations(built, '.sticky-action-bar[data-stuck]::before');
        expect(stuck.get('border-top-color')).toBe('var(--border)');
        expect(stuck.get('background-color')).toBe('var(--background)');
        expect(stuck.get('inset-inline')).toBe(
            'calc(var(--sticky-action-bar-bleed-start, var(--page-padding)) * -1) calc(var(--sticky-action-bar-bleed-end, var(--page-padding)) * -1)',
        );
        const frame = declarations(built, '.sticky-action-bar-frame');
        expect(frame.get('--sticky-action-bar-bleed-start')).toBe('100vw');
        expect(frame.get('overflow-x')).toBe('clip');
        const besideColumn = "[data-halogen-sub-navigation='start'] [data-sticky-action-bar]";
        expect(
            declarations(built, besideColumn, '@media (width >= 64rem)').get('--sticky-action-bar-bleed-start'),
        ).toBe('var(--region-gap)');
    });

    it("keeps a banner's actions on its text's row while the row holds them, whatever its container (UX-084)", async () => {
        const built = await stylesheet(['status-banner']);
        expect(declarations(built, '.status-banner').get('flex-wrap')).toBe('wrap');
        expect(built).not.toContain('@container');
    });
});
