// The panel's shell: the theme that the server paints from the `appearance` cookie with no script, the user menu's
// theme choice, the prompt before leaving a form with unsaved changes, and the toast of a save that failed, as its
// CSRF token expired or its record is gone, which keeps the create or edit form with its values unsaved, and the logo
// and a figure that lead out of the panel, where the browser goes. It saves nothing.
import type { Page, Route } from '@playwright/test';

import { changeProps, expect, openDashboard, signIn, test, toast } from './support';

test.use({ colorScheme: 'light' });

/** Whether the page's background is dark, from its computed color. */
const isDark = (page: Page) =>
    page.evaluate(() => {
        const probe = document.createElement('canvas').getContext('2d')!;
        probe.fillStyle = getComputedStyle(document.body).backgroundColor;
        probe.fillRect(0, 0, 1, 1);
        const [r, g, b] = probe.getImageData(0, 0, 1, 1).data;
        return (r + g + b) / 3 < 64;
    });

/**
 * Sends the request in the browser's stead, as a save whose CSRF token expired, as after the session timed out: it
 * carries a token the session doesn't know, and no `Sec-Fetch-Site`, as over plain HTTP. Chromium adds that header to
 * what it sends, so Playwright sends the request, and the browser gets the response, redirect included.
 */
async function expire(route: Route, url?: string) {
    const headers = Object.fromEntries(
        Object.entries(await route.request().allHeaders()).filter(([name]) => !name.startsWith('sec-fetch-')),
    );
    const response = await route.fetch({ url, headers: { ...headers, 'x-xsrf-token': 'expired' }, maxRedirects: 0 });
    return route.fulfill({ response });
}

test('the first paint follows the appearance cookie, with no script', async ({ browser, baseURL }) => {
    const still = await browser.newContext({ javaScriptEnabled: false });
    await still.addCookies([{ name: 'appearance', value: 'dark', url: baseURL }]);
    const page = await still.newPage();
    await page.goto('/admin/login');
    await expect(page.getByRole('document'), 'the server renders <html class="dark"> from the cookie').toHaveClass(
        /\bdark\b/,
    );
    expect(await isDark(page), 'the first paint is dark, before any script runs').toBe(true);
    const scripts = await page.evaluate(() =>
        [...document.querySelectorAll('script')].map((script) => [script.type, script.src !== ''] as const),
    );
    for (const [type, src] of scripts) {
        expect(
            (type === 'module' && src) || ['application/json', 'importmap'].includes(type),
            `the page has no inline script: ${JSON.stringify(scripts)}`,
        ).toBe(true);
    }
});

test('the theme choice, the prompt before leaving and a failed save', async ({ page, context }) => {
    await signIn(page, 'admin');
    await openDashboard(page);
    expect(await isDark(page), 'the System theme follows a light system').toBe(false);

    // The user menu's choice applies at once, and the next page arrives in it from the server.
    await page.getByRole('button', { name: /test@example\.com/ }).click();
    await page.getByRole('menuitemradio', { name: 'Dark' }).click();
    expect(await isDark(page), 'choosing Dark turns the page dark').toBe(true);
    const cookie = (await context.cookies()).find((each) => each.name === 'appearance');
    expect(cookie, 'the choice is kept in the `appearance` cookie').toMatchObject({ value: 'dark', path: '/' });
    await page.keyboard.press('Escape');
    const reload = await page.reload();
    expect(await reload!.text(), 'the reloaded page comes dark from the server').toContain('class="h-full dark"');
    await page.getByRole('button', { name: /test@example\.com/ }).click();
    await page.getByRole('menuitemradio', { name: 'Light' }).click();
    expect(await isDark(page), 'choosing Light turns it light again').toBe(false);
    await page.keyboard.press('Escape');

    // Leaving a form with unsaved changes asks first.
    await page.goto('/admin/forge/venues/create');
    const venueName = page.getByLabel('Name', { exact: true });
    await venueName.fill('Unsaved shell');
    const leaving = page.getByRole('alertdialog', { name: 'Discard your changes?' });
    await page.getByRole('link', { name: 'Posts', exact: true }).click();
    await expect(leaving, 'a visit away from a dirty form asks').toBeVisible();
    await leaving.getByRole('button', { name: 'Keep editing' }).click();
    await expect(leaving).toBeHidden();
    await expect(page, 'staying keeps the form').toHaveURL('/admin/forge/venues/create');
    await expect(venueName, 'the form keeps what the user typed').toHaveValue('Unsaved shell');

    // A save whose CSRF token expired.
    await page.route('/admin/forge/venues', (route) =>
        route.request().method() === 'POST' ? expire(route) : route.continue(),
    );
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await toast(page, 'The page expired, so nothing was saved. Try again.').waitFor();
    await expect(page, 'an expired save stays on its page with a toast').toHaveURL('/admin/forge/venues/create');
    await expect(venueName, 'the form keeps what the user typed after an expired save').toHaveValue('Unsaved shell');
    await page.unroute('/admin/forge/venues');

    // Accepting the prompt leaves.
    await page.getByRole('link', { name: 'Posts', exact: true }).click();
    await leaving.getByRole('button', { name: 'Discard changes' }).click();
    await page.waitForURL('/admin/forge/posts');

    // An edit page keeps the user's values, still unsaved, across a save that expired and one whose record is gone,
    // rather than starting over from the record as stored.
    const update = '/admin/forge/venues/1';
    const name = page.getByLabel('Name', { exact: true });
    await page.goto(`${update}/edit`);
    await name.fill('Unsaved loft');
    const failedSaves = [
        {
            save: 'an expired save',
            route: (route: Route) => expire(route),
            message: 'The page expired, so nothing was saved.',
        },
        {
            save: 'a save whose record is gone',
            route: async (route: Route) => {
                const url = new URL(`${update}-gone`, route.request().url()).href;
                return route.fulfill({ response: await route.fetch({ url, maxRedirects: 0 }) });
            },
            message: 'The record no longer exists, so nothing was saved',
        },
    ];
    for (const { save, route, message } of failedSaves) {
        await page.route(update, (each) => (each.request().method() === 'PATCH' ? route(each) : each.continue()));
        await page.getByRole('button', { name: 'Save changes', exact: true }).click();
        await toast(page, message).waitFor();
        await page.unroute(update);
        await expect(page, `${save} stays on the edit page with a toast`).toHaveURL(`${update}/edit`);
        await expect(name, `the edit form keeps what the user typed after ${save}`).toHaveValue('Unsaved loft');
    }
    await page.getByRole('link', { name: 'Posts', exact: true }).click();
    await expect(leaving, 'the edit form is still unsaved after the failed saves, so leaving asks').toBeVisible();
    await leaving.getByRole('button', { name: 'Discard changes' }).click();
    await page.waitForURL('/admin/forge/posts');
    await page.goto(`${update}/edit`);
    await expect(name, 'the failed saves wrote nothing').toHaveValue('The Forge Loft');
});

test('the logo and a figure open an address outside the panel in place of it', async ({ page }) => {
    await signIn(page, 'admin');
    await page.route('**/analytics', (route) =>
        route.fulfill({ contentType: 'text/html', body: '<!doctype html><title>Analytics</title><h1>Analytics</h1>' }),
    );
    await changeProps(page, (props) => {
        if (props.panel) Object.assign(props.panel, { homeUrl: '/analytics' });
        const overview = props['widget:audience-overview'] as { stats: { url?: string }[] } | undefined;
        for (const stat of overview?.stats ?? []) if (stat.url) stat.url = '/analytics';
    });
    const sidebar = page.getByRole('complementary', { name: 'Sidebar' });
    for (const link of [
        page.getByRole('link', { name: 'Pending comments', exact: true }),
        sidebar.getByRole('link').first(),
    ]) {
        await openDashboard(page);
        await link.click();
        await page.waitForURL('/analytics');
        await expect(page.getByRole('heading', { name: 'Analytics' })).toBeVisible();
    }
    await page.unrouteAll({ behavior: 'ignoreErrors' });
});
