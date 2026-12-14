import { fileURLToPath } from 'node:url';
import dts from 'unplugin-dts/vite';
import { defineConfig } from 'vite';
import pkg from './package.json' with { type: 'json' };

// Each export with a source condition is an entry, named as its `import` file is in `dist/`.
const entry = Object.fromEntries(
    Object.values(pkg.exports).flatMap((target) =>
        typeof target === 'object'
            ? [[target.import.slice('./dist/'.length, -'.js'.length), target['@halogenhq/source']]]
            : [],
    ),
);

// The host provides Inertia, so that its code and the panel share one router.
const external = [...Object.keys(pkg.peerDependencies), ...Object.keys(pkg.dependencies)];

export default defineConfig({
    publicDir: false,
    // The declarations import the `en` catalog, whose keys type `MessageKey`, from `lang/en.json`, which the package
    // ships beside `dist/` as the sources import it beside `src/`.
    plugins: [
        dts({ tsconfigPath: './tsconfig.json', entryRoot: 'src', include: ['src'], exclude: ['src/**/*.test.*'] }),
    ],
    build: {
        outDir: fileURLToPath(new URL('./dist', import.meta.url)),
        emptyOutDir: true,
        lib: { entry, formats: ['es'] },
        rolldownOptions: {
            external: (id) => external.some((dependency) => id === dependency || id.startsWith(`${dependency}/`)),
        },
    },
});
