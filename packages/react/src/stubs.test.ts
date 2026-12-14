import { readFileSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import ts from 'typescript';
import { expect, it } from 'vitest';

/*
 * The generator stubs in `stubs/`, which CI copies into each backend's renderer package, filled as the generators fill
 * them and type-checked with the package's compiler options: the components and the page beside the props types that
 * json2ts writes from their `.schema.json`, and the asset module's Vite config with the import map's specifiers left
 * external. The files exist only in the compiler's host, in a host application's layout under this package, so that
 * their imports resolve to the workspace's packages.
 */

const root = fileURLToPath(new URL('..', import.meta.url));
const stubs = path.join(root, 'stubs');
const host = path.join(root, '.stubs');

const stub = (file: string) => readFileSync(path.join(stubs, file), 'utf8');

/** Replaces each `{{ key }}` of `text` with its value, as both editions' generators do. */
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
    'react',
    'react/jsx-runtime',
    'react-dom',
    '@inertiajs/react',
    '@halogenhq/react',
    '@tiptap/core',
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

/** The compiler's diagnostics of `files`, read through a host that serves them beside the package's real files. */
function diagnostics(): string[] {
    const config = ts.readConfigFile(path.join(root, 'tsconfig.json'), ts.sys.readFile);
    const { options } = ts.parseJsonConfigFileContent(config.config, ts.sys, root);
    const compilerHost = ts.createCompilerHost(options);
    const { fileExists, readFile, getSourceFile } = compilerHost;
    // Module resolution skips a relative import whose directory the host says isn't there.
    compilerHost.directoryExists = (directory) =>
        Object.keys(files).some((file) => file.startsWith(`${directory}/`)) || ts.sys.directoryExists(directory);
    compilerHost.fileExists = (file) => file in files || fileExists.call(compilerHost, file);
    compilerHost.readFile = (file) => files[file] ?? readFile.call(compilerHost, file);
    compilerHost.getSourceFile = (file, language, onError, shouldCreate) =>
        file in files
            ? ts.createSourceFile(file, files[file], language, true)
            : getSourceFile.call(compilerHost, file, language, onError, shouldCreate);
    const program = ts.createProgram(Object.keys(files), options, compilerHost);
    return Object.keys(files).flatMap((file) =>
        ts
            .getPreEmitDiagnostics(program, program.getSourceFile(file))
            .map(
                (diagnostic) =>
                    `${path.relative(host, diagnostic.file?.fileName ?? file)}: ${ts.flattenDiagnosticMessageText(diagnostic.messageText, '\n')}`,
            ),
    );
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
    expect(diagnostics()).toEqual([]);
});
