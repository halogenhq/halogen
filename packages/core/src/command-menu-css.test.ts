import { readFileSync } from 'node:fs';
import { compile } from 'tailwindcss';
import { expect, it } from 'vitest';

it("highlights a command and draws its key hints on the menus' accent rather than the inset tone", async () => {
    const theme = readFileSync(new URL(import.meta.resolve('tailwindcss/theme.css')), 'utf8');
    const pattern = readFileSync(new URL('../css/patterns/command-menu.css', import.meta.url), 'utf8');
    const css = (await compile(`${theme}\n${pattern}\n@tailwind utilities;`)).build(['command-menu']);
    expect(css).toContain(".command-menu [data-slot='command-item'][data-highlighted]");
    expect(css).toContain(".command-menu [data-slot='kbd']");
    expect(css).toContain('background-color: var(--accent);');
    expect(css).not.toContain('--muted');
});
