import { execFileSync, spawnSync } from 'node:child_process';
import { mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { build } from 'vite';
import { afterEach, expect, it } from 'vitest';

// The stubs, filled as each backend's generators fill them, in a host application's layout under this package, where
// their imports resolve to the workspace's packages.
const root = fileURLToPath(new URL('..', import.meta.url));
const stubs = path.join(root, 'stubs');
const host = path.join(root, '.stubs');

const stub = (file: string) => readFileSync(path.join(stubs, file), 'utf8');

// As both implementations' generators replace each `{{ key }}`.
function fill(text: string, values: Record<string, string>): string {
    return Object.entries(values).reduce((filled, [key, value]) => filled.replaceAll(`{{ ${key} }}`, value), text);
}

const component = { name: 'StockLevel', kebab: 'stock-level' };

// What json2ts writes from the `.schema.json` that the generators write beside a component, with its value's type
// under `$defs`, a string until the host names the column's type.
const schema = `export interface StockLevelProps {
    unit?: string;
}

export type StockLevelValue = string;
`;

// The specifiers that the React renderer's import map resolves, Halogen's and its own.
const external = [
    '@halogenhq/core',
    '@halogenhq/core/registry',
    '@inertiajs/core',
    '@tiptap/core',
    'react',
    'react/jsx-runtime',
    'react-dom',
    '@inertiajs/react',
    '@halogenhq/react',
]
    .map((specifier) => `'${specifier}'`)
    .join(', ');

const files: Record<string, string> = {
    [path.join(host, 'resources/js/halogen/stock-level.schema.d.ts')]: schema,
    [path.join(host, 'resources/js/halogen/components/stock-level-field.tsx')]: fill(
        stub('component.field.tsx.stub'),
        component,
    ),
    [path.join(host, 'resources/js/halogen/components/stock-level-column.tsx')]: fill(
        stub('component.column.tsx.stub'),
        component,
    ),
    [path.join(host, 'resources/js/halogen/components/stock-level-entry.tsx')]: fill(
        stub('component.entry.tsx.stub'),
        component,
    ),
    [path.join(host, 'resources/js/halogen/pages/stock-level.tsx')]: fill(stub('page.custom.tsx.stub'), component),
    [path.join(host, 'vite.halogen.config.ts')]: fill(stub('extensions.vite.config.stub'), {
        entry: 'resources/js/halogen-extensions.ts',
        out_dir: 'public/build/halogen-extensions',
        file_name: 'extensions.js',
        external,
        build_script: 'build:halogen',
        watch_script: 'watch:halogen',
    }),
};

function write(texts: Record<string, string>) {
    for (const [file, text] of Object.entries(texts)) {
        const target = path.resolve(host, file);
        mkdirSync(path.dirname(target), { recursive: true });
        writeFileSync(target, text);
    }
}

afterEach(() => rmSync(host, { recursive: true, force: true }));

// What the compiler says of the files. The renderer's sources, which the field's stub imports, read Inertia's props.
function check() {
    const include = ['resources', 'vite.halogen.config.ts', '../src/types/inertia.d.ts'];
    write({ ...files, 'tsconfig.json': JSON.stringify({ extends: '../tsconfig.json', include }) });
    const { status, stdout } = spawnSync('npx', ['tsc', '--project', host], { cwd: root, encoding: 'utf8' });
    return { status, stdout };
}

it('has a stub of each name that the generators write from', () => {
    expect(readdirSync(stubs).sort()).toEqual([
        'component.column.tsx.stub',
        'component.entry.tsx.stub',
        'component.field.tsx.stub',
        'extensions.vite.config.stub',
        'page.custom.tsx.stub',
        'theme.css.stub',
    ]);
});

it('leaves no placeholder of a stub unfilled', () => {
    const theme = fill(stub('theme.css.stub'), {
        stylesheet: '@halogenhq/react/app.css',
        build: 'npx @tailwindcss/cli -i resources/css/halogen/theme.css -o public/build/halogen/theme.css --minify',
    });
    for (const text of [...Object.values(files), theme]) {
        expect(text).not.toMatch(/\{\{ \w+ \}\}/);
    }
});

it('type-checks each stub as the generators fill it', { timeout: 120_000 }, () => {
    expect(check()).toEqual({ status: 0, stdout: '' });
});

it('builds a component that imports a CommonJS library, which loads without Node', { timeout: 60_000 }, async () => {
    write({
        ...files,
        'package.json': '{ "private": true, "type": "module" }',
        'node_modules/exchange-rates/package.json': '{ "name": "exchange-rates", "main": "index.js" }',
        'node_modules/exchange-rates/index.js':
            "const { useState } = require('react');\n" +
            "if (process.env.NODE_ENV !== 'production') throw new Error('A build for development.');\n" +
            'module.exports = { useRates: () => useState([]) };\n',
        'resources/js/halogen/components/rates.tsx':
            "import { useRates } from 'exchange-rates';\nimport './rates.css';\n" +
            'export default function Rates() {\n    return <p>{useRates()[0].length}</p>;\n}\n',
        'resources/js/halogen/components/rates.css': '.rates { color: red; }\n',
        'resources/js/halogen-extensions.ts': "export { default } from './halogen/components/rates';\n",
    });
    await build({ root: host, configFile: path.join(host, 'vite.halogen.config.ts'), logLevel: 'silent' });
    expect(readFileSync(path.join(host, 'public/build/halogen-extensions/style.css'), 'utf8')).toContain('color');

    // The panel's React has no use for `process`, and Node's copy reads it as it loads.
    const load = `
        await Promise.all([import('react'), import('react/jsx-runtime')]);
        const { log } = console;
        delete globalThis.process;
        log(typeof (await import('./public/build/halogen-extensions/extensions.js')).default);
    `;
    const node = ['--input-type=module', '--eval', load];
    expect(execFileSync(process.execPath, node, { cwd: host, encoding: 'utf8' })).toBe('function\n');
});
