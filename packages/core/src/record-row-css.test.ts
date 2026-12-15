import { expect, it } from 'vitest';
import { declarations, stylesheet } from '../test/stylesheet';

// keyboard.spec.ts measures the ring's start and end in a left-to-right list.
it("draws a focused row's ring on its cells, closed by the reading direction, with no outline on the row", async () => {
    const css = await stylesheet(['record-row']);
    const ring = (cell: string) => declarations(css, `.record-row:focus-visible${cell}`).get('box-shadow');
    expect(declarations(css, '.record-row').get('outline')).toBe('none');
    expect(ring(' > td')).toBe('inset 0 2px var(--color-ring), inset 0 -2px var(--color-ring)');
    expect(ring(':dir(rtl) > td:first-child')).toContain('inset -2px -2px var(--color-ring)');
    expect(ring(':dir(rtl) > td:last-child')).toContain('inset 2px 2px var(--color-ring)');
    expect(ring(' > td:first-child:last-child')).toContain('inset -2px -2px var(--color-ring)');
});
