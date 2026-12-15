import { expect, it } from 'vitest';
import { declarations, stylesheet } from '../test/stylesheet';

// A second frame in the text's colour inside the pressed fill read as a focus ring.
it('marks the pressed segment by its fill, and inside its edge only where forced colours drop the fill', async () => {
    const css = await stylesheet(['data-pressed:selected-segment']);
    const segment = '.data-pressed\\:selected-segment[data-pressed]';
    const outline = declarations(css, segment, '@media (forced-colors: active)');
    expect(outline.get('outline')).toBe('2px solid');
    expect(outline.get('outline-offset')).toBe('-4px');
    expect(() => declarations(css, segment)).toThrow('has no');
});

// A stacked fused group kept the form's field gap, so its city read as a stray field without a label.
it("stacks a narrow fused group's controls closer than the form's fields", async () => {
    const grid = declarations(
        await stylesheet(['fused-group']),
        ".fused-group [data-slot='grid']",
        '@container fused-group (width < 20rem)',
    );
    expect(grid.get('row-gap')).toBe('calc(var(--spacing) * 2)');
});

// P72: a table repeater's time select kept its own width while the controls beside it filled their columns.
it("fills a table repeater's cell with its select, over a width that the select's kind sets as important", async () => {
    const select = declarations(await stylesheet(['fields-fill']), ".fields-fill [data-slot='select-trigger']");
    expect(select.get('min-width')).toBe('100%');
});
