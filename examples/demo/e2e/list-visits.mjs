// E2E for how the renderer visits the Posts list: the sidebar's icons load as their own chunks, a
// search keystroke reloads only the table's props, and a save invalidates the list that a sidebar
// link prefetched.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/list-visits.mjs
//
// playwright-core is not a dependency of the repo: install it in a scratch directory. The script
// uses the Chromium in Playwright's cache unless CHROMIUM names an executable. It creates a post.
import { readdirSync } from 'node:fs';
import { createRequire } from 'node:module';
import { homedir } from 'node:os';
import { join } from 'node:path';

const require = createRequire(import.meta.url);
const { chromium } = require(process.env.PLAYWRIGHT_CORE ?? 'playwright-core');
const base = process.env.BASE_URL ?? 'http://127.0.0.1:8001';

function chromiumPath() {
    if (process.env.CHROMIUM) return process.env.CHROMIUM;
    const cache = join(homedir(), 'Library/Caches/ms-playwright');
    const dir = readdirSync(cache).find((name) => /^chromium-\d+$/.test(name));
    if (!dir) throw new Error(`No Chromium in ${cache}; set CHROMIUM`);
    return process.platform === 'darwin'
        ? join(cache, dir, 'chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing')
        : join(cache, dir, 'chrome-linux64/chrome');
}

function check(condition, message) {
    if (!condition) throw new Error(`Failed: ${message}`);
    console.log(`ok - ${message}`);
}

const browser = await chromium.launch({ executablePath: chromiumPath() });
const page = await browser.newPage();
const errors = [];
const scripts = [];
page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
page.on('pageerror', (error) => errors.push(error.message));
page.on('request', (request) => request.resourceType() === 'script' && scripts.push(new URL(request.url()).pathname));

const sidebarLink = (name) => page.locator('[data-slot="sidebar"]').getByRole('link', { name, exact: true });
const isInertia = (request) => !!request.headers()['x-inertia'];
const isPrefetch = (request) => request.headers().purpose === 'prefetch';

try {
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL(`${base}/admin`);

    // The sidebar's resource icons come from their own chunks, not from the layout's.
    await sidebarLink('Posts').locator('svg path').first().waitFor({ state: 'attached' });
    check(scripts.includes('/vendor/halogen/assets/icons/newspaper.js'), 'the Posts icon loads as its own chunk');

    // A search keystroke reloads only the records, their abilities, URLs and actions, and the query.
    await page.goto(`${base}/admin/posts`);
    await page.getByLabel('Search').waitFor();
    const searched = page.waitForRequest((request) => isInertia(request) && request.url().includes('search='));
    await page.getByLabel('Search').fill('a');
    const request = await searched;
    const headers = request.headers();
    check(
        headers['x-inertia-partial-component'] === 'Halogen/Resources/Index' &&
            headers['x-inertia-partial-data'] === 'records,can,recordUrls,recordActions,bulkActions,query',
        `the search asks for only records, can, recordUrls, recordActions, bulkActions and query: ${headers['x-inertia-partial-data']}`,
    );
    const { props } = await (await request.response()).json();
    check(
        'records' in props && 'query' in props && !('resource' in props) && !('canCreate' in props),
        `the search response leaves out the schema and canCreate: ${Object.keys(props)}`,
    );

    // A save invalidates the list that the sidebar prefetched before it.
    await page.goto(`${base}/admin/posts/create`);
    await page.getByLabel('Title', { exact: true }).waitFor();
    const prefetched = page.waitForResponse(
        (response) => isPrefetch(response.request()) && new URL(response.url()).pathname === '/admin/posts',
    );
    await sidebarLink('Posts').hover();
    await prefetched;
    await page.mouse.move(600, 10);

    await page.getByRole('combobox', { name: 'Author' }).click();
    await page.getByRole('option', { name: 'Test User', exact: true }).click();
    await page.getByLabel('Title', { exact: true }).fill('Fresh from the cache test');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.getByText('Created.').waitFor();
    await page.waitForURL(/\/admin\/posts\/\d+\/edit$/);
    check(true, "a create lands on the new post's edit page");

    await sidebarLink('Dashboard').click();
    await page.waitForURL(`${base}/admin`);
    await sidebarLink('Posts').click();
    await page.waitForURL(`${base}/admin/posts`);
    await page.getByRole('cell', { name: 'Fresh from the cache test' }).waitFor({ timeout: 5000 });
    check(true, 'after a save, the prefetched sidebar link shows the new post');

    check(errors.length === 0, `no console errors${errors.length ? `: ${errors.join(' | ')}` : ''}`);
} finally {
    await browser.close();
}
