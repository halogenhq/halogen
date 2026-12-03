// E2E for the meetup form's rich editor: formatting from the toolbar, a link, an attached image that uploads before
// the save, and the saved image shown again through its signed URL on the edit page.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/rich-editor.mjs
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

// A 1×1 PNG.
const png = Buffer.from(
    'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==',
    'base64',
);

const browser = await chromium.launch({ executablePath: chromiumPath() });
const page = await browser.newPage();
const errors = [];
page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
page.on('pageerror', (error) => errors.push(error.message));

const title = `Rich night ${Date.now().toString(36)}`;
const editor = () => page.getByRole('textbox', { name: 'Description' });
const toolbar = () => page.getByRole('toolbar', { name: 'Formatting of Description' });

try {
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL(`${base}/admin`);

    await page.goto(`${base}/admin/meetups/create`);
    await page.getByLabel('Title', { exact: true }).fill(title);
    await page.getByLabel('Starts at', { exact: true }).fill('18:30');

    // The toolbar formats what the user types next, and is one tab stop that the arrow keys move along.
    await editor().click();
    await page.keyboard.type('Welcome ');
    const bold = toolbar().getByRole('button', { name: 'Bold', exact: true });
    await bold.click();
    check((await bold.getAttribute('aria-pressed')) === 'true', 'the bold button is pressed once bold is on');
    await page.keyboard.type('everyone');
    check((await editor().locator('strong').textContent()) === 'everyone', 'the typed text is bold');
    await bold.focus();
    await page.keyboard.press('ArrowRight');
    const focused = await page.evaluate(() => document.activeElement?.getAttribute('aria-label'));
    check(focused === 'Italic', 'the right arrow moves to the next button');

    // A link applies to the selected word.
    await editor().click();
    await page.keyboard.press('End');
    await page.keyboard.down('Shift');
    for (let i = 0; i < 'everyone'.length; i++) await page.keyboard.press('ArrowLeft');
    await page.keyboard.up('Shift');
    await toolbar().getByRole('button', { name: 'Link', exact: true }).click();
    await page.getByLabel('Link address').fill('https://halogen.test/meetups');
    await page.getByRole('button', { name: 'Apply', exact: true }).click();
    check(
        (await editor().locator('a').getAttribute('href')) === 'https://halogen.test/meetups',
        'the link applies to the selection',
    );

    // An attached image uploads, then shows in the content with its token.
    await editor().click();
    await page.keyboard.press('End');
    await page.locator('input[type=file][accept="image/png,image/jpeg,image/gif,image/webp"]').setInputFiles({
        name: 'stage.png',
        mimeType: 'image/png',
        buffer: png,
    });
    await editor().locator('img[data-id]').waitFor();
    check(true, 'the attached image shows in the editor');

    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/meetups\/\d+\/edit$/);
    const image = editor().locator('img[data-id^="meetups/"]');
    await image.waitFor();
    check((await image.getAttribute('src'))?.includes('signature='), 'the saved image shows through a signed URL');
    check(
        (await editor().locator('a[href="https://halogen.test/meetups"] strong').textContent()) === 'everyone',
        'the saved content keeps its formatting and link',
    );
    check(
        await image.evaluate((element) => element.complete && element.naturalWidth > 0),
        'the signed URL serves the image',
    );

    check(errors.length === 0, `no console errors (${errors.join('; ')})`);
} finally {
    await browser.close();
}
