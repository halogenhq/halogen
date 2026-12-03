// E2E for the table defaults: "Create & create another", the default sort's arrow, rows that link to
// their edit page and prefetch it with the record's cache tags, a save that invalidates those tags,
// and a prefetch that runs no side effect, such as becoming the page a guest returns to after logging in.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/table-defaults.mjs
//
// playwright-core is not a dependency of the repo: install it in a scratch directory. The script
// uses the Chromium in Playwright's cache unless CHROMIUM names an executable. It creates two
// announcements and renames a post.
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
const context = await browser.newContext();
const page = await context.newPage();
const errors = [];
page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
page.on('pageerror', (error) => errors.push(error.message));

const isPrefetch = (request) => request.headers().purpose === 'prefetch';
const editPath = /^\/admin\/posts\/\d+\/edit$/;
const sidebarLink = (name) => page.locator('[data-slot="sidebar"]').getByRole('link', { name, exact: true });
/** The first cell link of the row that leads to `href`, the one that takes the focus. */
const rowLink = (href) => page.locator(`tbody a[href="${href}"]`).first();

/** Waits for a prefetch of a post's edit page, or `null` when none starts within `timeout`. */
function prefetchOfAnEditPage(timeout = 2000) {
    return page
        .waitForRequest((request) => isPrefetch(request) && editPath.test(new URL(request.url()).pathname), { timeout })
        .catch(() => null);
}

async function logIn() {
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
}

/** Fills the announcement form with `title`, unpinned so that it needs no end date. */
async function fillAnnouncement(title) {
    await page.getByLabel('Title', { exact: true }).fill(title);
    await page.locator('form').getByRole('switch').click();
}

try {
    await page.goto(`${base}/admin/login`);
    await logIn();
    await page.waitForURL(`${base}/admin`);

    // "Create & create another" returns to a blank create form, with the toast.
    await page.goto(`${base}/admin/announcements/create`);
    await fillAnnouncement('First notice');
    await page.getByRole('button', { name: 'Create & create another' }).click();
    await page.getByText('Created.').waitFor();
    await page.waitForLoadState('networkidle');
    check(new URL(page.url()).pathname === '/admin/announcements/create', 'create another stays on the create page');
    check(
        (await page.getByLabel('Title', { exact: true }).inputValue()) === '',
        'create another starts the form over blank',
    );
    await fillAnnouncement('Second notice');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/announcements\/\d+\/edit$/);
    check(true, 'Create still lands on the new record');

    await page.goto(`${base}/admin/categories/create`);
    await page.getByLabel('Name', { exact: true }).waitFor();
    check(
        (await page.getByRole('button', { name: 'Create & create another' }).count()) === 0,
        'a table without create another offers only Create',
    );

    // The default sort shows its arrow, and sorts the newest first.
    await page.goto(`${base}/admin/announcements`);
    const created = page.locator('thead').getByRole('button', { name: 'Created' });
    await created.waitFor();
    check((await created.locator('svg.lucide-arrow-down').count()) === 1, 'the default sort shows a descending arrow');
    check(
        (await page.locator('tbody tr').first().innerText()).includes('Second notice'),
        'the newest announcement comes first',
    );
    await created.click();
    await page.waitForURL(/sort=created_at/);
    await created.locator('svg.lucide-arrow-up').waitFor();
    check(
        (await page.locator('tbody tr').first().innerText()).includes('First notice'),
        'toggling the default sort sorts the oldest first',
    );

    // Rows link to their edit page and prefetch it on hover.
    await page.goto(`${base}/admin/posts`);
    await page.locator('tbody tr').first().waitFor();
    const [first, second] = await page.locator('tbody tr').evaluateAll((rows) =>
        rows.slice(0, 2).map((row) => row.querySelector('a')?.getAttribute('href')),
    );
    const firstPrefetch = prefetchOfAnEditPage();
    await rowLink(first).hover();
    check((await firstPrefetch) !== null, 'hovering a row prefetches its edit page');
    const secondPrefetch = prefetchOfAnEditPage();
    await rowLink(second).hover();
    check((await secondPrefetch) !== null, 'hovering another row prefetches its edit page');

    await rowLink(first).click();
    await page.waitForURL((url) => editPath.test(url.pathname));
    check(true, 'clicking a row opens its edit page');

    // A save invalidates every prefetched page of the resource, so the other row prefetches again.
    const title = page.getByLabel('Title', { exact: true });
    await title.fill(`${await title.inputValue()} (renamed)`);
    await page.getByRole('button', { name: 'Save changes' }).click();
    await page.getByText('Saved.').waitFor();
    await sidebarLink('Posts').click();
    await page.waitForURL(`${base}/admin/posts`);
    const again = prefetchOfAnEditPage();
    await rowLink(second).hover();
    check((await again) !== null, "after a save, a row's prefetched page is fetched again");

    // A long page prefetches a row on mousedown only.
    await page.goto(`${base}/admin/posts?per_page=100`);
    await page.locator('tbody tr').first().waitFor();
    const hovered = prefetchOfAnEditPage(1000);
    await rowLink(second).hover();
    check((await hovered) === null, 'a page of more than 50 rows prefetches nothing on hover');

    // A prefetch from an expired session isn't the page the guest returns to after logging in. The pointer leaves the
    // row first: one resting over it would prefetch it as the page loads, before the cookies go.
    await page.mouse.move(0, 0);
    await page.goto(`${base}/admin/posts`);
    await page.locator('tbody tr').first().waitFor();
    // The sidebar's badges would otherwise answer after the cookies go, with the session's again.
    await page.waitForLoadState('networkidle');
    await context.clearCookies();
    const guestPrefetch = page.waitForResponse((response) => isPrefetch(response.request()));
    await rowLink(second).hover();
    await guestPrefetch;
    await page.goto(`${base}/admin/login`);
    await logIn();
    await page.waitForURL(`${base}/admin`);
    check(true, "a guest's prefetch doesn't become the page they return to");

    check(errors.length === 0, `no console errors${errors.length ? `: ${errors.join(' | ')}` : ''}`);
} finally {
    await browser.close();
}
