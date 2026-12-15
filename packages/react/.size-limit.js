// The JavaScript that each page's first visit loads before it shows: the chunks of the entry and the page, each with
// every chunk it imports statically, from the bundle's Vite manifest. A file that both share counts once. The sizes are
// Brotli's at level 11, size-limit's default.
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

function budget(name, limit, keys = []) {
    const files = new Set(closure([ENTRY, ...keys]).map((key) => manifest[key].file));
    return { name, limit, path: [...files].map((file) => `${BUNDLE}/${file}`) };
}

const page = (name, limit, component) => budget(name, limit, [`src/pages/${component}.tsx`]);

export default [
    budget('Entry', '120 kB'),
    page('Login', '228 kB', 'Auth/Login'),
    page('Dashboard', '265 kB', 'Dashboard'),
    page('List', '315 kB', 'Resources/Index'),
    page('Create', '292 kB', 'Resources/Create'),
    page('Edit', '292 kB', 'Resources/Edit'),
    page('View', '292 kB', 'Resources/View'),
];
