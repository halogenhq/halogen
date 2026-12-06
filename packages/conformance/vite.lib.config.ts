import dts from 'unplugin-dts/vite';
import { defineConfig } from 'vite';
import pkg from './package.json' with { type: 'json' };

// The library build of `@halogenhq/conformance`, into `dist/`: the suites, and the element fixtures as
// `@halogenhq/conformance/elements`. The suites read the corpus from the package's `corpus/` as they run, under Vitest
// in Node, and import the renderer's test framework, Testing Library, axe, Inertia and core from beside the package.
const external = [...Object.keys(pkg.peerDependencies), ...Object.keys(pkg.dependencies)];

export default defineConfig({
    publicDir: false,
    plugins: [dts({ tsconfigPath: './tsconfig.json', entryRoot: '.', include: ['src', 'elements'] })],
    build: {
        outDir: 'dist',
        emptyOutDir: true,
        lib: { entry: { index: 'src/index.ts', elements: 'elements/index.ts' }, formats: ['es'] },
        rolldownOptions: {
            external: (id) =>
                id.startsWith('node:') ||
                external.some((dependency) => id === dependency || id.startsWith(`${dependency}/`)),
        },
    },
});
