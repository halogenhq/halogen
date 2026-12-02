// E2E for stale-write protection (D24): two sessions edit the same user. A save that another save
// overtook merges the other save's changes to the fields it left alone without asking, and asks
// which value to keep where both changed a field.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/conflict-merge.mjs
//
// playwright-core is not a dependency of the repo: install it in a scratch directory. The script
// uses the Chromium in Playwright's cache unless CHROMIUM names an executable. It creates a user
// whose email is unique to the run.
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
const errors = [];

/** A logged-in session of its own, with its own cookies. */
async function session() {
    const context = await browser.newContext();
    const page = await context.newPage();
    page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
    page.on('pageerror', (error) => errors.push(error.message));
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL(`${base}/admin`);
    return page;
}

const name = (page) => page.getByLabel('Name', { exact: true });
const email = (page) => page.getByLabel('Email', { exact: true });

/** Saves the page's edit form and waits for the edit page it lands back on. */
async function save(page) {
    const edit = page.url();
    const landed = page.waitForResponse((response) => response.request().method() === 'GET' && response.url() === edit);
    await page.getByRole('button', { name: 'Save changes', exact: true }).click();
    await landed;
}

/** Saves a form that another save overtook: it lands back, merges, and saves again without asking. */
async function saveMerging(page) {
    const saves = [];
    page.on('request', (request) => request.method() === 'PATCH' && saves.push(JSON.parse(request.postData() ?? '{}')));
    await save(page);
    await page.waitForFunction(() => !document.querySelector('button[type=submit][disabled]'));
    await page.getByText('Saved.').first().waitFor();
    return saves;
}

try {
    const mine = await session();
    const theirs = await session();
    const stamp = Date.now();

    await mine.goto(`${base}/admin/users/create`);
    await name(mine).fill('Conflict Tester');
    await email(mine).fill(`conflict-${stamp}@example.com`);
    await mine.getByLabel('Password', { exact: true }).fill('a-password');
    await mine.getByRole('button', { name: 'Create', exact: true }).click();
    await mine.waitForURL(/\/admin\/users\/\d+\/edit$/);
    const edit = mine.url();
    await theirs.goto(edit);

    // They rename the user while this session changes only the email: the save merges their name.
    await name(theirs).fill('Their Name');
    await save(theirs);
    await email(mine).fill(`mine-${stamp}@example.com`);
    const saves = await saveMerging(mine);
    check(saves.length === 2, 'the overtaken save is sent again, merged');
    check(saves[1].version !== saves[0].version, 'the merged save carries the current version');
    check(saves[1].name === 'Their Name', 'the merged save keeps their name');
    check((await mine.getByRole('alertdialog').count()) === 0, 'changes to different fields open no dialog');
    await mine.reload();
    check((await name(mine).inputValue()) === 'Their Name', 'their name is saved');
    check((await email(mine).inputValue()) === `mine-${stamp}@example.com`, 'my email is saved');

    // Both rename the user: the save asks which name to keep, and takes theirs.
    await theirs.reload();
    await name(theirs).fill('Their Second Name');
    await save(theirs);
    await name(mine).fill('My Name');
    await save(mine);
    const dialog = mine.getByRole('alertdialog');
    await dialog.waitFor();
    check(await dialog.getByText('Someone else saved this record').isVisible(), 'overlapping changes open the dialog');
    check(await dialog.getByText('Their Second Name').isVisible(), 'the dialog shows their value');
    check(await dialog.getByText('My Name').isVisible(), 'the dialog shows mine');
    await dialog.getByRole('radio', { name: 'Take theirs' }).click();
    const resolved = mine.waitForResponse((response) => response.request().method() === 'PATCH');
    await dialog.getByRole('button', { name: 'Save', exact: true }).click();
    await resolved;
    await mine.getByText('Saved.').first().waitFor();
    await mine.reload();
    check((await name(mine).inputValue()) === 'Their Second Name', 'taking theirs saves their name');

    check(errors.length === 0, `no console errors (${errors.join('; ')})`);
} finally {
    await browser.close();
}
