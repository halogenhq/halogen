import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { CHART_PALETTE, chartColor, COLOR_CLASSES, colorClass } from './color-map';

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

    it("gives a chart's series its colour's mark, or else the palette's next in turn", () => {
        expect(chartColor('success', 3)).toBe('var(--success)');
        expect(chartColor(null, 1)).toBe(CHART_PALETTE[1]);
        expect(chartColor(undefined, CHART_PALETTE.length)).toBe(CHART_PALETTE[0]);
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
