import dts from 'unplugin-dts/vite';
import { defineConfig } from 'vite';
import pkg from './package.json' with { type: 'json' };

// The library build of `@halogenhq/conformance`, into `dist/`: the renderer's suites, with the schema corpus of
// `conformance/corpus` bundled in, the element fixtures as `@halogenhq/conformance/elements`, a plugin's suite as
// `@halogenhq/conformance/plugin`, which leaves the corpus out, and the scenes' types with `sceneKind` as
// `@halogenhq/conformance/scene`, which a binding's page imports without the suites. The suites run under Vitest in
// Node, and import the test framework, Testing Library, axe, Inertia and core from beside the package.
const external = [...Object.keys(pkg.peerDependencies), ...Object.keys(pkg.dependencies)];

export default defineConfig({
    publicDir: false,
    plugins: [
        dts({
            tsconfigPath: './tsconfig.json',
            entryRoot: '.',
            include: ['src', 'elements'],
            exclude: ['src/**/*.test.*'],
        }),
    ],
    build: {
        outDir: 'dist',
        emptyOutDir: true,
        lib: {
            entry: {
                index: 'src/index.ts',
                elements: 'elements/index.ts',
                plugin: 'src/plugin.ts',
                scene: 'src/scene.ts',
            },
            formats: ['es'],
        },
        rolldownOptions: {
            external: (id) =>
                id.startsWith('node:') ||
                external.some((dependency) => id === dependency || id.startsWith(`${dependency}/`)),
        },
    },
});
