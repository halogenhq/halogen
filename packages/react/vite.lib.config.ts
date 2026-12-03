import react from '@vitejs/plugin-react';
import { readFileSync } from 'node:fs';
import { dirname, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import dts from 'unplugin-dts/vite';
import { defineConfig, type Plugin } from 'vite';
import pkg from './package.json' with { type: 'json' };

// The library build of `@halogenhq/react` for host code, into `dist/`: `src/index.ts`, and `src/registry.ts` for asset
// modules as `@halogenhq/react/registry`. The panel's own bundle is `vite.config.ts`'s. The host provides React and
// Inertia, so that its code and the panel share one instance of each, and installs the other dependencies beside the
// package.
const external = [...Object.keys(pkg.peerDependencies), ...Object.keys(pkg.dependencies)];

const outDir = fileURLToPath(new URL('./dist', import.meta.url));

// The `en` catalog, whose keys type `MessageKey`, ships in the package, where the declarations import it from.
const catalog = fileURLToPath(new URL('../../crates/halogen/resources/lang/en.json', import.meta.url));
const shippedCatalog = 'lang/en.json';

function shipCatalog(): Plugin {
    return {
        name: 'halogen:ship-catalog',
        generateBundle() {
            this.emitFile({ type: 'asset', fileName: shippedCatalog, source: readFileSync(catalog, 'utf8') });
        },
    };
}

export default defineConfig({
    publicDir: false,
    plugins: [
        react(),
        shipCatalog(),
        // The declarations keep the module layout of `src`, with the `@/` alias resolved to relative paths.
        dts({
            tsconfigPath: './tsconfig.json',
            entryRoot: 'src',
            include: ['src'],
            exclude: ['src/**/*.test.*', 'src/app.tsx'],
            beforeWriteFile: (filePath, content) => ({
                content: content.replace(
                    /(['"])(?:\.\.\/)+crates\/halogen\/resources\/lang\/en\.json\1/g,
                    `'${relative(dirname(filePath), resolve(outDir, shippedCatalog))}'`,
                ),
            }),
        }),
    ],
    resolve: { alias: { '@': fileURLToPath(new URL('./src', import.meta.url)) } },
    build: {
        outDir,
        emptyOutDir: true,
        lib: { entry: { index: 'src/index.ts', registry: 'src/registry.ts' }, formats: ['es'] },
        rolldownOptions: {
            external: (id) => external.some((dependency) => id === dependency || id.startsWith(`${dependency}/`)),
        },
    },
});
