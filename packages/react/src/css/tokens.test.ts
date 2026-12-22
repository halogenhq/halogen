import themeContract from '../../../core/css/theme-contract.json';
import tailwindcss from '@tailwindcss/vite';
import { readdirSync, readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { build, type Rolldown } from 'vite';
import { expect, it } from 'vitest';

const src = fileURLToPath(new URL('..', import.meta.url));
const core = fileURLToPath(new URL('../../../core/src/', import.meta.url));

// A host's own part takes these through their utilities, and both backends' root views size the sidebar by its two
// before the renderer runs.
const READ_ELSEWHERE = [
    '--layer-overlay',
    '--sidebar-primary-foreground',
    '--sidebar-width-open',
    '--sidebar-width-rail',
];

it('reads every token of the theme contract, so that a theme sets none in vain', async () => {
    const { output } = (await build({
        configFile: false,
        logLevel: 'error',
        plugins: [tailwindcss()],
        build: { write: false, minify: false, rolldownOptions: { input: `${src}css/app.css` } },
    })) as Rolldown.RolldownOutput;
    const css = output.map((file) => (file.type === 'asset' ? String(file.source) : '')).join('\n');
    const scripts = [src, core].flatMap((directory) =>
        readdirSync(directory, { recursive: true, encoding: 'utf8' })
            .filter((file) => /\.tsx?$/.test(file) && !file.includes('.test.'))
            .map((file) => readFileSync(directory + file, 'utf8')),
    );
    const read = new Set([css, ...scripts].flatMap((text) => text.match(/(?<=\()--[\w-]+/g) ?? []));

    const { tokens } = Object.values(themeContract).at(-1)!;
    expect(tokens.filter((token) => !read.has(token) && !READ_ELSEWHERE.includes(token))).toEqual([]);
});
