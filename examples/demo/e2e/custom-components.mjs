// E2E for the host registry (T34.3): the demo's asset module registers a page and a field with the panel's own
// React. The Reports page renders inside the persistent layout, with no document swap and the sidebar left
// mounted; the meetup form's map picker gets its typed props and round-trips its value through a save.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/custom-components.mjs
//
// playwright-core is not a dependency of the repo: install it in a scratch directory. The script
// uses the Chromium in Playwright's cache unless CHROMIUM names an executable. It creates a meetup.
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
page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
page.on('pageerror', (error) => errors.push(error.message));
const title = `Map night ${Date.now().toString(36)}`;

try {
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL(`${base}/admin`);

    // The host page arrives by an Inertia visit: the document, its sidebar and React's tree stay.
    const sidebar = page.locator('[data-sidebar="sidebar"]').first();
    await sidebar.evaluate((element) => {
        element.dataset.e2eMark = 'kept';
        window.e2eDocument = 'kept';
    });
    await sidebar.getByRole('link', { name: 'Reports' }).click();
    await page.waitForURL(`${base}/admin/reports`);
    await page.locator('[data-reports]').waitFor();
    check(
        await page.evaluate(() => window.e2eDocument === 'kept'),
        'the host page renders with no document swap',
    );
    check(
        (await page.locator('[data-sidebar="sidebar"][data-e2e-mark="kept"]').count()) === 1,
        'the sidebar does not remount',
    );
    check((await page.getByRole('heading', { name: 'Reports' }).count()) > 0, 'the layout shows the page title');
    check(
        (await page.locator('[data-reports]').getByText('Published').count()) === 1,
        "the host's component renders its typed props",
    );

    // The host field gets its props from the server, and its value round-trips through a save.
    await sidebar.getByRole('link', { name: 'Meetups' }).click();
    await page.waitForURL(`${base}/admin/meetups`);
    await page.goto(`${base}/admin/meetups/create`);
    await page.getByLabel('Title', { exact: true }).fill(title);
    await page.getByLabel('Starts at', { exact: true }).fill('18:30');
    const picker = page.locator('[data-map-picker]');
    check((await picker.getByText('Zoom 13').count()) === 1, 'the map picker shows the zoom of its props');
    await picker.getByRole('button', { name: 'Use the center' }).click();
    check(
        (await picker.getByLabel('Latitude').inputValue()) === '21.0285' &&
            (await picker.getByLabel('Longitude').inputValue()) === '105.8542',
        'the center comes from the typed props',
    );
    await picker.getByLabel('Longitude').fill('105.85');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/meetups\/\d+\/edit$/);
    await page.locator('[data-map-picker]').waitFor();
    check(
        (await picker.getByLabel('Latitude').inputValue()) === '21.0285' &&
            (await picker.getByLabel('Longitude').inputValue()) === '105.85',
        'the saved location comes back into the picker',
    );

    check(errors.length === 0, `no console errors (${errors.join('; ')})`);
} finally {
    await browser.close();
}
