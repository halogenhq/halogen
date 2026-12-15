import { readFile } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { compile, Polyfills } from 'tailwindcss';

const base = fileURLToPath(new URL('../css', import.meta.url));

// A renderer's stylesheet as Tailwind compiles it, with the utilities that `candidates` name and without the fallbacks
// for older browsers. With `static`, it declares each of the preset's theme variables, whether a rule reads it or not.
export async function stylesheet(candidates: string[] = [], theme?: 'static'): Promise<string> {
    const source = [
        "@import 'tailwindcss/theme.css';",
        `@import './preset.css'${theme ? ` theme(${theme})` : ''};`,
        "@import './tokens.css';",
        '@tailwind utilities;',
    ].join('\n');
    const { build } = await compile(source, { base, polyfills: Polyfills.None, loadStylesheet });
    return build(candidates);
}

async function loadStylesheet(id: string, from: string) {
    // It exports its styles under a condition that Node doesn't resolve, and no test reads its animations.
    if (id === 'tw-animate-css') return { path: id, base: from, content: '' };
    const path = id.startsWith('.') ? resolve(from, id) : fileURLToPath(import.meta.resolve(id));
    return { path, base: dirname(path), content: await readFile(path, 'utf8') };
}

// What the compiled stylesheet, which has a line for each declaration, declares for `selector`: at the top, or directly
// in the at-rule `query`. A nested rule counts under the selector that it resolves to, and the last declaration of a
// property wins.
export function declarations(css: string, selector: string, query?: string): Map<string, string> {
    const values = new Map<string, string>();
    const scope: { selector: string; query?: string }[] = [];
    for (const line of css.split('\n').map((text) => text.trim())) {
        const parent = scope.at(-1) ?? { selector: '' };
        if (line.endsWith(' {')) {
            const head = line.slice(0, -' {'.length);
            scope.push(
                head.startsWith('@')
                    ? { ...parent, query: head }
                    : { ...parent, selector: head.replaceAll('&', parent.selector) },
            );
        } else if (line === '}') {
            scope.pop();
        } else if (parent.selector === selector && parent.query === query) {
            const colon = line.indexOf(': ');
            values.set(line.slice(0, colon), line.slice(colon + 2, -1));
        }
    }
    if (!values.size) throw new Error(`The stylesheet has no \`${selector}\` rule${query ? ` in \`${query}\`` : ''}`);
    return values;
}
