// The JavaScript that each page's first visit loads before it shows: the chunks of the entry, the page and its layout,
// each with every chunk it imports statically, from the bundle's Vite manifest. A file that two of them share counts
// once. The sizes are Brotli's at level 11, size-limit's default.
import { readFileSync } from 'node:fs';

const BUNDLE = 'dist/panel';
const ENTRY = 'src/app.tsx';

const manifest = JSON.parse(readFileSync(new URL(`${BUNDLE}/manifest.json`, import.meta.url), 'utf8'));

// The set grows while it is iterated.
function closure(keys) {
    const chunks = new Set(keys);
    for (const key of chunks) {
        if (!manifest[key]) throw new Error(`The bundle's manifest has no ${key}.`);
        for (const imported of manifest[key].imports ?? []) chunks.add(imported);
    }
    return [...chunks];
}

// A layout that the entry imports on demand, which the manifest lists under no source of its own when another entry
// imports it too. None when the pages import their layout themselves.
function layoutChunks(name) {
    const onDemand = closure([ENTRY]).flatMap((key) => manifest[key].dynamicImports ?? []);
    return onDemand.filter((key) => manifest[key].name === name);
}

function budget(name, limit, keys = []) {
    const files = new Set(closure([ENTRY, ...keys]).map((key) => manifest[key].file));
    return { name, limit, path: [...files].map((file) => `${BUNDLE}/${file}`) };
}

const page = (name, limit, component, layout = 'app-layout') =>
    budget(name, limit, [`src/pages/${component}.tsx`, ...layoutChunks(layout)]);

export default [
    budget('Entry', '118 kB'),
    page('Login', '238 kB', 'Auth/Login', 'auth-layout'),
    page('Dashboard', '374 kB', 'Dashboard'),
    page('List', '350 kB', 'Resources/Index'),
    page('Create', '316 kB', 'Resources/Create'),
    page('Edit', '397 kB', 'Resources/Edit'),
    page('View', '407 kB', 'Resources/View'),
];
