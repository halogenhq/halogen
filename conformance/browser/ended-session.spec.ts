// An ended session under a form that isn't saved. A writer fills in a new post and their session ends: the bell's polls
// and a save are refused, and the page keeps the form under one toast, which opens the login in a new tab. Once they log
// in there, the same form saves, with the cookies that the login set. The page's realtime connection never reaches the
// server, and its clock is the test's, so that the polls come when it says. The scenario deletes the post it creates.
// Where a proxy in front of the panel asks for a login of its own, the browser loads the page that the user opens, which
// shows it. Where the proxy lets each page through and refuses the requests, the toast shows in place of another load.
import type { Request } from '@playwright/test';

import { expect, logInThroughForm, navigation, STAFF, staff, test, toast } from './support';

const isPoll = (request: Request) =>
    request.method() === 'GET' && request.headers()['x-inertia-partial-data'] === 'unreadDatabaseNotificationsCount';
const isSave = (request: Request) =>
    request.method() === 'POST' && new URL(request.url()).pathname === '/admin/forge/posts';

test('a form that outlives its session saves after a login in another tab', async ({ browser, errors, run }) => {
    errors.allow(/status of 401/);
    const context = await browser.newContext();
    await context.clock.install();
    await context.routeWebSocket(
        (url) => url.pathname.startsWith('/app/'),
        () => {},
    );
    const page = await context.newPage();
    await logInThroughForm(page, 'author');
    await page.goto('/admin/forge/posts/create');
    const title = page.getByLabel('Title', { exact: true });
    await title.fill(`Written overnight ${run}`);

    // An answer that the session still gave would take the toast away.
    await page.waitForLoadState('networkidle');
    await context.clearCookies();
    const ended = toast(page, 'Your session has ended');
    for (const time of ['first', 'second']) {
        const polled = page.waitForResponse((response) => isPoll(response.request()));
        await page.clock.fastForward(30_000);
        expect((await polled).status(), `the ${time} poll is refused`).toBe(401);
        await expect(ended, `one toast shows after the ${time} poll`).toHaveCount(1);
    }
    await expect(page, 'the page stays').toHaveURL('/admin/forge/posts/create');

    const create = page.getByRole('button', { name: 'Create', exact: true });
    const refused = page.waitForResponse((response) => isSave(response.request()));
    await create.click();
    expect((await refused).status(), 'a save is refused').toBe(401);
    await expect(ended, 'under the same toast').toHaveCount(1);
    await expect(title, 'and the form keeps its values').toHaveValue(`Written overnight ${run}`);

    const opened = context.waitForEvent('page');
    await ended.getByRole('link', { name: 'Log in' }).click();
    const login = await opened;
    await login.waitForURL('/admin/login');
    await login.getByLabel('Email address').fill(STAFF.author);
    await login.getByLabel('Password', { exact: true }).fill('password');
    await login.getByRole('button', { name: 'Log in', exact: true }).click();
    await login.waitForURL('/admin/forge');
    await login.close();

    await create.click();
    await page.waitForURL(/\/admin\/forge\/posts\/\d+/);
    await expect(ended, 'the toast goes with the save').toHaveCount(0);
    await page.goto(`/admin/forge/posts/${/\/posts\/(\d+)/.exec(page.url())![1]}/edit`);
    await expect(title, 'the post is saved as it was written').toHaveValue(`Written overnight ${run}`);

    await page.getByRole('group', { name: 'Page actions' }).getByRole('button', { name: 'More' }).click();
    await page.getByRole('menuitem', { name: 'Delete' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Delete post', exact: true }).click();
    await page.waitForURL('/admin/forge/posts');
    await context.close();
});

test.describe('behind a proxy that asks for its own login', () => {
    test.use({ storageState: staff('admin') });

    test('a click leads to it, and a login that no page shows loads none again', async ({ page, errors }) => {
        errors.allow(/status of 401/);
        await page.goto('/admin/forge/posts');
        await page.waitForLoadState('networkidle');
        const open = (name: string) => navigation(page).getByRole('link', { name, exact: true }).click();
        let refuses = false;
        let asks = true;
        let loads = 0;
        await page.route('**/admin/forge/**', (route) => {
            // The list may still load its counts when the proxy starts to refuse, which is at the click.
            refuses ||= new URL(route.request().url()).pathname === '/admin/forge/categories';
            if (refuses && route.request().headers()['x-inertia']) {
                return route.fulfill({ status: 401, contentType: 'text/html', body: '<h1>Unauthorized</h1>' });
            }
            if (!route.request().isNavigationRequest()) return route.continue();
            loads++;
            return asks
                ? route.fulfill({ contentType: 'text/html', body: '<h1>Log in to the network</h1>' })
                : route.continue();
        });

        await open('Categories');
        await expect(page.getByRole('heading', { name: 'Log in to the network' })).toBeVisible();
        await expect(page, 'at the page that the click opened').toHaveURL('/admin/forge/categories');
        expect(loads).toBe(1);

        asks = false;
        await page.goto('/admin/forge/posts');
        await open('Categories');
        await expect(toast(page, 'Your session has ended'), 'a login that no page shows').toBeVisible();
        await page.waitForLoadState('networkidle');
        expect(loads, 'and that loads nothing anew').toBe(2);
    });
});
