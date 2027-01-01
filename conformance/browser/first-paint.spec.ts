// What the newsroom sees before the network answers: the panel's shell on a cold load of the posts list, before the
// bundle runs, with the page's title, and with the list's own chunks on their way beside the bundle; the empty post
// form at once after New post, before its page arrives, even while the list's own reloads are still on their way (its
// tabs' counts, the navigation's badges, its widget's data): New post leaves them behind, since in Inertia 3.11 one
// that answers while the instant page resolves its component takes the page over (P42's notes, an upstream ask); a
// skeleton in the place of the page that a slow visit leaves; and the subscribers' table frame, whose readers arrive
// after the page.
import type { Locator, Request, Route } from '@playwright/test';

import { expect, hold, navigation, openDashboard, records, staff, test } from './support';

test.use({ storageState: staff('admin') });

test('a cold load of the posts list paints the shell before the bundle runs', async ({ page, renderer }) => {
    await openDashboard(page);
    const release = await hold(page, new RegExp(`/vendor/halogen-${renderer}/app\\.js`));
    await page.goto('/admin/forge/posts', { waitUntil: 'commit' });

    const shell = page.locator('[data-halogen-shell="app"]');
    await expect(shell, 'the shell shows while the bundle is on its way').toBeVisible();
    const item = shell.locator('.sidebar').getByText('Posts', { exact: true });
    await expect(item, "the shell's sidebar names the panel's pages").toBeVisible();
    await expect(item.getByRole('img', { includeHidden: true }), 'and draws their icons').toBeVisible();
    await expect(page.getByRole('main'), 'the renderer has rendered nothing yet').toHaveCount(0);

    release();
    await expect(page.getByRole('table', { name: 'Posts', exact: true }), 'the bundle renders the list').toBeVisible();
    await expect(shell, 'the rendered page hides the shell').toBeHidden();
});

for (const width of [390, 1920]) {
    test(`a cold load ${width} pixels wide reads the page's title where the page then draws it`, async ({
        page,
        renderer,
    }) => {
        await openDashboard(page);
        await page.setViewportSize({ width, height: 900 });
        for (const [path, title] of [
            ['/admin/forge', 'Dashboard'],
            ['/admin/forge/posts', 'Posts'],
            ['/admin/forge/posts/1', 'Rust 1.92 in practice'],
            ['/admin/forge/posts/1/edit', 'Rust 1.92 in practice'],
        ]) {
            const release = await hold(page, new RegExp(`/vendor/halogen-${renderer}/app\\.js`));
            await page.goto(path, { waitUntil: 'commit' });
            const painted = page.locator('[data-halogen-shell="app"] .main').getByText(title, { exact: true });
            await expect(painted, 'the title shows while the bundle is on its way').toBeVisible();
            // The browser paints the shell once its stylesheets load, which a read of its layout doesn't wait for.
            await page.waitForFunction(() => performance.getEntriesByName('first-contentful-paint').length > 0);
            await page.evaluate(() => document.fonts.ready);
            const { x, y } = (await painted.boundingBox())!;

            release();
            const heading = page.getByRole('heading', { level: 1, name: title, exact: true });
            await expect(heading, 'the page has the same title').toBeVisible();
            await expect
                .poll(async () => Math.abs((await heading.boundingBox())!.x - x), 'at the same start')
                .toBeLessThan(4);
            await expect
                .poll(async () => Math.abs((await heading.boundingBox())!.y - y), 'on the line of its controls')
                .toBeLessThan(8);
        }
    });
}

test("a cold load of the posts list fetches the list's chunk while the bundle is on its way", async ({
    page,
    renderer,
}) => {
    await openDashboard(page);
    const release = await hold(page, new RegExp(`/vendor/halogen-${renderer}/app\\.js`));
    const chunk = page.waitForRequest(new RegExp(`/vendor/halogen-${renderer}/assets/Index-[^/?]+\\.js$`));
    await page.goto('/admin/forge/posts', { waitUntil: 'commit' });

    await chunk;
    await expect(
        page.locator(`link[rel="modulepreload"][href*="/vendor/halogen-${renderer}/assets/Index-"]`),
        "the root view preloads the list page's chunk",
    ).toBeAttached();
    release();
    await expect(page.getByRole('table', { name: 'Posts', exact: true }), 'the bundle renders the list').toBeVisible();
});

test('New post paints the empty form before the create page arrives', async ({ page, renderer }) => {
    await openDashboard(page);
    const reloads: Request[] = [];
    let reloading!: () => void;
    const reloadHeld = new Promise<void>((resolve) => (reloading = resolve));
    let releaseReloads!: () => void;
    const reloadsReleased = new Promise<void>((resolve) => (releaseReloads = resolve));
    await page.route(/\/admin\/forge\/posts(\?.*)?$/, async (route: Route) => {
        if (!route.request().headers()['x-inertia-partial-data']) return route.continue();
        reloads.push(route.request());
        reloading();
        await reloadsReleased;
        // New post cancels the reload, whose request the browser has dropped by then.
        await route.continue().catch(() => {});
    });
    await page.goto('/admin/forge/posts');
    await page.getByRole('table', { name: 'Posts', exact: true }).waitFor();
    await reloadHeld;
    const release = await hold(page, /\/admin\/forge\/posts\/create$/);
    const releaseComponent = await hold(page, new RegExp(`/vendor/halogen-${renderer}/assets/Create-[^/]+\\.js`));

    await page.getByRole('main').getByRole('link', { name: 'New post' }).click();
    // The list's reloads answer while the instant page waits for its component.
    releaseReloads();
    await Promise.all(
        reloads.map(async (request) => {
            await (await request.response())?.finished();
        }),
    );
    await page.evaluate(() => new Promise(requestAnimationFrame));
    releaseComponent();
    await expect(page.getByRole('heading', { name: 'Create post' }), 'the page shows at once').toBeVisible();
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

function busyAncestors(content: Locator) {
    return content.evaluate((node) => {
        let count = 0;
        for (let parent = node.parentElement; parent; parent = parent.parentElement) {
            if (parent.ariaBusy === 'true') count++;
        }
        return count;
    });
}

test('a slow visit to another page shows a skeleton in its place until it lands', async ({ page }) => {
    await page.goto('/admin/forge/posts');
    await page.getByRole('table', { name: 'Posts', exact: true }).waitFor();
    const release = await hold(page, /\/admin\/forge\/categories$/);

    await navigation(page).getByRole('link', { name: 'Categories', exact: true }).click();
    const skeleton = page.getByRole('status').filter({ hasText: /^\s*Loading\s*$/ });
    await expect(skeleton, 'the skeleton shows once the visit runs long').toBeVisible();
    await expect(
        page.getByRole('table', { name: 'Posts', exact: true }),
        'in the place of the page it leaves',
    ).toBeHidden();
    await expect.poll(() => busyAncestors(skeleton), 'which the content marks busy').toBe(1);

    await expect(page.getByRole('heading', { level: 1 }), 'under the title that the page will have').toHaveText(
        'Categories',
    );

    release();
    await expect(page.getByRole('treegrid', { name: 'Categories', exact: true }), 'the next page lands').toBeVisible();
    await expect(skeleton).toBeHidden();
    await expect(page.getByRole('heading', { level: 1 }), 'and its heading takes the focus').toBeFocused();
    await expect.poll(() => busyAncestors(page.locator('[data-halogen-page-header]'))).toBe(0);
});

test("the subscribers' table paints its frame before its readers arrive", async ({ page }) => {
    await openDashboard(page);
    let release!: () => void;
    const released = new Promise<void>((resolve) => (release = resolve));
    await page.route(/\/admin\/forge\/subscribers(\?.*)?$/, async (route: Route) => {
        if (route.request().headers()['x-inertia-partial-data']?.split(',').includes('records')) await released;
        await route.continue();
    });
    await page.goto('/admin/forge/subscribers');

    const loading = page.getByRole('status').filter({ hasText: 'Loading subscribers' });
    await expect(loading, 'placeholders of its rows show while the readers load').toBeVisible();
    await expect(
        page.getByRole('heading', { level: 1, name: 'Subscribers' }),
        'beside the page that painted',
    ).toBeVisible();

    release();
    const readers = records(page.getByRole('table', { name: 'Subscribers', exact: true }));
    await expect(readers.first(), 'the readers arrive in the same frame').toBeVisible();
    await expect(loading).toBeHidden();
});
