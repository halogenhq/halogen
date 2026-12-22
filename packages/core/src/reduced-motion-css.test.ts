import { readFileSync } from 'node:fs';
import { compile } from 'tailwindcss';
import { expect, it } from 'vitest';

it('stops every pulse under reduced motion', async () => {
    const theme = readFileSync(new URL(import.meta.resolve('tailwindcss/theme.css')), 'utf8');
    const preset = readFileSync(new URL('../css/preset.css', import.meta.url), 'utf8').replaceAll(/^@import .*$/gm, '');
    const tokens = readFileSync(new URL('../css/tokens.css', import.meta.url), 'utf8');
    const css = (await compile(`${theme}\n${preset}\n${tokens}\n@tailwind utilities;`)).build(['animate-pulse']);
    expect(css).toContain('animation: var(--animate-pulse);');
    const reduced = css.slice(css.indexOf('@media (prefers-reduced-motion: reduce)'));
    expect(reduced).toMatch(/^[^{]+\{\s*:root \{\s*--animate-pulse: none;/);
});
