import { describe, expect, it } from 'vitest';
import type { Color } from './contract.gen';
import { CHART_PALETTE, chartColor, colorClass, isColor, isCustomColor, textColor } from './color-map';
import { stylesheet } from '../test/stylesheet';

const BUILTIN = ['primary', 'gray', 'success', 'warning', 'danger', 'info'] as const;
const ROLES: Parameters<typeof colorClass>[1][] = [
    'text',
    'solidText',
    'subtle',
    'tint',
    'tintOver',
    'surface',
    'floating',
    'event',
    'mark',
    'solid',
    'outline',
    'pressed',
    'checked',
    'unchecked',
];

describe('the colour map', () => {
    it('draws every role of a built-in colour from its tone, with the class that binds the tone', () => {
        for (const color of BUILTIN) {
            for (const role of ROLES) {
                const classes = colorClass(color, role).split(' ');
                expect(classes.at(-1), `${color} ${role}`).toBe(`color-${color}`);
            }
        }
        expect(colorClass('danger', 'subtle')).toBe(
            'bg-(--tone)/10 text-(--tone-text) dark:bg-(--tone)/20 color-danger',
        );
    });

    it('compiles every role to utilities over the tone variables', async () => {
        const names = new Set(ROLES.flatMap((role) => colorClass('primary', role).split(' ').slice(0, -1)));
        // A name without a utility adds nothing, so each compiles alone.
        for (const name of names) {
            expect(await stylesheet([name]), name).toMatch(
                name === 'bg-linear-to-r' ? /linear-gradient/ : /var\(--tone(-[a-z]+)?\)/,
            );
        }
    });

    it('takes coloured text from the tone text, which holds 4.5:1 where the solid holds only 3:1', () => {
        for (const color of BUILTIN) {
            expect(colorClass(color, 'text')).toBe(`text-(--tone-text) color-${color}`);
            // Gray's tint is the registry's secondary, whose text is its own.
            if (color === 'gray') continue;
            expect(colorClass(color, 'subtle')).toContain('text-(--tone-text)');
            expect(colorClass(color, 'surface')).toContain('text-(--tone-text)');
            expect(colorClass(color, 'floating')).toContain('text-(--tone-text)');
        }
    });

    it('fills a pressed toggle as a button in its colour', () => {
        const classes = colorClass('info', 'pressed').split(' ');
        expect(classes).toContain('data-pressed:bg-(--tone)');
        expect(classes).toContain('data-pressed:text-(--tone-foreground)');
    });

    // The registry gives an unchecked switch a dark fill of its own.
    it("keeps an unchecked switch's colour in dark mode", () => {
        expect(colorClass('danger', 'unchecked').split(' ')).toContain('dark:data-unchecked:bg-(--tone)');
    });

    // The registry's outline variant sets its own dark border and hover, which a light-only boundary loses to.
    it("keeps an outlined control's boundary and hover in its colour in dark mode", () => {
        expect(colorClass('danger', 'outline').split(' ')).toEqual(
            expect.arrayContaining(['dark:border-(--tone)/50', 'dark:hover:bg-(--tone)/20']),
        );
    });

    it("tints a calendar's record strongly in a colour of its own, and lightly in the primary, which may be ink", () => {
        expect(colorClass('custom:brand', 'event').split(' ')).toContain('bg-(--tone)/30');
        expect(colorClass('primary', 'event').split(' ')).toContain('bg-(--tone)/10');
    });

    it("keeps a gray surface's hairline and an unchecked gray track's input boundary", () => {
        expect(colorClass('gray', 'surface')).toBe('border-border bg-muted text-foreground color-gray');
        expect(colorClass('gray', 'unchecked')).toBe('data-unchecked:bg-input color-gray');
        expect(colorClass('danger', 'surface')).toContain('border-(--tone)/30');
    });

    it("gives a chart's series its colour's mark, or else the palette's next in turn", () => {
        expect(chartColor('success', 3)).toBe('var(--success)');
        expect(chartColor('primary', 0)).toBe('var(--chart-1)');
        expect(chartColor('warning', 0)).toBe('var(--chart-3)');
        expect(chartColor(null, 1)).toBe(CHART_PALETTE[1]);
        expect(chartColor(undefined, CHART_PALETTE.length)).toBe(CHART_PALETTE[0]);
    });

    it("draws a registered colour from the tone that its class binds to the colour's tokens", () => {
        expect(colorClass('custom:brand-accent', 'subtle')).toBe(
            'bg-(--tone)/10 text-(--tone-text) dark:bg-(--tone)/20 custom-color-brand-accent',
        );
        expect(colorClass('custom:teal', 'solid')).toBe(
            'bg-(--tone) text-(--tone-foreground) hover:bg-(--tone)/80 custom-color-teal',
        );
        expect(chartColor('custom:teal', 2)).toBe('var(--custom-teal)');
        expect(isCustomColor('custom:teal')).toBe(true);
        expect(isCustomColor('primary')).toBe(false);
    });

    it('takes the six colours and a registered kebab-case name, and nothing else', () => {
        for (const color of [...BUILTIN, 'custom:teal', 'custom:brand-2'] as Color[]) {
            expect(isColor(color), color).toBe(true);
        }
        for (const value of ['teal', 'custom:', 'custom:Teal', 'custom:brand--accent', 'toString', 42, null]) {
            expect(isColor(value), String(value)).toBe(false);
        }
    });
});

it('draws a text in its color, or as muted text without one', () => {
    expect(textColor('danger')).toBe(colorClass('danger', 'text'));
    expect(textColor(null)).toBe('text-muted-foreground');
});
