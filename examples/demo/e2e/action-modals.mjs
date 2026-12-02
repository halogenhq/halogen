// E2E for record actions: a draft's row shows Publish as a link and a menu with Change author, Edit and Delete.
// Change author opens a modal with a relationship select, which keeps its field errors open and closes once the
// action has run; Publish opens its modal with the confirmation's description and button. Closing a modal returns the
// focus to its trigger.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/action-modals.mjs
//
// playwright-core is not a dependency of the repo: install it in a scratch directory. The script
// uses the Chromium in Playwright's cache unless CHROMIUM names an executable. It creates a user,
// hands a seeded draft over to that user and publishes another.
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

/** Checks that `condition` comes to hold within five seconds. */
async function until(condition, message) {
    for (let attempt = 0; attempt < 50 && !(await condition()); attempt++) await page.waitForTimeout(100);
    check(await condition(), message);
}

const browser = await chromium.launch({ executablePath: chromiumPath() });
const page = await browser.newPage();
const errors = [];
page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
page.on('pageerror', (error) => errors.push(error.message));

const run = Date.now().toString(36);
const writer = `Writer ${run}`;
const draftRows = () =>
    page.locator('tbody tr[data-record-row]').filter({ has: page.getByRole('button', { name: 'Publish' }) });
const isFocused = (locator) => locator.evaluate((element) => element === document.activeElement);

try {
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL(`${base}/admin`);

    // A second writer to hand a draft over to.
    await page.goto(`${base}/admin/users/create`);
    await page.getByLabel('Name', { exact: true }).fill(writer);
    await page.getByLabel('Email', { exact: true }).fill(`writer-${run}@example.com`);
    await page.getByLabel('Password', { exact: true }).fill('password');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.getByText('Created.').waitFor();

    // A draft's row: Publish as a link, and its menu with Change author, then Edit and Delete.
    await page.goto(`${base}/admin/posts`);
    await draftRows().first().waitFor();
    const drafts = await draftRows().count();
    const row = draftRows().first();
    const menu = row.getByRole('button', { name: 'Open actions' });
    await menu.click();
    await page.getByRole('menuitem').first().waitFor();
    const items = await page.getByRole('menuitem').allTextContents();
    check(
        JSON.stringify(items) === JSON.stringify(['Change author', 'Edit', 'Delete']),
        `the row menu holds the actions, then Edit and Delete: ${items.join(', ')}`,
    );

    // Change author: a modal with its heading and description, a relationship select and its own submit label.
    await page.getByRole('menuitem', { name: 'Change author' }).click();
    const modal = page.getByRole('dialog', { name: 'Hand the post over' });
    await modal.waitFor();
    check(
        (await modal.getByText('The new author can edit, publish and delete it.').count()) === 1,
        'the modal shows its description',
    );
    await modal.getByRole('button', { name: 'Change author' }).click();
    await page.waitForTimeout(500);
    check(await modal.isVisible(), 'the modal stays open without a new author');
    await modal.getByRole('combobox', { name: 'New author' }).click();
    await page.getByRole('option', { name: writer }).click();
    await modal.getByRole('button', { name: 'Change author' }).click();
    await page.getByText('Author changed.').waitFor();
    await modal.waitFor({ state: 'detached' });
    check(true, 'the run closes the modal and toasts its result');
    // The post's row offers its old author nothing now, so the focus lands on the table's caption.
    await until(
        () => page.evaluate(() => document.activeElement?.tagName === 'CAPTION'),
        'the focus stays in the table once the trigger is gone',
    );
    await until(
        async () => (await draftRows().count()) === drafts - 1,
        'the handed-over draft no longer offers Publish to its old author',
    );

    // Publish asks to confirm in its modal, which Cancel closes without running.
    const publish = draftRows().first().getByRole('button', { name: 'Publish' });
    await publish.click();
    const confirmation = page.getByRole('dialog', { name: 'Publish' });
    await confirmation.waitFor();
    check(
        (await confirmation.getByText('Are you sure you would like to do this?').count()) === 1,
        "a confirmation's modal asks whether to go on",
    );
    check((await confirmation.getByLabel('Publish at').count()) === 1, 'the modal shows the fields');
    await confirmation.getByRole('button', { name: 'Cancel' }).click();
    await confirmation.waitFor({ state: 'detached' });
    check(await isFocused(publish), 'Cancel returns the focus to the trigger');
    await publish.click();
    await page.getByRole('dialog', { name: 'Publish' }).getByRole('button', { name: 'Confirm' }).click();
    await page.getByText('Published.').waitFor();
    check(true, 'Publish runs once confirmed');

    check(errors.length === 0, `no console errors${errors.length ? `: ${errors.join('; ')}` : ''}`);
} finally {
    await browser.close();
}
