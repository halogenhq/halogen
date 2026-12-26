import { dts } from 'rolldown-plugin-dts';
import { defineConfig } from 'vite';
import pkg from './package.json' with { type: 'json' };

// The library build of `@halogenhq/conformance`, into `dist/`: the renderer's suites, with the schema corpus of
// `conformance/corpus` bundled in, the element fixtures as `@halogenhq/conformance/elements`, a plugin's suite as
// `@halogenhq/conformance/plugin`, which leaves the corpus out, and the scenes' types with `sceneKind` as
// `@halogenhq/conformance/scene`, which a binding's page imports without the suites. The suites run under Vitest in
// Node, and import the test framework, Testing Library, axe, Inertia and core from beside the package.
const external = [...Object.keys(pkg.peerDependencies), ...Object.keys(pkg.dependencies)];

// Bundled, since Node imports JSON with `type: 'json'` alone and the build drops an import's attributes. The package
// pins core's version, so the messages are the ones that its core has.
const catalogs = ['@halogenhq/core/lang/en.json', '@halogenhq/core/lang/vi.json'];

export default defineConfig({
    publicDir: false,
    plugins: [dts({ cwd: import.meta.dirname })],
    // The declarations, which Oxc would strip. The option replaces Vite's own list, which is of JavaScript files.
    oxc: { exclude: [/\.js$/, /\.d\.ts$/] },
    build: {
        outDir: 'dist',
        emptyOutDir: true,
        minify: false,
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
                (!catalogs.includes(id) &&
                    external.some((dependency) => id === dependency || id.startsWith(`${dependency}/`))),
        },
    },
});
