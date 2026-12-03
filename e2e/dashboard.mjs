// E2E for the dashboard (P11): its widgets load after the page, from skeletons; the stats overview,
// the activity chart with its table of values, and the latest posts' table, whose pages keep apart
// from the page's own query; an invalid filter shows its error while the widgets still load; the tag
// list's widget, which follows the list's search; and axe finds no serious or critical violation
// (WCAG 2.2 AA) in light and dark mode.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/dashboard.mjs
//
// playwright-core is not a dependency of the repo: install it in a scratch directory. axe-core is
// read from `packages/react/node_modules` (`npm ci` there) unless AXE_CORE names `axe.min.js`. The
// script uses the Chromium in Playwright's cache unless CHROMIUM names an executable. It changes no
// data.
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

try {
    const page = await newPage('light');
    await logIn(page);

    const activity = page.getByRole('region', { name: 'Activity' });
    await activity.locator('[data-slot=chart] svg').first().waitFor();
    check(true, 'the activity chart draws once its data loads');
    await page.locator('section [role=status]').first().waitFor({ state: 'detached' });
    check(true, 'no widget still shows its skeleton');
    await page.getByText('New posts this week').waitFor();
    check(true, 'the stats overview shows its figures');
    check(
        (await activity.locator('[data-slot=chart]').getAttribute('aria-hidden')) === null &&
            (await activity.locator('[aria-hidden=true] [data-slot=chart]').count()) === 1,
        'the drawing is hidden from assistive technology',
    );
    await activity.getByText('Show the data').click();
    const rows = await activity.getByRole('table').getByRole('row').count();
    check(rows === 31, `the table of values has a row per day of the last 30, under its header (${rows})`);
    check(
        (await activity.getByRole('columnheader', { name: 'Comments' }).count()) === 1,
        'the table has a column per dataset',
    );

    const latest = page.getByRole('region', { name: 'Latest posts' });
    await latest.getByRole('table').waitFor();
    check(true, 'the latest posts show in the post table');
    const next = latest.getByRole('link', { name: /next/i }).or(latest.getByRole('button', { name: /next/i }));
    if ((await next.count()) > 0 && (await next.first().isEnabled())) {
        await next.first().click();
        await page.waitForURL(/latest-posts%5Bcursor%5D|latest-posts\[cursor\]/);
        check(!new URL(page.url()).searchParams.has('cursor'), "the table's page keeps under its own name");
    }
    await audit(page, 'the dashboard');

    const dark = await newPage('dark');
    await logIn(dark);
    await dark.getByRole('region', { name: 'Activity' }).locator('[data-slot=chart] svg').first().waitFor();
    await audit(dark, 'the dashboard in dark mode');

    await page.goto(`${base}/admin?filters[status]=archived`);
    await page.getByRole('region', { name: 'Latest posts' }).getByRole('table').waitFor();
    const filters = page.getByRole('form', { name: 'Filters' });
    const status = filters.getByRole('combobox', { name: 'Status' });
    check((await status.getAttribute('aria-invalid')) === 'true', 'an invalid filter shows its error');
    await filters.getByRole('button', { name: 'Reset' }).click();
    await page.waitForURL(`${base}/admin`);
    check((await status.getAttribute('aria-invalid')) !== 'true', 'Reset clears the filters and their errors');

    // The tags' widget counts what the list's search finds, so a search reloads it with the records.
    await page.goto(`${base}/admin/tags`);
    await page.locator('section [role=status]').first().waitFor({ state: 'detached' });
    check((await page.getByText(/Named like/).count()) === 0, "the tags' widget counts every tag without a search");
    await page.getByRole('textbox', { name: 'Search' }).fill('Rust');
    await page.waitForURL(/search=Rust/);
    await page.getByText('Named like “Rust”').waitFor();
    check(true, "a search updates the tags' widget");

    check(errors.length === 0, `the browser logged no error${errors.length ? `:\n  ${errors.join('\n  ')}` : ''}`);
} finally {
    await browser.close();
}
