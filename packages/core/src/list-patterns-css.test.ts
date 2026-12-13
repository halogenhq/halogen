import { readFileSync } from 'node:fs';
import { expect, it } from 'vitest';

const pattern = (name: string) => readFileSync(new URL(`../css/patterns/${name}.css`, import.meta.url), 'utf8');

const utility = (css: string, name: string) => new RegExp(`@utility ${name} \\{([^}]*)`).exec(css)?.[1] ?? '';

// P72 audit 7: a status is a small rounded rectangle, never a pill, drawn whole by the pattern.
it('draws a status badge as a small rounded rectangle', () => {
    const badge = utility(pattern('status-badge'), 'status-badge');
    expect(badge).toContain('border-radius: var(--radius-sm);');
    expect(badge).toContain('height: 1.25rem;');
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
