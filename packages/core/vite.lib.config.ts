import { fileURLToPath } from 'node:url';
import { dts } from 'rolldown-plugin-dts';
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

// The host provides Inertia, so that its code and the panel share one router. The declarations read the `en` catalog,
// whose keys type `MessageKey`, from the package's own `lang/en.json`.
const external = [pkg.name, ...Object.keys(pkg.peerDependencies), ...Object.keys(pkg.dependencies)];

export default defineConfig({
    publicDir: false,
    plugins: [dts({ cwd: import.meta.dirname })],
    // The declarations, which Oxc would strip. The option replaces Vite's own list, which is of JavaScript files.
    oxc: { exclude: [/\.js$/, /\.d\.ts$/] },
    build: {
        outDir: fileURLToPath(new URL('./dist', import.meta.url)),
        emptyOutDir: true,
        minify: false,
        lib: { entry, formats: ['es'] },
        rolldownOptions: {
            external: (id) => external.some((dependency) => id === dependency || id.startsWith(`${dependency}/`)),
        },
    },
});
