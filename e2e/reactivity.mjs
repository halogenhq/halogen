// E2E for field conditions on the demo Post form: `published_at` shows only while `published` is
// on, toggling it sends no request, a hidden field submits nothing, the form store submits JSON values, and a
// server error keeps the user's input and is linked to its field.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/reactivity.mjs
//
// playwright-core is not a dependency of the repo: install it in a scratch directory. The script
// uses the Chromium in Playwright's cache unless CHROMIUM names an executable. It creates two posts.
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
let requests = null;
page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
page.on('pageerror', (error) => errors.push(error.message));
page.on('request', (request) => {
    if (/:517\d\//.test(request.url())) viteRequests.push(request.url());
    requests?.push(`${request.method()} ${request.url()}`);
});

// The form's only switch: the Toggle for `published`.
const published = () => page.locator('form').getByRole('switch');
const publishedAt = () => page.getByLabel('Published at', { exact: true });

/** Opens the create page with the author and the title filled in. */
async function startPost(title) {
    await page.goto(`${base}/admin/posts/create`);
    await page.getByLabel('Title', { exact: true }).waitFor();
    await page.getByRole('combobox', { name: 'Author' }).click();
    await page.getByRole('option', { name: 'Test User', exact: true }).click();
    await page.getByLabel('Title', { exact: true }).fill(title);
}

/** Submits the form and returns the JSON it sent. */
async function send() {
    const request = page.waitForRequest(
        (request) => request.method() === 'POST' && new URL(request.url()).pathname === '/admin/posts',
    );
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    return JSON.parse((await request).postData() ?? '{}');
}

/** Creates the post and returns the JSON the form submitted. */
async function submit() {
    const body = await send();
    await page.getByText('Created.').waitFor();
    return body;
}

try {
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL(`${base}/admin`);

    // Toggling shows and hides the field in the browser alone.
    await startPost('Reactive draft');
    check(!(await publishedAt().isVisible()), 'published_at is hidden while published is off');
    requests = [];
    await published().click();
    await publishedAt().waitFor({ state: 'visible' });
    check(true, 'switching published on shows published_at');
    await published().click();
    await publishedAt().waitFor({ state: 'hidden' });
    check(true, 'switching published off hides it again');
    await published().click();
    await publishedAt().waitFor({ state: 'visible' });
    await page.waitForTimeout(300);
    check(requests.length === 0, `toggling sends no request${requests.length ? `: ${requests.join(', ')}` : ''}`);
    requests = null;

    // A field hidden after it was filled submits nothing.
    await publishedAt().fill('2026-12-02T10:30:00');
    await published().click();
    await publishedAt().waitFor({ state: 'hidden' });
    const draft = await submit();
    check(draft.published === false && !('published_at' in draft), 'a hidden published_at submits nothing');
    check(
        draft.status === 'draft' &&
            Array.isArray(draft.tags) &&
            draft.featured === false &&
            draft.visibility === 'public' &&
            draft.reading_time === null &&
            draft.source === 'panel' &&
            !('created_at' in draft),
        `the store submits each field's JSON value: ${JSON.stringify(draft)}`,
    );

    // A server error keeps what the user entered, and is linked to its field.
    await startPost('');
    await page.getByLabel('Reading time', { exact: true }).fill('5');
    await page.getByLabel('Title', { exact: true }).evaluate((input) => input.removeAttribute('required'));
    const rejected = await send();
    check(rejected.reading_time === 5, 'a number input submits a JSON number');
    const title = page.getByLabel('Title', { exact: true });
    await page.locator('#title-error').waitFor();
    check((await title.getAttribute('aria-describedby')) === 'title-error', "the title's error describes it");
    check(
        (await page.getByLabel('Reading time', { exact: true }).inputValue()) === '5',
        'the form keeps its values after a server error',
    );

    // A shown field submits its value.
    await startPost('Reactive post');
    await published().click();
    await publishedAt().fill('2026-12-02T10:30:00');
    const live = await submit();
    check(
        live.published === true && typeof live.published_at === 'string' && live.published_at.endsWith('Z'),
        `a shown published_at submits its instant: ${live.published_at}`,
    );

    check(viteRequests.length === 0, 'no requests go to a Vite dev server');
    check(errors.length === 0, `no console errors${errors.length ? `: ${errors.join(' | ')}` : ''}`);
} finally {
    await browser.close();
}
