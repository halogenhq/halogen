// E2E for field behaviour: a category's slug follows its name until the user edits the slug, on the create page
// and on the edit page, and the Post form shows its canonical URL disabled, with a hint, and never submits it.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/field-behaviour.mjs
//
// playwright-core is not a dependency of the repo: install it in a scratch directory. The script
// uses the Chromium in Playwright's cache unless CHROMIUM names an executable. It creates two
// categories and saves the first post.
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

const name = () => page.getByLabel('Name', { exact: true });
const slug = () => page.getByLabel('Slug', { exact: true });
const run = Date.now().toString(36);

try {
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL(`${base}/admin`);

    // The slug follows the name as the user types it, until the user edits the slug.
    await page.goto(`${base}/admin/categories/create`);
    await name().pressSequentially(`Rust News ${run}`);
    check((await slug().inputValue()) === `rust-news-${run}`, 'the slug follows the name');
    check(
        (await page.getByText('Follows the name until you edit it').count()) === 1,
        "the slug's hint shows beside its label",
    );
    await slug().fill(`rust-${run}`);
    await name().pressSequentially(' Weekly');
    check((await slug().inputValue()) === `rust-${run}`, 'an edited slug no longer follows the name');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(`${base}/admin/categories/rust-${run}/edit`);
    check(true, 'the category saves with the edited slug');

    // On the edit page, a slug that isn't the name's starts edited, and one that is follows it.
    await name().fill(`Renamed ${run}`);
    check((await slug().inputValue()) === `rust-${run}`, "a stored slug that isn't the name's stays");
    await page.goto(`${base}/admin/categories/create`);
    await name().fill(`Go ${run}`);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(`${base}/admin/categories/go-${run}/edit`);
    await name().fill(`Go Weekly ${run}`);
    check((await slug().inputValue()) === `go-weekly-${run}`, "a stored slug that is the name's follows it");

    // A disabled field shows its hint, and the form never submits it.
    await page.goto(`${base}/admin/posts`);
    const edit = await page.locator('tbody a[href$="/edit"]').first().getAttribute('href');
    await page.goto(`${base}${edit}`);
    const canonical = page.getByLabel('Canonical URL', { exact: true });
    await canonical.waitFor();
    check(await canonical.isDisabled(), 'the canonical URL is disabled');
    check((await page.getByText('Set on import').count()) === 1, 'its hint shows beside its label');
    check(
        (await canonical.getAttribute('aria-describedby'))?.includes('canonical_url-hint'),
        'its hint describes it',
    );
    const save = page.waitForRequest((request) => request.method() === 'PATCH');
    await page.getByRole('button', { name: 'Save changes', exact: true }).click();
    const body = JSON.parse((await save).postData() ?? '{}');
    check(!('canonical_url' in body) && 'title' in body, 'a disabled field submits nothing');
    await page.getByText('Saved.').waitFor();

    check(errors.length === 0, `no console errors${errors.length ? `: ${errors.join('; ')}` : ''}`);
} finally {
    await browser.close();
}
