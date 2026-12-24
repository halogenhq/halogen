import { readFileSync } from 'node:fs';
import { expect, test } from 'vitest';
import config from '../vite.config';

const read = (path: string) => readFileSync(new URL(path, import.meta.url), 'utf8');

// A host's compiled component imports these by bare specifier, so one that the import map lacks fails to load.
const { exports } = JSON.parse(read('../../../node_modules/svelte/package.json')) as { exports: object };
const internals = Object.keys(exports)
    .filter((path) => path.startsWith('./internal/') && path !== './internal/server')
    .map((path) => path.replace('.', 'svelte'));

test("the bundle has an entry for each module of Svelte's that its compiler may import", () => {
    expect(internals).toContain('svelte/internal/client');
    expect(Object.values(config.build!.rolldownOptions!.input!)).toEqual(expect.arrayContaining(internals));
});

test.each(['rust/halogen-svelte/src/lib.rs', 'go/svelte/svelte.go', 'php/svelte/src/Svelte.php'])(
    '%s shares each of them',
    (path) => {
        const source = read(`../../../${path}`);
        expect(internals.filter((module) => !new RegExp(`["']${module}["']`).test(source))).toEqual([]);
    },
);
