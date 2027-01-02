// Drafts and network failures. A writer's unsaved post comes back when they return to its form through the browser's
// history, from another page of the panel or from another site, under a bar that discards it, and what they type while a
// create runs goes on in the edit page that it opens; the Staff form's draft never keeps a password. Offline, a banner
// says so, a click in the sidebar toasts with Retry, and a save keeps the form, says beside its buttons that nothing was
// saved, and goes once the browser is back online. A create whose answer the network loses after the server saved it
// doesn't go again by itself. Where a proxy answers in the server's place, a click and a save say the same as when no
// answer comes, and the proxy's page shows nowhere. An optimistic write that the network drops, an editable cell's or an
// action's, rolls its row back under a toast. It creates a staff member and a pending comment named for the run, and
// four posts, which it deletes, as no writer holds more than 20 drafts.
import type { Page } from '@playwright/test';

import { expect, filePending, hold, navigation, records, staff, test, toast } from './support';

test.use({ storageState: staff('admin') });

const title = (page: Page) => page.getByLabel('Title', { exact: true });
const sidebarLink = (page: Page, name: string) => navigation(page).getByRole('link', { name, exact: true });
const restored = (page: Page) => page.getByRole('status').filter({ hasText: 'Restored unsaved changes' });

/** Creates a post named for the run, and returns its edit page's path. */
async function createPost(page: Page, name: string) {
    await page.goto('/admin/forge/posts/create');
    await title(page).fill(name);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/posts\/\d+/);
    return `/admin/forge/posts/${/\/admin\/forge\/posts\/(\d+)/.exec(page.url())![1]}/edit`;
}

const discard = (page: Page) =>
    page
        .getByRole('alertdialog', { name: 'Discard your changes?' })
        .getByRole('button', { name: 'Discard changes' })
        .click();

/** Deletes the post whose edit page is open, from the header's "More" menu, where destructive actions go apart. */
async function deletePost(page: Page) {
    // What the page still loads of the post would answer a 404.
    await page.waitForLoadState('networkidle');
    await page.getByRole('group', { name: 'Page actions' }).getByRole('button', { name: 'More' }).click();
    await page.getByRole('menuitem', { name: 'Delete' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Delete post', exact: true }).click();
    await page.waitForURL('/admin/forge/posts');
}

test("a post's draft comes back through the history, and is discarded", async ({ page, run }) => {
    // The browser asks before it leaves the dirty form for another site.
    page.on('dialog', (dialog) => void dialog.accept());
    const edit = await createPost(page, `Draft ${run}`);
    await page.goto(edit);
    await expect(restored(page), 'a form opened afresh restores nothing').toHaveCount(0);

    await title(page).fill(`Draft ${run}, rewritten`);
    await sidebarLink(page, 'Categories').click();
    await discard(page);
    await page.waitForURL('/admin/forge/categories');
    await page.goBack();
    await page.waitForURL(edit);
    await expect(title(page), 'going back restores the draft').toHaveValue(`Draft ${run}, rewritten`);
    await expect(restored(page), 'under the bar that says so').toBeVisible();

    // Another site and back loads the page again, from the history's encrypted entry.
    await page.goto('about:blank');
    await page.goBack();
    await page.waitForURL(edit);
    await expect(title(page), 'coming back from another site restores the draft').toHaveValue(
        `Draft ${run}, rewritten`,
    );

    await restored(page).getByRole('button', { name: 'Discard changes' }).click();
    await expect(title(page), "discarding starts over from the post's title").toHaveValue(`Draft ${run}`);
    await expect(restored(page), 'and hides the bar').toHaveCount(0);
    await sidebarLink(page, 'Categories').click();
    await page.waitForURL('/admin/forge/categories');
    await page.goBack();
    await page.waitForURL(edit);
    await expect(title(page), 'a discarded draft stays gone').toHaveValue(`Draft ${run}`);
    await deletePost(page);
});

test('what the user types while a create runs goes on in the edit page', async ({ page, run }) => {
    await page.goto('/admin/forge/posts/create');
    await title(page).fill(`Typed ${run}`);
    const release = await hold(page, /\/admin\/forge\/posts$/);
    const sent = page.waitForRequest((request) => request.method() === 'POST' && /\/forge\/posts$/.test(request.url()));
    await title(page).press('ControlOrMeta+s');
    await sent;
    await title(page).fill(`Typed ${run}, and more`);
    release();
    await page.waitForURL(/\/admin\/forge\/posts\/\d+\/edit/);
    await expect(title(page)).toHaveValue(`Typed ${run}, and more`);
    await expect(restored(page), 'under the bar that says so').toBeVisible();
    await restored(page).getByRole('button', { name: 'Discard changes' }).click();
    await expect(title(page), 'the post as the create saved it').toHaveValue(`Typed ${run}`);
    await deletePost(page);
});

test("the Staff form's draft never keeps the password", async ({ page, run }) => {
    await page.goto('/admin/forge/staff/create');
    await page.getByLabel('Name', { exact: true }).fill(`Draft Tester ${run}`);
    await page.getByLabel('Email', { exact: true }).fill(`draft-${run}@example.com`);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/staff\/\d+\/edit/);
    const edit = new URL(page.url()).pathname;

    await page.getByLabel('Name', { exact: true }).fill(`Draft Tester ${run}, renamed`);
    await page.getByRole('tab', { name: 'Security' }).click();
    await page.getByRole('textbox', { name: 'Password', exact: true }).fill('a-new-password');
    await page.getByLabel('Confirm password', { exact: true }).fill('a-new-password');
    await sidebarLink(page, 'Posts').click();
    await discard(page);
    await page.waitForURL('/admin/forge/posts');
    await page.goBack();
    await page.waitForURL((url) => url.pathname === edit);
    await expect(page.getByLabel('Name', { exact: true }), 'going back restores the name').toHaveValue(
        `Draft Tester ${run}, renamed`,
    );
    await page.getByRole('tab', { name: 'Security' }).click();
    await expect(page.getByRole('textbox', { name: 'Password', exact: true }), 'but never the password').toHaveValue(
        '',
    );
    await expect(page.getByLabel('Confirm password', { exact: true }), 'nor its confirmation').toHaveValue('');
});

test('offline, the banner, a failed visit and a save that waits for the network', async ({
    page,
    context,
    errors,
    run,
}) => {
    errors.allow(/ERR_INTERNET_DISCONNECTED/);
    const edit = await createPost(page, `Offline ${run}`);
    await page.goto(edit);
    const banner = page.getByRole('status').filter({ hasText: "You're offline." });
    await expect(banner, 'no banner online').toHaveCount(0);
    // The page's chunks, the toasts' among them, have loaded.
    await page.waitForLoadState('networkidle');

    await context.setOffline(true);
    await expect(banner, 'going offline shows the banner').toBeVisible();
    await sidebarLink(page, 'Categories').click();
    const failed = toast(page, "The page couldn't load.");
    await expect(failed, 'a failed visit toasts').toBeVisible();
    await expect(failed.getByRole('button', { name: 'Try again' }), 'with Retry').toBeVisible();
    await expect(page, 'and stays on the page').toHaveURL(edit);

    await title(page).fill(`Offline ${run}, saved later`);
    await page.getByRole('button', { name: 'Save changes', exact: true }).click();
    const notSaved = page.getByRole('alert').filter({ hasText: "Not saved, you're offline" });
    await expect(notSaved, 'an offline save says that nothing was saved').toBeInViewport();
    await expect(notSaved.getByRole('button', { name: 'Try again' })).toBeVisible();
    await expect(title(page), 'and keeps the form').toHaveValue(`Offline ${run}, saved later`);

    const saved = page.waitForRequest((request) => request.method() === 'PATCH');
    await context.setOffline(false);
    expect((await saved).postDataJSON(), 'back online, the save goes again').toMatchObject({
        title: `Offline ${run}, saved later`,
    });
    await page.getByText('Post saved').first().waitFor();
    await expect(banner, 'the banner goes').toHaveCount(0);
    await expect(notSaved, 'and so does the not-saved notice').toHaveCount(0);
    await deletePost(page);
});

test("a create whose answer is lost isn't sent again by itself", async ({ page, context, errors, run }) => {
    errors.allow(/ERR_FAILED|ERR_INTERNET_DISCONNECTED/);
    // The browser asks before it leaves the form, which still isn't saved.
    page.on('dialog', (dialog) => void dialog.accept());
    let creates = 0;
    await page.route('**/admin/forge/posts', async (route) => {
        const request = route.request();
        if (request.method() !== 'POST' || !request.headers()['x-inertia']) return route.continue();
        creates++;
        await route.fetch({ maxRedirects: 0 });
        await route.abort();
    });
    await page.goto('/admin/forge/posts/create');
    await title(page).fill(`Lost answer ${run}`);
    await page.waitForLoadState('networkidle');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    const unanswered = page.getByRole('alert').filter({ hasText: "The server didn't answer." });
    await expect(unanswered, 'the form says that no answer came').toBeInViewport();

    const banner = page.getByRole('status').filter({ hasText: "You're offline." });
    await context.setOffline(true);
    await expect(banner).toBeVisible();
    await context.setOffline(false);
    await expect(banner).toHaveCount(0);
    await expect(unanswered, 'back online, the user decides').toBeVisible();

    await page.goto(`/admin/forge/posts?search=${encodeURIComponent(`Lost answer ${run}`)}`);
    const rows = records(page.getByRole('table', { name: 'Posts', exact: true }));
    await expect(rows, 'the server has the post once').toHaveCount(1);
    expect(creates).toBe(1);
    const link = await rows.getByRole('link').first().getAttribute('href');
    await page.goto(`/admin/forge/posts/${/posts\/(\d+)/.exec(link!)![1]}/edit`);
    // The shared draft asks for its changes as the page opens, and a deleted post answers 404.
    await page.waitForLoadState('networkidle');
    await deletePost(page);
});

test("a proxy's error page reads as a server that didn't answer", async ({ page, errors, run }) => {
    errors.allow(/502/);
    const edit = await createPost(page, `Gateway ${run}`);
    await page.goto(edit);
    await page.waitForLoadState('networkidle');
    await page.route('**/admin/forge/**', (route) =>
        route.request().headers()['x-inertia']
            ? route.fulfill({
                  status: 502,
                  contentType: 'text/html',
                  body: '<html><body><h1>502 Bad Gateway</h1></body></html>',
              })
            : route.continue(),
    );
    await sidebarLink(page, 'Categories').click();
    const failed = toast(page, "The page couldn't load.");
    await expect(failed, 'a click toasts').toBeVisible();
    await expect(failed.getByRole('button', { name: 'Try again' })).toBeVisible();

    await title(page).fill(`Gateway ${run}, saved later`);
    await page.getByRole('button', { name: 'Save changes', exact: true }).click();
    const unanswered = page.getByRole('alert').filter({ hasText: "The server didn't answer." });
    await expect(unanswered, 'a save says that no answer came').toBeInViewport();
    await expect(title(page), 'and keeps the form').toHaveValue(`Gateway ${run}, saved later`);
    await expect(page.locator('iframe'), "the proxy's page opens in no frame").toHaveCount(0);

    await page.unroute('**/admin/forge/**');
    await unanswered.getByRole('button', { name: 'Try again' }).click();
    await page.getByText('Post saved').first().waitFor();
    await expect(unanswered).toHaveCount(0);
    await deletePost(page);
});

test('an editable cell and an action that the network drops roll back and say so', async ({ page, errors, run }) => {
    errors.allow(/ERR_FAILED/);
    const reader = `Dropped reader ${run}`;
    await filePending(page, reader, 'en');
    await page.goto(`/admin/forge/comments?tab=pending&search=${encodeURIComponent(run)}`);
    const row = records(page.getByRole('table', { name: 'Comments', exact: true })).filter({ hasText: reader });
    await expect(row).toContainText('Pending');

    await page.route('**/admin/forge/comments/**', (route) =>
        route.request().method() === 'GET' ? route.continue() : route.abort(),
    );
    const dropped = toast(page, "The server didn't answer. Check whether it was saved before you try again.");
    await row.getByRole('combobox').click();
    await page.getByRole('option', { name: 'Approved', exact: true }).click();
    await expect(dropped, "the cell's dropped write toasts").toBeVisible();
    await expect(row, 'and its row shows what the server holds').toContainText('Pending');
    await dropped.hover();
    await dropped.getByRole('button', { name: 'Close' }).click();
    await expect(dropped).toHaveCount(0);

    await row.getByRole('button', { name: 'Approve', exact: true }).click();
    const approve = page.getByRole('dialog', { name: `Approve ${reader}'s comment?` });
    await approve.getByRole('button', { name: 'Approve', exact: true }).click();
    await expect(dropped, "the action's dropped run toasts").toBeVisible();
    await expect(row, 'and its row rolls back').toContainText('Pending');
});
