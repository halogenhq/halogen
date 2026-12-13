import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { CHART_PALETTE, chartColor, COLOR_CLASSES, colorClass, isColor, isCustomColor } from './color-map';

const theme = readFileSync(new URL('../css/preset.css', import.meta.url), 'utf8');

describe('the colour map', () => {
    it("draws every class from a colour the theme defines, so that no role names a token that isn't there", () => {
        for (const roles of Object.values(COLOR_CLASSES)) {
            for (const [role, classes] of Object.entries(roles)) {
                const colors = role === 'chart' ? [classes.slice(6, -1)] : classes.split(' ').map(colorOf);
                for (const color of colors) expect(theme, `${role}: ${classes}`).toContain(`--color-${color}:`);
            }
        }
    });

    it('takes coloured text from the `-text` token, which holds 4.5:1 where the solid holds only 3:1', () => {
        for (const roles of Object.values(COLOR_CLASSES)) {
            expect(roles.text).toMatch(/^text-[a-z]+-text$/);
            expect(roles.subtle).toContain('-text');
            expect(roles.surface).toContain('-text');
        }
        expect(colorClass('danger', 'subtle')).toBe('bg-danger-subtle text-danger-text');
    });

    // A button's border is transparent and its fill stops inside it, so a solid that left it out would draw 2 px smaller
    // than an outlined control beside it.
    it('paints a filled control to its edge, its border the solid and its hover', () => {
        for (const [color, roles] of Object.entries(COLOR_CLASSES)) {
            expect(roles.solid.split(' ')).toEqual(
                expect.arrayContaining([
                    `border-${color}`,
                    `bg-${color}`,
                    `hover:border-${color}-hover`,
                    `hover:bg-${color}-hover`,
                ]),
            );
        }
    });

    // The registry's outline variant sets its own dark border and hover, which a light-only boundary loses to.
    it("keeps an outlined control's boundary and hover in its colour in dark mode", () => {
        for (const [color, roles] of Object.entries(COLOR_CLASSES)) {
            expect(roles.outline.split(' ')).toEqual(
                expect.arrayContaining([`dark:border-${color}`, `dark:hover:bg-${color}-subtle`]),
            );
        }
    });

    it("gives a chart's series its colour's mark, or else the palette's next in turn", () => {
        expect(chartColor('success', 3)).toBe('var(--success)');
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
        for (const color of [...Object.keys(COLOR_CLASSES), 'custom:teal', 'custom:brand-2']) {
            expect(isColor(color), color).toBe(true);
        }
        for (const value of ['teal', 'custom:', 'custom:Teal', 'custom:brand--accent', 'toString', 42, null]) {
            expect(isColor(value), String(value)).toBe(false);
        }
    });
});

/** The theme colour that a utility such as `data-checked:bg-primary/30` or `hover:bg-gray-hover` names. */
function colorOf(utility: string): string {
    const base = utility
        .split(':')
        .at(-1)!
        .replace(/\/\d+$/, '');
    return base.replace(/^(text|bg|border)-/, '');
}
