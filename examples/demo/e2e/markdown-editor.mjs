// E2E for the meetup form's Markdown editor: the toolbar and its shortcut wrap the selection, Markdown typed and
// undone on the textarea's own undo stack, a preview that renders it sanitized, and the Markdown saved as written.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/markdown-editor.mjs
//
// playwright-core is not a dependency of the repo: install it in a scratch directory. The script
// uses the Chromium in Playwright's cache unless CHROMIUM names an executable. It creates a meetup.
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

const title = `Markdown night ${Date.now().toString(36)}`;
const notes = () => page.getByLabel('Notes', { exact: true });
const select = (start, end) => notes().evaluate((element, [start, end]) => element.setSelectionRange(start, end), [start, end]);

try {
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL(`${base}/admin`);

    await page.goto(`${base}/admin/meetups/create`);
    await page.getByLabel('Title', { exact: true }).fill(title);
    await page.getByLabel('Starts at', { exact: true }).fill('18:30');

    // The toolbar wraps the selection, and the textarea's own undo takes it back.
    await notes().click();
    await page.keyboard.type('Bring snacks');
    await select(6, 12);
    const toolbar = page.getByRole('toolbar', { name: 'Formatting of Notes' });
    await toolbar.getByRole('button', { name: 'Bold', exact: true }).click();
    check((await notes().inputValue()) === 'Bring **snacks**', 'bold wraps the selection');
    await toolbar.getByRole('button', { name: 'Undo', exact: true }).click();
    check((await notes().inputValue()) === 'Bring snacks', 'undo takes the bold back');
    await select(6, 12);
    await page.keyboard.press('ControlOrMeta+B');
    check((await notes().inputValue()) === 'Bring **snacks**', 'the shortcut wraps the selection');

    // A block button prefixes the line, and the preview renders the Markdown without its scripts.
    // The caret goes to the end by its offset, as `End` doesn't move it on macOS.
    await select(16, 16);
    await page.keyboard.type('\nAgenda<img src="data:," onerror="window.pwned=1">');
    await toolbar.getByRole('button', { name: 'Heading', exact: true }).click();
    check((await notes().inputValue()).includes('\n## Agenda<img'), 'heading prefixes the line');
    await page.getByRole('tab', { name: 'Preview' }).click();
    const preview = page.getByRole('tabpanel');
    await preview.getByRole('heading', { name: 'Agenda' }).waitFor();
    check((await preview.locator('strong').textContent()) === 'snacks', 'the preview renders the Markdown');
    check(
        (await preview.locator('img').getAttribute('onerror')) === null && !(await page.evaluate(() => window.pwned)),
        'the preview drops the event handler',
    );

    await page.getByRole('tab', { name: 'Write' }).click();
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/meetups\/\d+\/edit$/);
    check(
        (await notes().inputValue()) === 'Bring **snacks**\n## Agenda<img src="data:," onerror="window.pwned=1">',
        'the Markdown saves as written',
    );

    check(errors.length === 0, `no console errors (${errors.join('; ')})`);
} finally {
    await browser.close();
}
