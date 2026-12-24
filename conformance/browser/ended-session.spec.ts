// An ended session under a form that isn't saved. A writer fills in a new post and their session ends: the bell's polls
// and a save are refused, and the page keeps the form under one toast, which opens the login in a new tab. Once they log
// in there, the same form saves, with the cookies that the login set. The page's realtime connection never reaches the
// server, and its clock is the test's, so that the polls come when it says. The scenario deletes the post it creates.
import type { Request } from '@playwright/test';

import { expect, logInThroughForm, STAFF, test, toast } from './support';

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
