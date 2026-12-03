// E2E for the panel's shell (P23): the theme that the server paints from the `appearance` cookie with no
// script, the user menu's theme choice, the prompt before leaving a form with unsaved changes, and the toast
// of a save that failed, as its CSRF token expired or its record is gone, which keeps the create or edit form
// with its values unsaved.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/panel-shell.mjs
//
// See `support.mjs` for the browser. It saves nothing.
import { base, check, checkNoErrors, launch, logIn, watch } from './support.mjs';

/** Whether the page's background is dark, from its computed color. */
const isDark = (page) =>
    page.evaluate(() => {
        const probe = document.createElement('canvas').getContext('2d');
        probe.fillStyle = getComputedStyle(document.body).backgroundColor;
        probe.fillRect(0, 0, 1, 1);
        const [r, g, b] = probe.getImageData(0, 0, 1, 1).data;
        return (r + g + b) / 3 < 64;
    });

const browser = await launch();
const errors = [];

try {
    // Without JavaScript, what the browser paints first is what the server sent.
    const still = await browser.newContext({ javaScriptEnabled: false, colorScheme: 'light' });
    await still.addCookies([{ name: 'appearance', value: 'dark', url: base }]);
    const first = await still.newPage();
    await first.goto(`${base}/admin/login`);
    check(
        (await first.evaluate(() => document.documentElement.className)).split(' ').includes('dark'),
        'the server renders <html class="dark"> from the cookie',
    );
    check(await isDark(first), 'the first paint is dark, before any script runs');
    const scripts = await first.evaluate(() =>
        [...document.querySelectorAll('script')].map((script) => [script.type, script.src !== '']),
    );
    check(
        scripts.every(([type, src]) => (type === 'module' && src) || ['application/json', 'importmap'].includes(type)),
        `the page has no inline script: ${JSON.stringify(scripts)}`,
    );
    await still.close();

    const context = await browser.newContext({ colorScheme: 'light' });
    const page = await context.newPage();
    watch(page, errors);

    await logIn(page);
    check(!(await isDark(page)), 'the System theme follows a light system');

    // The user menu's choice applies at once, and the next page arrives in it from the server.
    await page.getByRole('button', { name: /test@example\.com/ }).click();
    await page.getByRole('menuitemradio', { name: 'Dark' }).click();
    check(await isDark(page), 'choosing Dark turns the page dark');
    const cookie = (await context.cookies()).find((each) => each.name === 'appearance');
    check(cookie?.value === 'dark' && cookie.path === '/', 'the choice is kept in the `appearance` cookie');
    await page.keyboard.press('Escape');
    const reload = await page.reload();
    check((await reload.text()).includes('class="h-full dark"'), 'the reloaded page comes dark from the server');
    await page.getByRole('button', { name: /test@example\.com/ }).click();
    await page.getByRole('menuitemradio', { name: 'Light' }).click();
    check(!(await isDark(page)), 'choosing Light turns it light again');
    await page.keyboard.press('Escape');

    // Leaving a form with unsaved changes asks first.
    await page.goto(`${base}/admin/categories/create`);
    await page.getByLabel('Name', { exact: true }).fill('Unsaved shell');
    const asked = [];
    page.once('dialog', (dialog) => {
        asked.push(dialog.message());
        dialog.dismiss();
    });
    await page.getByRole('link', { name: 'Posts' }).click();
    await page.waitForTimeout(300);
    check(
        asked[0] === "Leave this page? Your changes aren't saved." && page.url() === `${base}/admin/categories/create`,
        'a visit away from a dirty form asks, and staying keeps the form',
    );
    check(
        (await page.getByLabel('Name', { exact: true }).inputValue()) === 'Unsaved shell',
        'the form keeps what the user typed',
    );

    // A save whose CSRF token expired, as after the session timed out: the request carries a token the session
    // doesn't know, and no `Sec-Fetch-Site`, as over plain HTTP. Chromium adds that header to what it sends, so
    // Playwright sends the request in its stead, and the browser gets the response, redirect included.
    await page.route(`${base}/admin/categories`, async (route) => {
        if (route.request().method() !== 'POST') return route.continue();
        const headers = Object.fromEntries(
            Object.entries(await route.request().allHeaders()).filter(([name]) => !name.startsWith('sec-fetch-')),
        );
        const response = await route.fetch({ headers: { ...headers, 'x-xsrf-token': 'expired' }, maxRedirects: 0 });
        return route.fulfill({ response });
    });
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.getByText('The page expired, so nothing was saved. Try again.').waitFor();
    check(page.url() === `${base}/admin/categories/create`, 'an expired save stays on its page with a toast');
    check(
        (await page.getByLabel('Name', { exact: true }).inputValue()) === 'Unsaved shell',
        'the form keeps what the user typed after an expired save',
    );
    await page.unroute(`${base}/admin/categories`);

    // Accepting the prompt leaves.
    page.once('dialog', (dialog) => dialog.accept());
    await page.getByRole('link', { name: 'Posts' }).click();
    await page.waitForURL(`${base}/admin/posts`);
    check(true, 'accepting the prompt leaves the form');

    // An edit page keeps the user's values, still unsaved, across a save that expired and one whose record is
    // gone, rather than starting over from the record as stored.
    const update = `${base}/admin/categories/news`;
    const name = page.getByLabel('Name', { exact: true });
    await page.goto(`${update}/edit`);
    await name.fill('Unsaved news');
    const failedSaves = [
        ['an expired save', update, { 'x-xsrf-token': 'expired' }, 'The page expired, so nothing was saved.'],
        ['a save whose record is gone', `${update}-gone`, {}, 'The record no longer exists, so nothing was saved.'],
    ];
    for (const [save, url, rewrite, toast] of failedSaves) {
        await page.route(update, async (route) => {
            if (route.request().method() !== 'PATCH') return route.continue();
            // The expired save drops `Sec-Fetch-Site`, as the create page's above does.
            const headers = Object.fromEntries(
                Object.entries(await route.request().allHeaders()).filter(
                    ([header]) => !rewrite['x-xsrf-token'] || !header.startsWith('sec-fetch-'),
                ),
            );
            const response = await route.fetch({ url, headers: { ...headers, ...rewrite }, maxRedirects: 0 });
            return route.fulfill({ response });
        });
        await page.getByRole('button', { name: 'Save changes', exact: true }).click();
        await page.getByText(toast).waitFor();
        await page.unroute(update);
        check(page.url() === `${update}/edit`, `${save} stays on the edit page with a toast`);
        check((await name.inputValue()) === 'Unsaved news', `the edit form keeps what the user typed after ${save}`);
    }
    const stillAsked = [];
    page.once('dialog', (dialog) => {
        stillAsked.push(dialog.message());
        dialog.accept();
    });
    await page.getByRole('link', { name: 'Posts' }).click();
    await page.waitForURL(`${base}/admin/posts`);
    check(stillAsked.length === 1, 'the edit form is still unsaved after the failed saves, so leaving asks');
    await page.goto(`${update}/edit`);
    check((await name.inputValue()) === 'News', 'the failed saves wrote nothing');

    checkNoErrors(errors);
} finally {
    await browser.close();
}
