import react from '@vitejs/plugin-react';
import { fileURLToPath } from 'node:url';
import dts from 'unplugin-dts/vite';
import { defineConfig } from 'vite';
import pkg from './package.json' with { type: 'json' };

// The library build of `@halogenhq/react` for host code, into `dist/`: `src/index.ts`. The panel's own bundle is
// `vite.config.ts`'s. The host provides React and Inertia, so that its code and the panel share one instance of each,
// and installs the other dependencies beside the package, `@halogenhq/core` among them.
const external = [...Object.keys(pkg.peerDependencies), ...Object.keys(pkg.dependencies)];

export default defineConfig({
    publicDir: false,
    plugins: [
        react(),
        // The declarations keep the module layout of `src`, with the `@/` alias resolved to relative paths.
        dts({
            tsconfigPath: './tsconfig.json',
            entryRoot: 'src',
            include: ['src'],
            exclude: ['src/**/*.test.*', 'src/**/*.test-d.*', 'src/test/**', 'src/app.tsx', 'src/ssr.ts'],
        }),
    ],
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
        lib: { entry: { index: 'src/index.ts' }, formats: ['es'] },
        rolldownOptions: {
            external: (id) =>
                id !== 'cn' && external.some((dependency) => id === dependency || id.startsWith(`${dependency}/`)),
        },
    },
});
