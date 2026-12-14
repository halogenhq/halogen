import { readFileSync } from 'node:fs';
import { compile } from 'tailwindcss';
import { expect, it } from 'vitest';

const pattern = (name: string) => readFileSync(new URL(`../css/patterns/${name}.css`, import.meta.url), 'utf8');

const utility = (css: string, name: string) => new RegExp(`@utility ${name} \\{([^}]*)`).exec(css)?.[1] ?? '';

async function compiled(name: string, candidate: string) {
    const theme = readFileSync(new URL(import.meta.resolve('tailwindcss/theme.css')), 'utf8');
    const styles = await compile(`${theme}\n${pattern(name)}\n@tailwind utilities;`);
    return styles.build([candidate]);
}

// A second frame in the text's colour inside the pressed fill read as a focus ring.
it('marks the pressed segment by its fill, and inside its edge only where forced colours drop the fill', async () => {
    const css = await compiled('fields', 'data-pressed:selected-segment');
    expect(css).toContain('[data-pressed]');
    expect(css).not.toContain('inset 0 0 0 2px');
    expect(css).toMatch(
        /@media \(forced-colors: active\) \{[^{}]*\[data-pressed\] \{\s*outline: 2px solid;\s*outline-offset: -4px;/,
    );
});

// P72 audit 1: the filters' count is quiet text, not a filled primary mark.
it("draws the filters' count as muted text", () => {
    const count = utility(pattern('filter-trigger'), 'filter-count');
    expect(count).toContain('color: var(--muted-foreground);');
    expect(count).not.toMatch(/background|border-radius|--primary/);
});

// A stacked fused group kept the form's field gap, so its city read as a stray field without a label.
it("stacks a narrow fused group's controls closer than the form's fields", async () => {
    const css = await compiled('fused-group', 'fused-group');
    const narrow = css.slice(css.indexOf('@container fused-group (width < 20rem)'));
    expect(narrow.slice(0, narrow.indexOf('@container fused-group (width >= 20rem)'))).toContain(
        'row-gap: calc(var(--spacing) * 2);',
    );
});

// P72: a table repeater's time select kept its own width while the controls beside it filled their columns.
it("fills a table repeater's cell with its select, over a width that the select's kind sets as important", async () => {
    const css = await compiled('fields', 'fields-fill');
    expect(css).toMatch(/\.fields-fill \[data-slot='select-trigger'\] \{\s*min-width: 100%;/);
});
