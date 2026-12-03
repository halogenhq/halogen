// E2E for Tabs and the Wizard (P29): the User form's tabs, which keep the open tab in the URL and
// mark a tab whose field fails to save, and the comment wizard, whose "Next" asks the server to
// validate the step over Precognition, writes nothing, and opens the next step only once it passes.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/tabs-and-wizard.mjs
//
// playwright-core is not a dependency of the repo: install it in a scratch directory. The script
// uses the Chromium in Playwright's cache unless CHROMIUM names an executable. It creates a user
// whose email is unique to the run, and a comment on the first post.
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
const precognition = [];
page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
page.on('pageerror', (error) => errors.push(error.message));
page.on('request', (request) => {
    if (/:517\d\//.test(request.url())) viteRequests.push(request.url());
    if (request.headers()['precognition'] === 'true') precognition.push(request);
});

const tab = (name) => page.getByRole('tab', { name });
const selected = async (name) => (await tab(name).getAttribute('aria-selected')) === 'true';

try {
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL(`${base}/admin`);

    // Tabs: the open tab follows the URL, and a field that fails to save marks its tab.
    await page.goto(`${base}/admin/users/create`);
    check(await selected('Profile'), 'the first tab opens');
    await tab('Recovery').click();
    await page.waitForURL(`${base}/admin/users/create?tab=recovery`);
    check(await page.getByLabel('Recovery code').isVisible(), 'a tab shows its fields and the URL names it');
    await page.reload();
    check(await selected('Recovery'), 'a reload opens the tab that the URL names');

    await page.getByRole('button', { name: 'Create', exact: true }).click();
    check(await selected('Profile'), "the tab of a field that fails the browser's validation opens");
    await page.getByLabel('Name', { exact: true }).fill('Tab Tester');
    // Taken by the seeded user, which only the server knows.
    await page.getByLabel('Email', { exact: true }).fill('test@example.com');
    await page.getByLabel('Password', { exact: true }).fill('a-password');
    await tab('Recovery').click();
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await tab(/Profile.*1 error/).waitFor();
    check(true, 'a field that fails to save marks its inactive tab');
    check(await selected('Recovery'), 'the open tab stays open after the failed save');
    check(!(await tab('Recovery').textContent()).includes('error'), 'a tab without errors has no badge');

    // The wizard: a step with invalid input sends one Precognition request, writes nothing, and stays.
    await page.goto(`${base}/admin/comments/create`);
    check(!(await page.getByRole('button', { name: 'Create', exact: true }).isVisible()), 'only the last step submits');
    const rejected = page.waitForResponse((response) => response.request().headers()['precognition'] === 'true');
    await page.getByRole('button', { name: 'Next' }).click();
    const response = await rejected;
    check(response.status() === 422, 'the server rejects the step');
    check(response.headers()['precognition'] === 'true', 'the answer is a Precognition answer');
    await page.getByText('The post field is required.').waitFor();
    check(precognition.length === 1, 'the step makes one Precognition request');
    check(precognition[0].headers()['precognition-validate-only'] === 'post_id', "it validates the step's fields only");
    check(new URL(page.url()).searchParams.get('step') === null, "the step doesn't advance");

    await page.getByRole('combobox', { name: 'Post' }).click();
    await page.getByRole('option').first().click();
    const accepted = page.waitForResponse((response) => response.request().headers()['precognition'] === 'true');
    await page.getByRole('button', { name: 'Next' }).click();
    check((await accepted).status() === 204, 'the server accepts the valid step');
    await page.getByLabel('Body').waitFor();
    await page.waitForURL(/[?&]step=comment/);
    check(true, 'the next step opens, and the URL names it');

    await page.getByLabel('Body').fill('A comment from the wizard.');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/comments\/\d+\/edit$/);
    check(precognition.length === 2, 'the save itself is no Precognition request');
    check(true, 'the last step saves the comment');

    check(errors.filter((error) => !error.includes('422')).length === 0, `no console errors: ${errors.join(' | ')}`);
    check(viteRequests.length === 0, 'no requests to Vite');
} finally {
    await browser.close();
}
