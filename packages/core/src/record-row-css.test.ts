import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';

const css = readFileSync(new URL('../css/patterns/record-row.css', import.meta.url), 'utf8');

function rule(selector: string): string | undefined {
    const start = css.indexOf(`${selector} {`);
    return start === -1 ? undefined : css.slice(start, css.indexOf('}', start));
}

// keyboard.spec.ts measures the ring's start and end in a left-to-right list.
it("draws a focused row's ring on its cells, closed by the reading direction, with no outline on the row", () => {
    expect(css).toContain('outline: none;');
    expect(rule('&:focus-visible > td')).toContain('inset 0 2px var(--color-ring)');
    expect(rule('&:focus-visible > td')).toContain('inset 0 -2px var(--color-ring)');
    expect(rule('&:focus-visible:dir(rtl) > td:first-child')).toContain('inset -2px -2px var(--color-ring)');
    expect(rule('&:focus-visible:dir(rtl) > td:last-child')).toContain('inset 2px 2px var(--color-ring)');
    expect(rule('&:focus-visible > td:first-child:last-child')).toContain('inset -2px -2px var(--color-ring)');
});
