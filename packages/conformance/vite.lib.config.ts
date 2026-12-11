import dts from 'unplugin-dts/vite';
import { defineConfig } from 'vite';
import pkg from './package.json' with { type: 'json' };

// The library build of `@halogenhq/conformance`, into `dist/`: the renderer's suites, with the schema corpus of
// `conformance/corpus` bundled in, the element fixtures as `@halogenhq/conformance/elements`, and a plugin's suite as
// `@halogenhq/conformance/plugin`, which leaves the corpus out. The suites run under Vitest in Node, and import the
// test framework, Testing Library, axe, Inertia and core from beside the package.
const external = [...Object.keys(pkg.peerDependencies), ...Object.keys(pkg.dependencies)];

export default defineConfig({
    publicDir: false,
    plugins: [dts({ tsconfigPath: './tsconfig.json', entryRoot: '.', include: ['src', 'elements'] })],
    build: {
        outDir: 'dist',
        emptyOutDir: true,
        lib: {
            entry: { index: 'src/index.ts', elements: 'elements/index.ts', plugin: 'src/plugin.ts' },
            formats: ['es'],
        },
        rolldownOptions: {
            external: (id) =>
                id.startsWith('node:') ||
                external.some((dependency) => id === dependency || id.startsWith(`${dependency}/`)),
        },
    },
});
