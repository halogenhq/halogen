// E2E for the demo Posts table: its cells, search, sort, the ternary and select filters, row actions
// and selection gated by the policy, bulk delete, per-page switching, cursor pages, and the persistent
// layout.
//
// Seed a fresh demo database with `seed.sql` after `migrate:fresh --seed`, start the demo on a
// free port >= 8001, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/posts-table.mjs
//
// playwright-core is not a dependency of the repo: install it in a scratch directory. The script
// uses the Chromium in Playwright's cache unless CHROMIUM names an executable.
import { readdirSync } from 'node:fs';
import { createRequire } from 'node:module';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { gzipSync } from 'node:zlib';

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
const viteRequests = [];
const scripts = new Set();
page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
page.on('pageerror', (error) => errors.push(error.message));
page.on('request', (request) => {
    if (/:517\d\//.test(request.url())) viteRequests.push(request.url());
    if (request.resourceType() === 'script') scripts.add(request.url());
});

const rows = () => page.locator('tbody tr');
/** The `nth-child` of the column headed `header`, since the selection column comes and goes. */
async function column(header) {
    const headers = await page.locator('thead th').allInnerTexts();
    return headers.findIndex((text) => text.trim() === header) + 1;
}

/** The titles of the rows, from the column headed Title. */
async function titles() {
    return page.locator(`tbody tr td:nth-child(${await column('Title')})`).allInnerTexts();
}

/** The cell of `row` in the column headed `header`. */
async function cell(row, header) {
    return row.locator(`td:nth-child(${await column(header)})`);
}

/** Whether the cell shows its timestamp as a date and time in the viewer's locale and time zone. */
async function showsDateTime(cell) {
    return cell
        .locator('time')
        .evaluate(
            (time) =>
                time.textContent ===
                new Date(time.dateTime).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' }),
        );
}

/** Runs `action` and waits for the Inertia visit whose URL matches `pattern` to render. */
async function visit(pattern, action) {
    const response = page.waitForResponse(
        (response) => pattern.test(decodeURIComponent(response.url())) && !!response.request().headers()['x-inertia'],
    );
    await action();
    await response;
    await page.waitForTimeout(150);
}

async function choose(label, option) {
    await page.getByRole('combobox', { name: label }).click();
    await page.getByRole('option', { name: option, exact: true }).click();
}

try {
    // The login page is the first load: measure the JavaScript it needs.
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').waitFor();
    let initial = 0;
    for (const url of scripts) initial += gzipSync(Buffer.from(await (await fetch(url)).arrayBuffer())).length;
    console.log(`# the login page loads ${(initial / 1024).toFixed(1)} KB of gzipped JavaScript in ${scripts.size} files`);
    check(initial < 150 * 1024, 'the first load needs under 150 KB of gzipped JavaScript');

    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL(`${base}/admin`);

    // The sidebar stays mounted across visits.
    await page.evaluate(() => (document.querySelector('[data-slot="sidebar"]').dataset.e2e = 'kept'));
    await visit(/\/admin\/posts$/, () => page.getByRole('link', { name: 'Posts' }).first().click());
    const kept = await page.evaluate(() => document.querySelector('[data-slot="sidebar"]').dataset.e2e);
    check(kept === 'kept', 'the persistent layout keeps the sidebar mounted');

    // Cursor pages.
    check((await rows().count()) === 10, 'a page holds 10 posts by default');
    const previous = page.getByRole('button', { name: 'Previous' });
    const next = page.getByRole('button', { name: 'Next' });
    check(await previous.isDisabled(), 'the first cursor page has no previous page');
    const firstPage = await titles();
    await visit(/cursor=/, () => next.click());
    const secondPage = await titles();
    check(secondPage.length === 10 && secondPage.every((title) => !firstPage.includes(title)), 'the next page holds other posts');
    await visit(/cursor=/, () => previous.click());
    check(JSON.stringify(await titles()) === JSON.stringify(firstPage), 'the previous page is the first page again');

    // Per-page switching.
    await visit(/per_page=25/, () => choose('Rows per page', '25'));
    check((await rows().count()) === 25, 'switching to 25 rows per page shows 25 posts');

    // Search.
    await visit(/search=Bob post/, () => page.getByLabel('Search').fill('Bob post'));
    const found = await titles();
    check(found.length === 3 && found.every((title) => title.startsWith('Bob post')), 'searching finds the matching posts');
    await visit(/\/admin\/posts\?per_page=25$/, () => page.getByLabel('Search').fill(''));

    // Sort.
    await visit(/sort=title/, () => page.getByRole('button', { name: 'Title' }).click());
    const ascending = await titles();
    await visit(/sort=-title/, () => page.getByRole('button', { name: 'Title' }).click());
    const descending = await titles();
    check(
        ascending.indexOf('Bob post 1') < ascending.indexOf('Bob post 3') && descending[0] !== ascending[0],
        'sorting by title in both directions reorders the posts',
    );

    // The ternary filter.
    await visit(/filter\[published\]=1/, () => choose('Published', 'Yes'));
    check(JSON.stringify(await titles()) === '["Published post"]', 'the ternary filter keeps only published posts');

    // The cells: a boolean as an icon, and timestamps in the viewer's locale and time zone.
    const publishedPost = rows().first();
    check(
        (await (await cell(publishedPost, 'Published')).locator('svg[role="img"][aria-label="Yes"]').count()) === 1,
        'a published post shows a check',
    );
    check(
        (await showsDateTime(await cell(publishedPost, 'Published at'))) &&
            (await showsDateTime(await cell(publishedPost, 'Created'))),
        'the Published at and Created cells show a date and a time',
    );
    await visit(/\/admin\/posts\?(?!.*filter\[published\])/, () => choose('Published', 'All'));
    const draft = rows().filter({ hasNotText: 'Published post' }).first();
    check(
        (await (await cell(draft, 'Published')).locator('svg[role="img"][aria-label="No"]').count()) === 1 &&
            (await (await cell(draft, 'Published at')).innerText()) === '—',
        'a draft shows a cross and no publication date',
    );

    // The select filter, with the related users as options.
    await page.getByRole('combobox', { name: 'Author' }).click();
    await page.getByRole('option', { name: 'Test User', exact: true }).waitFor();
    const authors = await page.getByRole('option').allInnerTexts();
    check(authors.includes('Bob Builder') && authors.includes('Test User'), `the author filter offers the users: ${authors}`);
    await visit(/filter\[user_id\]=2/, () => page.getByRole('option', { name: 'Bob Builder', exact: true }).click());
    const bobs = await titles();
    check(bobs.length === 3 && bobs.every((title) => title.startsWith('Bob post')), 'the select filter keeps Bob’s posts');

    // The policy lets Test User neither edit nor delete Bob's posts, so their rows offer nothing.
    check(
        (await page.getByRole('checkbox').count()) === 0 &&
            (await page.getByRole('button', { name: 'Open actions' }).count()) === 0,
        'rows the user may neither edit nor delete have no checkbox and no actions',
    );

    // A published post may be edited but not deleted.
    await visit(/filter\[user_id\]=1/, () => choose('Author', 'Test User'));
    await visit(/per_page=100/, () => choose('Rows per page', '100'));
    const published = rows().filter({ hasText: 'Published post' });
    check(
        (await published.getByRole('checkbox', { name: 'Select row' }).count()) === 0,
        'a row whose delete the policy denies has no checkbox',
    );
    await published.getByRole('button', { name: 'Open actions' }).click();
    await page.getByRole('menuitem', { name: 'Edit' }).waitFor();
    check(
        (await page.getByRole('menuitem', { name: 'Delete' }).count()) === 0,
        'a row whose delete the policy denies has an Edit item and no Delete item',
    );
    await page.keyboard.press('Escape');

    // Bulk delete of selected rows.
    for (const title of ['Draft 01', 'Draft 02']) {
        await rows().filter({ hasText: title }).getByRole('checkbox', { name: 'Select row' }).click();
    }
    await page.getByText('2 selected').waitFor();
    await page.getByRole('button', { name: 'Delete selected' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Delete' }).click();
    await page.getByText('Deleted 2.').waitFor();
    await page.waitForFunction(() => !document.body.innerText.includes('Draft 01'));
    const remaining = await titles();
    check(
        remaining.includes('Published post') && !remaining.includes('Draft 02'),
        'bulk delete removes the selected drafts',
    );

    // Selecting the page selects only the rows the user may delete.
    await page.getByRole('checkbox', { name: 'Select page' }).click();
    const selected = page.getByText(`${remaining.length - 1} selected`);
    await selected.waitFor();
    check(await selected.isVisible(), 'selecting the page leaves out the published post');
    await page.getByRole('button', { name: 'Clear', exact: true }).click();

    check(viteRequests.length === 0, 'no requests go to a Vite dev server');
    check(errors.length === 0, `no console errors${errors.length ? `: ${errors.join(' | ')}` : ''}`);
} finally {
    await browser.close();
}
