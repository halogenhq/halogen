import { readFileSync } from 'node:fs';
import { compile } from 'tailwindcss';
import { expect, it } from 'vitest';

async function compiled(candidates: string[]) {
    const theme = readFileSync(new URL(import.meta.resolve('tailwindcss/theme.css')), 'utf8');
    const pattern = readFileSync(new URL('../css/patterns/page-header.css', import.meta.url), 'utf8');
    const styles = await compile(`${theme}\n${pattern}\n@tailwind utilities;`);
    return styles.build(candidates);
}

const rule = (css: string, selector: string) => css.slice(css.indexOf(`${selector} {`)).split(/\n {2}\.|\n\}/)[0];

// A tall actions block or a two-line description no longer pulls the title down to its last row.
it("tops the title's row and centres the actions on the title's first line", async () => {
    const css = await compiled(['page-header-row', 'page-header-actions']);
    const row = rule(css, '.page-header-row');
    expect(row).toContain('align-items: flex-start;');
    expect(row).not.toContain('flex-end');
    const actions = rule(css, '.page-header-actions');
    expect(actions).toContain('align-items: center;');
    expect(actions).toContain('min-height: var(--text-xl--line-height);');
    expect(actions).toContain('min-height: var(--text-page-title--line-height);');
});

it("keeps a description's last word off a line of its own", async () => {
    expect(rule(await compiled(['page-description']), '.page-description')).toContain('text-wrap: pretty;');
});

it('takes no gap of the row for actions that the user may run none of', async () => {
    const css = await compiled(['page-header-actions']);
    expect(css).toMatch(/\.page-header-actions \{[\s\S]*?&:empty \{\s*display: none;/);
});
