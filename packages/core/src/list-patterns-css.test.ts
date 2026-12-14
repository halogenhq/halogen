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

// P72 audit 7: a status is a small rounded rectangle, never a pill, drawn whole by the pattern.
it('draws a status badge as a small rounded rectangle', async () => {
    const css = await compiled('status-badge', 'status-badge');
    const badge = css.slice(css.indexOf('.status-badge {'));
    expect(badge).toContain('border-radius: var(--radius-sm);');
    expect(css).toContain('--spacing: 0.25rem;');
    expect(badge).toContain('height: calc(var(--spacing) * 5);');
    expect(badge).toContain('font-size: var(--text-small);');
    expect(badge).not.toContain('9999px');
});

// P72 audit 1: the filters' count is quiet text, not a filled primary mark.
it("draws the filters' count as muted text", () => {
    const count = utility(pattern('filter-trigger'), 'filter-count');
    expect(count).toContain('color: var(--muted-foreground);');
    expect(count).not.toMatch(/background|border-radius|--primary/);
});

// P72 audit 3: the bar is one control high, as the toolbar it replaces, so selecting a row moves nothing.
it("keeps the selection bar's edge inside its control height", () => {
    const bar = utility(pattern('selection-bar'), 'selection-bar');
    expect(bar).toContain('min-height: var(--control-h);');
    expect(bar).toContain('box-shadow: inset 0 0 0 1px');
    expect(bar).not.toMatch(/(^|\s)border:/);
});

// A line tab's label starts where the content does, and the room it pulls into holds the bar and the focus ring.
it('pulls a row of line tabs back to its first label', async () => {
    const css = await compiled('tab-row', 'tab-row');
    expect(css).toContain('margin-inline-start: calc(-3px - 1px - 0.375rem);');
});

// The selected tab's bar starts where its label does, at the content's edge, rather than in the tab's padding before it.
it("insets a row's tab bar by the tab's padding, over the registry's own inset", async () => {
    const css = await compiled('tab-row', 'tab-row');
    expect(css).toMatch(
        /& \[data-slot='tabs-tab'\]\[data-orientation='horizontal'\]::after \{\s*inset-inline: 0\.375rem;/,
    );
});

// Its controls are the small height, and the padding is what that leaves of a control's, at every pointer: a coarse
// one drew 44 px controls in a 48 px bar, which moved the list as a row was selected.
it("pads the selection bar's controls off its edge to one control's height", () => {
    const bar = utility(pattern('selection-bar'), 'selection-bar');
    expect(bar).toContain('padding-block: calc((var(--control-h) - var(--control-h-sm)) / 2);');
    expect(bar).toContain('padding-inline-end: calc((var(--control-h) - var(--control-h-sm)) / 2);');
    expect(bar).toMatch(
        /@media \(pointer: coarse\) \{\s*--control-h-sm: calc\(var\(--control-h\) - var\(--spacing\) \* 2\);/,
    );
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
