// E2E for dependent options on the demo Post form: the subcategory select loads the children of the chosen
// category from the field-options endpoint, once per change, drops a choice that a new category doesn't offer, submits
// its choice, and shows it by its label on the edit page.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, whose categories are News and
// its child Releases, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/dependent-options.mjs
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
const viteRequests = [];
// The parents that the subcategory's options were loaded for, in order.
const loads = [];
page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
page.on('pageerror', (error) => errors.push(error.message));
page.on('request', (request) => {
    const url = new URL(request.url());
    if (/:517\d$/.test(url.host)) viteRequests.push(request.url());
    if (url.pathname === '/admin/posts/fields/subcategory_id/options') loads.push(url.searchParams.get('parent'));
});
let answered = 0;
page.on('response', (response) => {
    if (new URL(response.url()).pathname === '/admin/posts/fields/subcategory_id/options') answered += 1;
});

const subcategory = () => page.getByRole('combobox', { name: 'Subcategory', exact: true });

/** Chooses the post's category from the relationship select. */
async function chooseCategory(name) {
    await page.getByRole('combobox', { name: 'Category', exact: true }).click();
    await page.getByRole('option', { name, exact: true }).click();
}

/** Waits until the subcategory's options have loaded `count` times in all, and checks that no other load follows. */
async function loaded(count) {
    for (let waited = 0; answered < count && waited < 5000; waited += 50) await page.waitForTimeout(50);
    await page.waitForTimeout(400);
    check(loads.length === count, `the options load once per change (${loads.length} of ${count})`);
}

try {
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL(`${base}/admin`);

    await page.goto(`${base}/admin/posts/create`);
    await page.getByLabel('Title', { exact: true }).waitFor();
    await page.getByRole('combobox', { name: 'Author' }).click();
    await page.getByRole('option', { name: 'Test User', exact: true }).click();
    await page.getByLabel('Title', { exact: true }).fill('Filed post');
    await page.waitForTimeout(400);
    check(loads.length === 0, 'a subcategory without a category loads no options');

    await chooseCategory('News');
    await loaded(1);
    await subcategory().click();
    await page.getByRole('option', { name: 'Releases', exact: true }).click();
    check((await subcategory().textContent()).includes('Releases'), 'the subcategory offers the children of News');

    // Releases has no children, so the subcategory chosen under News no longer stands.
    await chooseCategory('Releases');
    await loaded(2);
    check(!(await subcategory().textContent()).includes('Releases'), 'a new category drops a choice it does not offer');

    await chooseCategory('News');
    await loaded(3);
    await subcategory().click();
    await page.getByRole('option', { name: 'Releases', exact: true }).click();
    const request = page.waitForRequest(
        (request) => request.method() === 'POST' && new URL(request.url()).pathname === '/admin/posts',
    );
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    const body = JSON.parse((await request).postData() ?? '{}');
    check(
        body.category_id === loads[2] && typeof body.subcategory_id === 'string',
        `the form submits the category and its subcategory: ${body.category_id}, ${body.subcategory_id}`,
    );
    await page.getByText('Created.').waitFor();
    await page.waitForURL(/\/admin\/posts\/\d+\/edit$/);

    await page.waitForFunction(() => document.getElementById('subcategory_id')?.textContent?.includes('Releases'));
    check(loads.length === 4 && loads[3] === loads[2], 'the edit page loads the options of its category at once');
    check(true, 'the edit page shows the subcategory by its label');

    check(viteRequests.length === 0, 'no requests go to a Vite dev server');
    check(errors.length === 0, `no console errors${errors.length ? `: ${errors.join(' | ')}` : ''}`);
} finally {
    await browser.close();
}
