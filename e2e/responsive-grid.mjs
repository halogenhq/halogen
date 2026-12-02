// E2E for the responsive layout of the demo Post form: its `Grid::columns(Breakpoints { md: Some(2), .. })` lays
// `status` and `tags` out side by side from the `md` breakpoint (48rem) up, and one under the other below it, while
// the form's own fields span all its columns.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/responsive-grid.mjs
//
// playwright-core is not a dependency of the repo: install it in a scratch directory. The script
// uses the Chromium in Playwright's cache unless CHROMIUM names an executable. It writes nothing.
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

/** The boxes of the grid items that hold the fields labelled `labels`, at the current width. */
function boxes(...labels) {
    return page.evaluate((labels) => {
        return labels.map((text) => {
            const label = [...document.querySelectorAll('form label')].find((label) => label.textContent === text);
            const item = label?.closest('[data-slot="grid"] > *');
            if (!item) throw new Error(`No grid item holds the field ${text}`);
            const { left, top, width } = item.getBoundingClientRect();
            return { left, top, width };
        });
    }, labels);
}

try {
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL(`${base}/admin`);

    for (const width of [1280, 800]) {
        await page.setViewportSize({ width, height: 900 });
        await page.goto(`${base}/admin/posts/create`);
        await page.getByLabel('Title', { exact: true }).waitFor();
        const [status, tags, title] = await boxes('Status', 'Tags', 'Title');
        check(
            status.top === tags.top && tags.left > status.left + status.width - 1,
            `at ${width}px, status and tags share a row in two columns`,
        );
        check(
            title.width > status.width + tags.width,
            `at ${width}px, the form's own field spans the grid's width`,
        );
    }

    for (const width of [700, 375]) {
        await page.setViewportSize({ width, height: 900 });
        await page.goto(`${base}/admin/posts/create`);
        await page.getByLabel('Title', { exact: true }).waitFor();
        const [status, tags] = await boxes('Status', 'Tags');
        check(
            tags.top > status.top && tags.left === status.left && tags.width === status.width,
            `at ${width}px, below md, tags sit under status in one column`,
        );
    }

    check(errors.length === 0, `no console errors${errors.length ? `: ${errors.join(' | ')}` : ''}`);
} finally {
    await browser.close();
}
