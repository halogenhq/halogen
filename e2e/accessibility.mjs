// E2E for the accessibility baseline (WCAG 2.2 AA): axe finds no serious or critical violation on the
// login, list, create, edit and View pages, in light and dark mode; the skip link; the focus and the
// announcement after a visit; the focus on the first invalid field after a failed save; `aria-sort`;
// the focus returning to a dialog's trigger; and the focus after a delete.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/accessibility.mjs
//
// playwright-core is not a dependency of the repo: install it in a scratch directory. axe-core is
// read from `packages/react/node_modules` (`npm ci` there) unless AXE_CORE names `axe.min.js`. The
// script uses the Chromium in Playwright's cache unless CHROMIUM names an executable. It creates and
// deletes two categories.
import { readdirSync } from 'node:fs';
import { createRequire } from 'node:module';
import { homedir } from 'node:os';
import { join } from 'node:path';

const require = createRequire(import.meta.url);
const { chromium } = require(process.env.PLAYWRIGHT_CORE ?? 'playwright-core');
const axePath =
    process.env.AXE_CORE ??
    createRequire(new URL('../../../packages/react/package.json', import.meta.url)).resolve('axe-core/axe.min.js');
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

async function newPage(colorScheme) {
    const page = await (await browser.newContext({ colorScheme })).newPage();
    page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
    page.on('pageerror', (error) => errors.push(error.message));
    return page;
}

/** Runs axe against WCAG 2.2 A and AA, and checks that it finds nothing serious or critical. */
async function audit(page, name) {
    await page.waitForLoadState('networkidle');
    if (!(await page.evaluate(() => 'axe' in window))) await page.addScriptTag({ path: axePath });
    const violations = await page.evaluate(async () => {
        const tags = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22a', 'wcag22aa'];
        const { violations } = await window.axe.run(document, { runOnly: { type: 'tag', values: tags } });
        return violations
            .filter((violation) => violation.impact === 'serious' || violation.impact === 'critical')
            .map((violation) => `${violation.id}: ${violation.nodes.map((node) => node.target.join(' ')).join(', ')}`);
    });
    check(
        violations.length === 0,
        `axe finds no serious violation on ${name}${violations.length ? `:\n  ${violations.join('\n  ')}` : ''}`,
    );
}

async function logIn(page) {
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL(`${base}/admin`);
}

/** The accessible name, or else the text, of the element that has the focus. */
const focused = (page) =>
    page.evaluate(() => {
        const element = document.activeElement;
        return element?.getAttribute('aria-label') ?? element?.id ?? element?.textContent?.trim() ?? '';
    });

async function createCategory(page, name) {
    await page.goto(`${base}/admin/categories/create`);
    await page.getByLabel('Name', { exact: true }).fill(name);
    await page.getByLabel('Slug', { exact: true }).fill(name.toLowerCase().replace(/\W+/g, '-'));
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/categories\/[^/]+\/edit$/);
}

try {
    for (const colorScheme of ['light', 'dark']) {
        const page = await newPage(colorScheme);
        await page.goto(`${base}/admin/login`);
        await audit(page, `the login page (${colorScheme})`);
        await logIn(page);
        await page.goto(`${base}/admin/posts`);
        await audit(page, `the list (${colorScheme})`);
        const edit = await page.locator('tbody a[href$="/edit"]').first().getAttribute('href');
        await page.goto(`${base}/admin/posts/create`);
        await audit(page, `the create page (${colorScheme})`);
        await page.goto(`${base}${edit}`);
        await audit(page, `the edit page (${colorScheme})`);
        await page.goto(`${base}${edit.replace(/\/edit$/, '')}`);
        await audit(page, `the View page (${colorScheme})`);
        await page.context().close();
    }

    const page = await newPage('light');
    await logIn(page);

    // The skip link is the first stop, and leads past the sidebar to the page's heading.
    await page.goto(`${base}/admin/posts`);
    await page.locator('tbody tr').first().waitFor();
    await page.keyboard.press('Tab');
    const skip = page.getByRole('link', { name: 'Skip to content' });
    check(await skip.evaluate((link) => link === document.activeElement), 'the skip link takes the focus first');
    check(await skip.isVisible(), 'the focused skip link shows');
    await page.keyboard.press('Enter');
    check((await focused(page)) === 'halogen-content', 'the skip link moves the focus to the heading');
    check(!page.url().includes('#'), 'the skip link leaves the URL alone');

    // A visit moves the focus to the new page's heading, and announces its title.
    await page.locator('[data-slot="sidebar"]').getByRole('link', { name: 'Categories', exact: true }).click();
    await page.waitForURL(`${base}/admin/categories`);
    await page.waitForFunction(() => document.activeElement?.tagName === 'H1');
    check((await page.locator('h1').innerText()) === 'Categories', 'a visit focuses the new heading');
    await page.getByRole('status').filter({ hasText: 'Categories · Admin' }).waitFor();
    check(true, "a visit announces the new page's title");
    await page.goBack();
    await page.waitForURL(`${base}/admin/posts`);
    await page.waitForFunction(() => document.activeElement?.textContent === 'Posts');
    check(true, 'going back focuses the heading too');

    // Sortable headers say how they sort.
    const header = page.locator('thead th').filter({ has: page.getByRole('button', { name: 'Title' }) });
    check((await header.getAttribute('aria-sort')) === 'none', 'an unsorted column is aria-sort=none');
    await header.getByRole('button').click();
    await page.waitForURL(/sort=title/);
    await page.waitForFunction(
        () => document.querySelector('th[aria-sort="ascending"]')?.textContent?.includes('Title') ?? false,
    );
    check(true, 'the sorted column is aria-sort=ascending');
    check(
        (await page.locator('thead th:not([aria-sort])').count()) > 0,
        'a column that does not sort has no aria-sort',
    );

    // A save that the server rejects, here for a slug that the seeded "News" has, focuses the first invalid field.
    await page.goto(`${base}/admin/categories/create`);
    await page.getByLabel('Name', { exact: true }).fill('A11y');
    await page.getByLabel('Slug', { exact: true }).fill('news');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForFunction(() => document.activeElement?.getAttribute('aria-invalid') === 'true');
    check((await focused(page)) === 'slug', 'a failed save focuses the first invalid field');
    await audit(page, 'the create page with errors');

    // A dialog returns the focus to its trigger, and a delete moves it to the next row, or else the caption.
    // A delete redirects to the list without its query, so this list has none.
    const run = `a11y${Date.now().toString(36)}`;
    for (const suffix of ['a', 'b', 'c']) await createCategory(page, `${run}${suffix}`);
    await page.goto(`${base}/admin/categories`);
    await page.locator('tbody tr').first().waitFor();
    const names = () => page.locator('tbody tr td:nth-child(2)').allInnerTexts();
    const before = await names();
    const index = before.indexOf(`${run}a`);
    const row = page.locator('tbody tr').nth(index);
    const trigger = row.getByRole('button', { name: 'Open actions' });
    await trigger.click();
    await page.getByRole('menuitem', { name: 'Delete' }).click();
    await page.getByRole('alertdialog').waitFor();
    await page.keyboard.press('Escape');
    await page.getByRole('alertdialog').waitFor({ state: 'detached' });
    check(
        await trigger.evaluate((button) => button === document.activeElement),
        'closing a dialog refocuses its trigger',
    );

    await trigger.click();
    await page.getByRole('menuitem', { name: 'Delete' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Delete' }).click();
    await page.waitForFunction((name) => !document.querySelector('tbody')?.innerText.includes(name), `${run}a`);
    const expected = before[index + 1] ?? before[index - 1];
    await page.waitForFunction(
        (name) =>
            document.activeElement?.closest('tr[data-record-row]')?.querySelector('td:nth-child(2)')?.innerText ===
            name,
        expected,
    );
    check(true, 'a delete focuses the row that took its place');

    // A bulk delete that leaves the list empty focuses its caption.
    await page.goto(`${base}/admin/categories?search=${run}`);
    await page.locator('tbody tr').nth(1).waitFor();
    await page.getByRole('checkbox', { name: 'Select page' }).click();
    await page.getByRole('button', { name: 'Delete selected' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Delete' }).click();
    await page.getByText('No categories found.').waitFor();
    await page.waitForFunction(() => document.activeElement?.tagName === 'CAPTION');
    check(true, 'a delete that leaves no row focuses the caption');

    check(errors.length === 0, `no console errors${errors.length ? `: ${errors.join(' | ')}` : ''}`);
} finally {
    await browser.close();
}
