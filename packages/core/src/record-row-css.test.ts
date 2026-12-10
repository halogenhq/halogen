import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';

const css = readFileSync(new URL('../css/patterns/record-row.css', import.meta.url), 'utf8');

/** The declarations of the rule whose selector is exactly `selector`. */
function rule(selector: string): string | undefined {
    const start = css.indexOf(`${selector} {`);
    return start === -1 ? undefined : css.slice(start, css.indexOf('}', start));
}

it("draws a focused row's ring on its cells, which pinned cells can't paint over, with no outline on the row", () => {
    expect(css).toContain('outline: none;');
    expect(rule('&:focus-visible > td')).toContain('inset 0 2px var(--color-ring)');
    expect(rule('&:focus-visible > td')).toContain('inset 0 -2px var(--color-ring)');
});

it('closes the ring at the start and the end of the row by the reading direction', () => {
    expect(rule('&:focus-visible > td:first-child')).toContain('inset 2px 2px var(--color-ring)');
    expect(rule('&:focus-visible > td:last-child')).toContain('inset -2px -2px var(--color-ring)');
    expect(rule('&:focus-visible:dir(rtl) > td:first-child')).toContain('inset -2px -2px var(--color-ring)');
    expect(rule('&:focus-visible:dir(rtl) > td:last-child')).toContain('inset 2px 2px var(--color-ring)');
    expect(rule('&:focus-visible > td:first-child:last-child')).toContain('inset -2px -2px var(--color-ring)');
});
