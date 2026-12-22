import { describe, expect, it } from 'vitest';
import type { Color } from './contract.gen';
import { CHART_PALETTE, chartColor, colorClass, isColor, isCustomColor } from './color-map';
import { stylesheet } from '../test/stylesheet';

const BUILTIN = ['primary', 'gray', 'success', 'warning', 'danger', 'info'] as const;
const ROLES: Parameters<typeof colorClass>[1][] = [
    'text',
    'solidText',
    'subtle',
    'tint',
    'surface',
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
        expect(colorClass('danger', 'subtle')).toBe('bg-(--tone-subtle) text-(--tone-text) color-danger');
    });

    it('compiles every role to utilities over the tone variables', async () => {
        const names = new Set(ROLES.flatMap((role) => colorClass('primary', role).split(' ').slice(0, -1)));
        // A name without a utility adds nothing, so each compiles alone.
        for (const name of names) {
            expect(await stylesheet([name]), name).toMatch(/var\(--tone(-[a-z]+)?\)/);
        }
    });

    it('takes coloured text from the tone text, which holds 4.5:1 where the solid holds only 3:1', () => {
        for (const color of BUILTIN) {
            expect(colorClass(color, 'text')).toBe(`text-(--tone-text) color-${color}`);
            expect(colorClass(color, 'subtle')).toContain('text-(--tone-text)');
            expect(colorClass(color, 'surface')).toContain('text-(--tone-text)');
        }
    });

    // The registry gives an unchecked switch a dark fill of its own.
    it("keeps an unchecked switch's colour in dark mode", () => {
        expect(colorClass('danger', 'unchecked').split(' ')).toContain('dark:data-unchecked:bg-(--tone)');
    });

    // A button's border is transparent and its fill stops inside it, so a solid that left it out would draw 2 px smaller
    // than an outlined control beside it.
    it('paints a filled control to its edge, its border the solid and its hover', () => {
        expect(colorClass('success', 'solid').split(' ')).toEqual(
            expect.arrayContaining(['border-(--tone)', 'bg-(--tone)', 'hover:border-(--tone-hover)']),
        );
    });

    // The registry's outline variant sets its own dark border and hover, which a light-only boundary loses to.
    it("keeps an outlined control's boundary and hover in its colour in dark mode", () => {
        expect(colorClass('danger', 'outline').split(' ')).toEqual(
            expect.arrayContaining(['dark:border-(--tone)', 'dark:hover:bg-(--tone-subtle)']),
        );
    });

    it("keeps a gray surface's hairline, an unchecked gray track's input boundary and a warning's stronger border", () => {
        expect(colorClass('gray', 'surface')).toBe('border-border bg-(--tone-subtle) text-(--tone-text) color-gray');
        expect(colorClass('gray', 'unchecked')).toBe('data-unchecked:bg-input color-gray');
        expect(colorClass('warning', 'surface')).toContain('border-(--tone)/40');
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
            'bg-(--tone-subtle) text-(--tone-text) custom-color-brand-accent',
        );
        expect(colorClass('custom:teal', 'solid')).toBe(
            'border-(--tone) bg-(--tone) text-(--tone-foreground) hover:border-(--tone-hover) hover:bg-(--tone-hover) custom-color-teal',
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
