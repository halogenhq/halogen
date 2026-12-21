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
    budget('Entry', '118.3 kB'),
    page('Login', '223 kB', 'Auth/Login'),
    page('Dashboard', '259 kB', 'Dashboard'),
    page('List', '308.6 kB', 'Resources/Index'),
    page('Create', '290.2 kB', 'Resources/Create'),
    page('Edit', '290.4 kB', 'Resources/Edit'),
    page('View', '291.5 kB', 'Resources/View'),
    // What opening the assistant loads on the dashboard: its chunk, with the chunks that it imports.
    budget('Assistant', '289.5 kB', ['src/pages/Dashboard.tsx', 'src/components/assistant/assistant.tsx']),
    // What a chart adds to the dashboard: its canvas, legend and table, and Chart.js's drawing.
    budget('Chart', '340.6 kB', [
        'src/pages/Dashboard.tsx',
        'src/components/widgets/chart.tsx',
        'src/components/widgets/chart-drawing.tsx',
    ]),
    // Read by the Node process of a host that turns server-side rendering on, and by no browser.
    { name: 'Server', limit: '700 kB', path: `${BUNDLE}/ssr.js` },
];
