import { readFileSync } from 'node:fs';
import { compile } from 'tailwindcss';
import { expect, it } from 'vitest';

it("insets the guest pages' card by a section's padding, over the registry card's own", async () => {
    const theme = readFileSync(new URL(import.meta.resolve('tailwindcss/theme.css')), 'utf8');
    const pattern = readFileSync(new URL('../css/patterns/auth-card.css', import.meta.url), 'utf8');
    const styles = await compile(`${theme}\n${pattern}\n@tailwind utilities;`);
    const css = styles.build(['auth-card', '[--card-spacing:--spacing(4)]']);
    const rule = css.slice(css.indexOf(".auth-card[data-slot='card'] {")).split('}')[0];
    expect(rule).toContain('--card-spacing: var(--section-padding);');
});
