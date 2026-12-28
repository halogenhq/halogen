import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { build } from 'vite';
import { afterEach, expect, it } from 'vitest';

// A host application's layout under this package, where its imports resolve to the workspace's packages.
const host = fileURLToPath(new URL('../.stubs', import.meta.url));

// The build's stub, as the generators fill it.
const values = {
    entry: 'resources/js/halogen-extensions.ts',
    out_dir: 'public/build/halogen-extensions',
    file_name: 'extensions.js',
    external:
        "'@halogenhq/core/registry', 'svelte', 'svelte/internal/client', 'svelte/internal/disclose-version', 'svelte/internal/init-operations', 'svelte/store', '@halogenhq/svelte'",
    build_script: 'build:halogen',
    watch_script: 'watch:halogen',
};
const config = Object.entries(values).reduce(
    (text, [key, value]) => text.replaceAll(`{{ ${key} }}`, value),
    readFileSync(new URL('../stubs/extensions.vite.config.stub', import.meta.url), 'utf8'),
);

afterEach(() => rmSync(host, { recursive: true, force: true }));

it('builds a component that imports a CommonJS library, which loads without Node', { timeout: 60_000 }, async () => {
    const files = {
        'package.json': '{ "private": true, "type": "module" }',
        'vite.halogen.config.ts': config,
        'node_modules/exchange-rates/package.json': '{ "name": "exchange-rates", "main": "index.js" }',
        'node_modules/exchange-rates/index.js':
            "const { writable } = require('svelte/store');\n" +
            "if (process.env.NODE_ENV !== 'production') throw new Error('A build for development.');\n" +
            'module.exports = { rates: writable([]) };\n',
        'resources/js/halogen/components/rates.svelte':
            "<script>\n    import { rates } from 'exchange-rates';\n</script>\n\n<b>{$rates.length}</b>\n\n<style>\n    b { color: red; }\n</style>\n",
        'resources/js/halogen-extensions.ts': "export { default } from './halogen/components/rates.svelte';\n",
    };
    for (const [file, text] of Object.entries(files)) {
        const target = path.join(host, file);
        mkdirSync(path.dirname(target), { recursive: true });
        writeFileSync(target, text);
    }
    await build({ root: host, configFile: path.join(host, 'vite.halogen.config.ts'), logLevel: 'silent' });
    expect(readFileSync(path.join(host, 'public/build/halogen-extensions/style.css'), 'utf8')).toContain('color');

    // Svelte takes the page's window as it loads.
    const load = `
        const { JSDOM } = await import('jsdom');
        const { window } = new JSDOM();
        const { document, Element, Node, Text } = window;
        Object.assign(globalThis, { window, document, Element, Node, Text });
        const { log } = console;
        delete globalThis.process;
        log(typeof (await import('./public/build/halogen-extensions/extensions.js')).default);
    `;
    const node = ['--conditions=browser', '--input-type=module', '--eval', load];
    expect(execFileSync(process.execPath, node, { cwd: host, encoding: 'utf8' })).toBe('function\n');
});
