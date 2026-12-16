import { fileURLToPath } from 'node:url';
import { dts } from 'rolldown-plugin-dts';
import { defineConfig } from 'vite';
import pkg from './package.json' with { type: 'json' };

// The library build of `@halogenhq/react` for host code, into `dist/`: `src/index.ts`. The panel's own bundle is
// `vite.config.ts`'s. The host provides React and Inertia, so that its code and the panel share one instance of each,
// and installs the other dependencies beside the package, `@halogenhq/core` among them.
const external = [...Object.keys(pkg.peerDependencies), ...Object.keys(pkg.dependencies)];

export default defineConfig({
    publicDir: false,
    // React's plugin only adds Fast Refresh, and would strip the declarations too.
    plugins: [dts({ cwd: import.meta.dirname })],
    // The declarations, which Oxc would strip. The option replaces Vite's own list, which is of JavaScript files.
    oxc: { exclude: [/\.js$/, /\.d\.ts$/] },
    resolve: {
        alias: [
            { find: '@', replacement: fileURLToPath(new URL('./src', import.meta.url)) },
            // The registry's components import the package's `cn`, and take the panel's.
            { find: /^cn$/, replacement: fileURLToPath(new URL('./src/lib/cn.ts', import.meta.url)) },
        ],
    },
    build: {
        outDir: fileURLToPath(new URL('./dist', import.meta.url)),
        emptyOutDir: true,
        minify: false,
        lib: { entry: { index: 'src/index.ts' }, formats: ['es'] },
        rolldownOptions: {
            // The registry's "use client", which a panel's bundle has no use for.
            checks: { moduleLevelDirective: false },
            external: (id) =>
                id !== 'cn' && external.some((dependency) => id === dependency || id.startsWith(`${dependency}/`)),
        },
    },
});
