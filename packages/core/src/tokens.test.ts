import { oklch, parse, rgb, wcagContrast, type Rgb } from 'culori';
import { describe, expect, it } from 'vitest';
import contrastRules from '../css/contrast.json';
import clients from '../test/mcp-clients.json';
import { declarations, stylesheet } from '../test/stylesheet';
import { CLIENT_TOKENS } from './mcp-screen';

const css = await stylesheet();

const light = declarations(css, ':root');
const dark = new Map([...light, ...declarations(css, '.dark')]);
const densities = {
    comfortable: declarations(css, "[data-halogen-density='comfortable']"),
    compact: declarations(css, "[data-halogen-density='compact']"),
};

function resolve(theme: Map<string, string>, token: string): string {
    const value = theme.get(`--${token}`);
    if (value === undefined) throw new Error(`--${token} isn't defined`);
    const reference = /^var\(--([\w-]+)\)$/.exec(value);
    return reference ? resolve(theme, reference[1]) : value;
}

function contrast(theme: Map<string, string>, foreground: string, background: string): number {
    return translucentContrast(theme, foreground, 1, background);
}

const color = (theme: Map<string, string>, token: string) => {
    const color = rgb(parse(resolve(theme, token)));
    if (!color) throw new Error(`--${token} isn't a CSS color`);
    return color;
};

function over(top: Rgb, alpha: number, below: Rgb): Rgb {
    const opacity = (top.alpha ?? 1) * alpha;
    const mix = (channel: 'r' | 'g' | 'b') => top[channel] * opacity + below[channel] * (1 - opacity);
    return { mode: 'rgb', r: mix('r'), g: mix('g'), b: mix('b') };
}

// Blended in sRGB, as the browser composites it.
function translucentContrast(theme: Map<string, string>, foreground: string, alpha: number, background: string) {
    const below = color(theme, background);
    return wcagContrast(over(color(theme, foreground), alpha, below), below);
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

describe("a card under Claude's variables", () => {
    it.each(['light', 'dark'] as const)('holds what it draws to the same rules in %s mode', (mode) => {
        const variables: Record<string, string> = clients.claude;
        const own = Object.entries(CLIENT_TOKENS).flatMap(([token, variable]) => {
            const [, light, dark] = /^light-dark\((.+), (.+)\)$/.exec(variables[variable] ?? '') ?? [];
            return light ? [[token, mode === 'light' ? light : dark] as const] : [];
        });
        const theme = new Map([...(mode === 'light' ? light : dark), ...own]);
        for (const { ratio, opacity = 1, pairs } of rules.filter((rule) => rule.modes?.includes(mode) ?? true)) {
            for (const [foreground, background] of pairs.filter(([, surface]) => !surface.startsWith('sidebar'))) {
                const measured = translucentContrast(theme, foreground, opacity, background);
                expect(measured, `${foreground} on ${background}`).toBeGreaterThanOrEqual(ratio);
            }
        }
    });
});

describe('more contrast', () => {
    it('holds every boundary at 3:1', () => {
        const media = '@media (prefers-contrast: more)';
        for (const theme of [light, dark]) {
            const strong = new Map([...theme, ...declarations(css, ':root, .dark', media)]);
            for (const boundary of ['input', 'border']) {
                for (const surface of ['background', 'card', 'popover', 'muted']) {
                    expect(contrast(strong, boundary, surface), `${boundary} on ${surface}`).toBeGreaterThanOrEqual(3);
                }
            }
            expect(contrast(strong, 'sidebar-border', 'sidebar')).toBeGreaterThanOrEqual(3);
        }
    });
});

describe('the controls whose boundary alone shows them unchecked', () => {
    it("draw it in the stronger token, where a field's stays soft", () => {
        const controls = "[data-slot='checkbox'], [data-slot='radio'], [data-slot='switch']";
        expect(declarations(css, controls).get('--input')).toBe('var(--control)');
        for (const theme of [light, dark]) expect(contrast(theme, 'input', 'card')).toBeLessThan(3);
    });
});

describe('tints', () => {
    it("hold a colour's text at 4.5:1 on its own tint, 10% in light mode and 20% in dark, as the registry draws them", () => {
        for (const [theme, opacity] of [
            [light, 0.1],
            [dark, 0.2],
        ] as const) {
            for (const token of ['destructive', 'success', 'warning', 'info', 'gray']) {
                for (const surface of ['background', 'card', 'popover']) {
                    const tint = over(color(theme, token), opacity, color(theme, surface));
                    const text = color(theme, token === 'destructive' ? token : `${token}-text`);
                    expect(wcagContrast(text, tint), `${token} on ${surface}`).toBeGreaterThanOrEqual(4.5);
                }
            }
        }
    });
});

describe("a card's own surfaces", () => {
    it("follow the theme's card, muted and accent, so that a theme sets them with those", () => {
        const surfaces = (theme: Map<string, string>) => [theme.get('--card-muted'), theme.get('--card-raised')];
        expect(surfaces(light)).toEqual(['var(--muted)', 'var(--card)']);
        expect(surfaces(dark)).toEqual(['color-mix(in srgb, var(--muted) 50%, var(--card))', 'var(--accent)']);
    });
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
    it("is Tailwind's own spacing unit, its default when comfortable and smaller when compact", () => {
        expect([...densities.comfortable]).toEqual([['--spacing', '0.25rem']]);
        expect([...densities.compact.keys()]).toEqual(['--spacing']);
        expect(rem(densities.compact.get('--spacing')!)).toBeLessThan(0.25);
    });

    it('keeps the smallest button at 21 px, whose hit area reaches 24, and the comfortable unit on a coarse pointer', () => {
        expect(rem(densities.compact.get('--spacing')!) * 6 * 16).toBeGreaterThanOrEqual(21);
        const coarse = declarations(css, "[data-halogen-density='compact']", '@media (pointer: coarse)');
        expect(coarse.get('--spacing')).toBe('0.25rem');
    });

    it('reaches a target of 24 px with a mouse and 44 px on a coarse pointer', async () => {
        const built = await stylesheet(['hit-area']);
        expect(declarations(built, '.hit-area::after').get('inset')).toBe('min(0px, calc((100% - 1.5rem) / 2))');
        expect(declarations(built, '.hit-area::after', '@media (pointer: coarse)').get('inset')).toBe(
            'min(0px, calc((100% - 2.75rem) / 2))',
        );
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

describe('reduced motion', () => {
    it('stands every pulse and spin still', () => {
        const reduced = declarations(css, ':root', '@media (prefers-reduced-motion: reduce)');
        expect(reduced.get('--animate-pulse')).toBe('none');
        expect(reduced.get('--animate-spin')).toBe('none');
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

describe('tones', () => {
    it("bind each built-in colour's class to the colour's tokens", () => {
        for (const color of ['primary', 'gray', 'success', 'warning', 'danger', 'info']) {
            const token = color === 'danger' ? 'destructive' : color;
            const text = color === 'danger' ? token : `${color}-text`;
            const foreground = color === 'danger' ? 'background' : `${color}-foreground`;
            const tones = [
                ['--tone', `var(--${token})`],
                ['--tone-foreground', `var(--${foreground})`],
                ['--tone-text', `var(--${text})`],
            ];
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
        expect(light.get('--sticky-offset')).toBe('var(--header-height)');
        expect(light.get('scroll-padding-block')).toBe(
            'calc(var(--sticky-offset) + 0.5rem) calc(var(--sticky-offset-bottom) + 0.5rem)',
        );
        expect(declarations(css, ':root:has([data-section-links])').get('--sticky-offset')).toBe(
            'calc(var(--header-height) + 2.75rem)',
        );
        const withoutTopbar = ':root:has([data-halogen-layout][data-without-topbar])';
        expect(declarations(css, withoutTopbar).get('--header-height')).toBe('0px');
        expect(
            declarations(css, ':root:has([data-sticky-action-bar], [data-page-actions-bar])').get(
                '--sticky-offset-bottom',
            ),
        ).toContain('4.25rem');
    });

    it('covers what scrolls behind the action bar only while it sticks', async () => {
        const built = await stylesheet(['sticky-action-bar', 'sticky-action-bar-frame']);
        const bar = declarations(built, '.sticky-action-bar');
        expect(bar.get('position')).toBe('sticky');
        expect(bar.has('background-color')).toBe(false);
        const stuck = declarations(built, '.sticky-action-bar[data-stuck]::before');
        expect(stuck.get('background-color')).toBe('var(--background)');
        expect(stuck.get('inset-inline')).toBe('-100vw');
        const frame = declarations(built, '.sticky-action-bar-frame');
        expect(frame.get('overflow-x')).toBe('clip');
    });
});
