// E2E for relation managers (P9): the user edit page's Posts and Reviews tabs and the post edit page's Tags tab.
// Each tab's table loads when the tab first shows, keeps its state in the page's query string under the relation's
// name, creates and edits in a modal, and links and unlinks records.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/relation-managers.mjs
//
// playwright-core is not a dependency of the repo: install it in a scratch directory. The script uses the Chromium in
// Playwright's cache unless CHROMIUM names an executable. It creates and deletes a post of the seeded user, makes them
// review a post, and attaches the "Rust" tag to a post and detaches it.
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
const partials = [];
page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
page.on('pageerror', (error) => errors.push(error.message));
page.on('request', (request) => {
    const only = request.headers()['x-inertia-partial-data'];
    if (only) partials.push(only);
});

const tab = (name) => page.getByRole('tab', { name });
const panel = () => page.getByRole('tabpanel');
const rows = () => panel().locator('tr[data-record-row]');
const toast = (text) => page.locator('[data-sonner-toast]', { hasText: text }).first().waitFor();

try {
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL(`${base}/admin`);

    // The user's edit page: the first response lists the tabs, and the open tab's table loads as it shows.
    await page.goto(`${base}/admin/users?search=test%40example.com`);
    await page.getByRole('link', { name: 'Test User' }).first().click();
    await page.waitForURL(/\/admin\/users\/\d+\/edit/);
    const user = page.url().match(/users\/(\d+)\/edit/)[1];
    check(await tab('Posts').isVisible(), 'the edit page shows the Posts tab');
    check(await tab('Reviews').isVisible(), 'and the Reviews tab');
    await rows().first().waitFor();
    check(partials.includes('relationManager:posts'), "the Posts table loads in a partial reload of its prop alone");
    check((await rows().count()) === 3, "the table shows the user's three posts");
    check(!page.url().includes('relation='), 'the page keeps its URL until a tab opens');

    // Create in a modal: the post is the user's, and the table reloads alone.
    await panel().getByRole('button', { name: 'New' }).click();
    const create = page.getByRole('dialog');
    await create.getByLabel('Title').fill('From the manager');
    await create.getByRole('button', { name: 'Create' }).click();
    await toast('Created.');
    await create.waitFor({ state: 'detached' });
    check((await rows().count()) === 4, 'the created post shows in the table');

    // The table's search lives under the relation's name in the page's query string.
    await panel().getByRole('textbox', { name: 'Search' }).fill('From the manager');
    await page.waitForURL(/posts%5Bsearch%5D=From|posts\[search\]=From/);
    await page.waitForFunction(() => document.querySelectorAll('[role=tabpanel] tr[data-record-row]').length === 1);
    check(true, 'a search narrows the table, under `posts[search]`');

    // Edit in a modal, which starts from the record's values.
    await rows().first().getByRole('button', { name: 'Edit' }).click();
    const edit = page.getByRole('dialog');
    check((await edit.getByLabel('Title').inputValue()) === 'From the manager', "the edit modal holds the post's title");
    await edit.getByLabel('Title').fill('From the manager, renamed');
    await edit.getByRole('button', { name: 'Save changes' }).click();
    await toast('Saved.');
    await panel().getByText('From the manager, renamed').waitFor();
    check(true, 'the edit saves and the row shows it');

    // Delete asks first, then the row goes, as the table reloads alone.
    partials.length = 0;
    await rows().first().getByRole('button', { name: 'Delete' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Delete' }).click();
    await toast('Deleted.');
    await page.waitForFunction(() => document.querySelectorAll('[role=tabpanel] tr[data-record-row]').length === 0);
    check(partials.includes('relationManager:posts'), 'a deleted post leaves the table, which reloads alone');

    // Reviews: another tab loads when it opens, and associates and dissociates posts.
    await tab('Reviews').click();
    await page.waitForURL(/relation=reviewed_posts/);
    check(true, 'an opened tab names itself in the URL');
    await panel().getByRole('button', { name: 'Associate' }).waitFor();
    check(partials.includes('relationManager:reviewed_posts'), 'the Reviews table loads when its tab opens');
    await panel().getByRole('button', { name: 'Associate' }).click();
    const associate = page.getByRole('dialog');
    await associate.getByRole('combobox', { name: 'Posts' }).click();
    await page.getByRole('option').first().click();
    await page.keyboard.press('Escape');
    await associate.getByRole('button', { name: 'Associate' }).click();
    await toast('Associated.');
    await rows().first().waitFor();
    check((await rows().count()) === 1, 'an associated post shows in the Reviews table');
    await rows().first().getByRole('button', { name: 'Dissociate' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Dissociate' }).click();
    await toast('Dissociated.');
    await page.waitForFunction(() => document.querySelectorAll('[role=tabpanel] tr[data-record-row]').length === 0);
    check(true, 'a dissociated post leaves the table');

    // Tags: a post's tags attach and detach, and the tags themselves stay.
    await page.goto(`${base}/admin/posts?filter%5Bmine%5D=1`);
    await page.locator('tr[data-record-row] a').first().click();
    await page.waitForURL(/\/admin\/posts\/\d+\/edit/);
    // The post's form is long, so its Tags table loads once the tab scrolls into view.
    await page.waitForTimeout(500);
    check(!partials.includes('relationManager:tags'), 'a tab below the fold waits to load');
    await panel().scrollIntoViewIfNeeded();
    await panel().getByRole('button', { name: 'Attach' }).click();
    check(partials.includes('relationManager:tags'), 'and loads once it scrolls into view');
    const attach = page.getByRole('dialog');
    await attach.getByRole('combobox', { name: 'Tags' }).click();
    await page.getByRole('option', { name: 'Rust' }).click();
    await page.keyboard.press('Escape');
    await attach.getByRole('button', { name: 'Attach' }).click();
    await toast('Attached.');
    await panel().getByText('Rust').waitFor();
    check(true, 'an attached tag shows in the Tags table');
    await rows().first().getByRole('button', { name: 'Detach' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Detach' }).click();
    await toast('Detached.');
    await page.waitForFunction(() => document.querySelectorAll('[role=tabpanel] tr[data-record-row]').length === 0);
    check(true, 'a detached tag leaves the table');

    // A link to the user's Reviews tab opens it, with its table in the first response.
    partials.length = 0;
    await page.goto(`${base}/admin/users/${user}/edit?relation=reviewed_posts`);
    await panel().getByRole('button', { name: 'Associate' }).waitFor();
    check(!partials.includes('relationManager:reviewed_posts'), 'a link to a tab sends its table with the page');

    check(errors.length === 0, `no console errors: ${errors.join('; ')}`);
} finally {
    await browser.close();
}
