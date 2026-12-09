// What the newsroom sees before the network answers: the panel's shell on a cold load of the posts list, before the
// bundle runs, and the empty post form at once after New post, before its page arrives. New post waits for the list's
// own reloads as its first paint settles (its tabs' counts, the navigation's badges, its widget's data): in Inertia
// 3.11 one that answers while the instant visit resolves the create page's component takes the page over, and the
// form then shows only once the server answers (P42's notes, an upstream ask).
import type { Page, Route } from '@playwright/test';

import { expect, logIn, test } from './support';

/** Holds the requests that `url` matches until the returned function releases them, as a throttled network would. */
async function hold(page: Page, url: string | RegExp) {
    let release!: () => void;
    const released = new Promise<void>((resolve) => (release = resolve));
    await page.route(url, async (route: Route) => {
        await released;
        await route.continue();
    });
    return release;
}

test('a cold load of the posts list paints the shell before the bundle runs', async ({ page, renderer }) => {
    await logIn(page);
    const release = await hold(page, new RegExp(`/vendor/halogen-${renderer}/app\\.js`));
    await page.goto('/admin/forge/posts', { waitUntil: 'commit' });

    const shell = page.locator('[data-halogen-shell="app"]');
    await expect(shell, 'the shell shows while the bundle is on its way').toBeVisible();
    await expect(shell.getByText('Posts', { exact: true }), "the shell's sidebar names the panel's pages").toBeVisible();
    await expect(page.getByRole('main'), 'the renderer has rendered nothing yet').toHaveCount(0);

    release();
    await expect(page.getByRole('table', { name: 'Posts', exact: true }), 'the bundle renders the list').toBeVisible();
    await expect(shell, 'the rendered page hides the shell').toBeHidden();
});

test('New post paints the empty form before the create page arrives', async ({ page }) => {
    await logIn(page);
    await page.goto('/admin/forge/posts');
    await page.getByRole('table', { name: 'Posts', exact: true }).waitFor();
    await page.waitForLoadState('networkidle');
    const release = await hold(page, /\/admin\/forge\/posts\/create$/);

    await page.getByRole('main').getByRole('link', { name: 'New post' }).click();
    await expect(page.getByRole('heading', { name: 'Create Post' }), 'the page shows at once').toBeVisible();
    await expect(page.getByLabel('Title', { exact: true }), 'with its empty form').toHaveValue('');
    await expect(page, 'the address is the create page').toHaveURL(/\/admin\/forge\/posts\/create$/);

    await page.getByLabel('Title', { exact: true }).fill('Typed before the page arrived');
    const response = page.waitForResponse(/\/admin\/forge\/posts\/create$/);
    release();
    await response;
    await expect(
        page.getByLabel('Title', { exact: true }),
        'what the user typed while the page loaded stays',
    ).toHaveValue('Typed before the page arrived');
});
