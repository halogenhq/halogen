// The session's lock: the admin logs out while the bell's poll of the posts list is in flight, and stays logged out
// whichever of the two the server takes first, since the poll never writes the logged-in session back over the
// logout; the next login works. The poll waits at the network until the logout is sent. The page's realtime
// connection never reaches the server, so the bell learns nothing but through its poll.
import type { Request } from '@playwright/test';

import { expect, logInThroughForm, test } from './support';

const isPoll = (request: Request) =>
    request.method() === 'GET' && request.headers()['x-inertia-partial-data'] === 'unreadDatabaseNotificationsCount';

test('a logout while the bell polls stays logged out', async ({ browser, errors }) => {
    // What the pages still load as the admin logs out is refused.
    errors.allow(/status of 401/);
    const context = await browser.newContext();
    // The page's clock, which the test moves on, so that the poll comes when it says rather than after 30 seconds.
    await context.clock.install();
    const page = await context.newPage();
    // Pusher's connection to Reverb, under `/app/{key}`, which a socket that answers nothing stands in for.
    await page.routeWebSocket(
        (url) => url.pathname.startsWith('/app/'),
        () => {},
    );
    await logInThroughForm(page, 'admin');
    await page.goto('/admin/forge/posts');
    await page.getByRole('main').waitFor();

    let release!: () => void;
    const held = new Promise<void>((resolve) => (release = resolve));
    let polled!: () => void;
    const polling = new Promise<void>((resolve) => (polled = resolve));
    await page.route('**/admin/forge/posts*', async (route) => {
        if (!isPoll(route.request())) return route.fallback();
        polled();
        await held;
        await route.continue();
    });
    await page.clock.fastForward(30_000);
    await polling;

    await page.getByRole('button', { name: 'Linh Tran' }).click();
    await page.getByRole('menuitem', { name: 'Log out' }).click();
    release();
    await page.waitForURL('/admin/login');
    await page.unroute('**/admin/forge/posts*');

    await page.goto('/admin/forge');
    await expect(page, 'the poll left no logged-in session behind').toHaveURL('/admin/login');
    await logInThroughForm(page, 'admin');
    await expect(page).toHaveURL('/admin/forge');
    await context.close();
});
