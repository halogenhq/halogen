// E2E for the password inputs of the demo User form: a server error keeps the password the user
// typed, a save that lands back on the edit page empties it, and a later save of another field
// sends a blank password, which keeps the user's.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/passwords.mjs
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
const page = await browser.newPage();
const errors = [];
const viteRequests = [];
page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
page.on('pageerror', (error) => errors.push(error.message));
page.on('request', (request) => /:517\d\//.test(request.url()) && viteRequests.push(request.url()));

const password = () => page.getByLabel('Password', { exact: true });

/** Saves the edit form, waits for the edit page it lands back on, and returns the JSON it sent. */
async function save() {
    const edit = page.url();
    const request = page.waitForRequest((request) => request.method() === 'PATCH');
    const landed = page.waitForResponse((response) => response.request().method() === 'GET' && response.url() === edit);
    await page.getByRole('button', { name: 'Save changes', exact: true }).click();
    await landed;
    return JSON.parse((await request).postData() ?? '{}');
}

try {
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL(`${base}/admin`);

    await page.goto(`${base}/admin/users/create`);
    await page.getByLabel('Name', { exact: true }).fill('Password Tester');
    await page.getByLabel('Email', { exact: true }).fill(`password-${Date.now()}@example.com`);
    await password().fill('first-password');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/users\/\d+\/edit$/);
    check((await password().inputValue()) === '', 'the edit page starts with an empty password');

    // A server error keeps the password the user typed.
    await password().fill('short');
    await password().evaluate((input) => input.removeAttribute('minlength'));
    await save();
    await page.locator('#password-error').waitFor();
    check((await password().inputValue()) === 'short', 'a server error keeps the typed password');

    // A save empties the password, which the saved record never carries.
    await password().fill('second-password');
    check((await save()).password === 'second-password', 'the save sends the new password');
    await page.waitForFunction(() => document.querySelector('#password')?.value === '');
    check(true, 'the save then empties the password');

    // A later save of another field sends a blank password, which keeps the user's.
    await page.getByLabel('Name', { exact: true }).fill('Password Tester Renamed');
    const renamed = await save();
    check(renamed.password === '', `a save of another field sends a blank password: ${JSON.stringify(renamed)}`);

    check(viteRequests.length === 0, 'no requests go to a Vite dev server');
    check(errors.length === 0, `no console errors${errors.length ? `: ${errors.join(' | ')}` : ''}`);
} finally {
    await browser.close();
}
