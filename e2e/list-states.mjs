// E2E for the list's states: the Announcements tabs with their badge, the list query that the
// browser remembers across an edit, the Comments empty states, its post filter that searches the
// server, and a poll that keeps the selection.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed` and
// `examples/demo/e2e/list-states.sql`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/list-states.mjs
//
// playwright-core is not a dependency of the repo: install it in a scratch directory. The script
// uses the Chromium in Playwright's cache unless CHROMIUM names an executable. It renames an
// announcement and deletes no record.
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
await page.clock.install();
const errors = [];
page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
page.on('pageerror', (error) => errors.push(error.message));

const sidebarLink = (name) => page.locator('[data-slot="sidebar"]').getByRole('link', { name, exact: true });
const rows = () => page.locator('tbody tr[data-record-row]');
const titles = () => rows().locator('td:nth-child(2)').allInnerTexts();

try {
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL(`${base}/admin`);

    // The tabs, with the pinned count that arrives after the page.
    await sidebarLink('Announcements').click();
    await page.waitForURL(`${base}/admin/announcements`);
    const pinnedTab = page.getByRole('tab', { name: /Pinned/ });
    await pinnedTab.getByText('25').waitFor();
    check(
        (await page.getByRole('tab', { name: 'All', selected: true }).count()) === 1,
        'the first tab is open, and the Pinned tab counts its 25 announcements',
    );
    await pinnedTab.click();
    await page.waitForURL(/tab=pinned/);
    await page.getByText('Showing 1 to 10 of 25 results').waitFor();
    check(true, 'the Pinned tab keeps the 25 pinned announcements');

    // Page 3 of the pinned ones, searched: an edit and a save, then back to the list by the sidebar.
    await page.getByLabel('Search').fill('Notice');
    await page.waitForURL(/search=Notice/);
    await page.getByRole('button', { name: 'Next' }).click();
    await page.waitForURL(/page=2/);
    await page.getByRole('button', { name: 'Next' }).click();
    await page.waitForURL(/page=3/);
    const listUrl = page.url();
    const [first] = await titles();
    await rows().first().getByRole('link').first().click();
    await page.waitForURL(/\/admin\/announcements\/\d+\/edit$/);
    await page.getByLabel('Title', { exact: true }).fill(`${first} (edited)`);
    await page.getByRole('button', { name: 'Save changes' }).click();
    await page.getByText('Saved.').waitFor();
    await sidebarLink('Announcements').click();
    await page.waitForURL((url) => url.search.includes('page=3'));
    const returned = new URL(page.url());
    check(
        returned.searchParams.get('tab') === 'pinned' &&
            returned.searchParams.get('search') === 'Notice' &&
            returned.searchParams.get('page') === '3',
        `the list returns to page 3 of the pinned tab, searched: ${returned.search} (was ${new URL(listUrl).search})`,
    );
    await page.getByRole('cell', { name: `${first} (edited)` }).waitFor();
    check(true, 'the returned page shows the saved announcement');

    // An empty search: nothing matches, and Reset clears the search.
    await page.getByLabel('Search').fill('No such notice');
    await page.getByText('No announcements match').waitFor();
    await page.getByRole('button', { name: 'Reset' }).click();
    await page.waitForURL((url) => !url.search.includes('search='));
    check((await page.getByLabel('Search').inputValue()) === '', 'Reset clears the search and the input');

    // The Comments post filter searches the posts on the server, and shows a chip.
    await sidebarLink('Comments').click();
    await page.waitForURL(`${base}/admin/comments`);
    check((await rows().count()) === 3, 'the comments list shows the three comments');
    await page.getByRole('combobox', { name: 'Post' }).click();
    // The first option, All, comes with the page; the posts come from the server.
    const option = page.getByRole('option').nth(1);
    await option.waitFor();
    const post = await option.innerText();
    await option.click();
    await page.waitForURL(/filter%5Bpost%5D=\d+|filter\[post\]=\d+/);
    await page.getByText(`Post: ${post}`).first().waitFor();
    check((await rows().count()) === 1, `the post filter keeps the comment on "${post}"`);
    const chip = page.getByRole('button', { name: `Remove Post: ${post}` });
    check((await chip.count()) === 1, 'the active filter shows a chip that removes it');
    await chip.click();
    await page.waitForURL((url) => !/filter%5Bpost%5D|filter\[post\]/.test(url.search));
    await rows().nth(2).waitFor();
    check(true, 'removing the chip shows every comment again');

    // A poll reloads the records and keeps the selection.
    const row = rows().first().getByRole('checkbox', { name: 'Select row' });
    await row.check();
    const polled = page.waitForRequest(
        (request) =>
            !!request.headers()['x-inertia-partial-data']?.includes('tabCounts') &&
            !request.headers()['x-inertia-partial-data'].includes('query'),
    );
    await page.clock.runFor(31_000);
    await polled;
    await page.waitForLoadState('networkidle');
    check(await row.isChecked(), 'the poll keeps the selected row selected');
    check((await page.getByText('1 selected').count()) === 1, 'the selection still counts one row');

    check(errors.length === 0, `no console errors${errors.length ? `: ${errors.join(' | ')}` : ''}`);
} finally {
    await browser.close();
}
