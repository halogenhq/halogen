// Drafts and network failures. A writer's unsaved post comes back when they return to its form through the browser's
// history, from another page of the panel or from another site, under a bar that discards it; the Staff form's draft
// never keeps a password. Offline, a banner says so, a click in the sidebar toasts with Retry, and a save keeps the form,
// says that nothing was saved, and goes once the browser is back online. It creates a staff member named for the run,
// and two posts, which it deletes, as no writer holds more than 20 drafts.
import type { Page } from '@playwright/test';

import { expect, logIn, navigation, test, toast } from './support';

const title = (page: Page) => page.getByLabel('Title', { exact: true });
const sidebarLink = (page: Page, name: string) => navigation(page).getByRole('link', { name, exact: true });
const restored = (page: Page) => page.getByRole('status').filter({ hasText: 'Restored unsaved changes' });

/** Creates a post named for the run, and returns its edit page's path. */
async function createPost(page: Page, name: string) {
    await page.goto('/admin/posts/create');
    await title(page).fill(name);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/posts\/\d+/);
    return `/admin/posts/${/\/admin\/posts\/(\d+)/.exec(page.url())![1]}/edit`;
}

/** Deletes the post whose edit page is open, from the header's "More" menu, where destructive actions go apart. */
async function deletePost(page: Page) {
    await page.getByRole('group', { name: 'Page actions' }).getByRole('button', { name: 'More' }).click();
    await page.getByRole('menuitem', { name: 'Delete' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Delete post', exact: true }).click();
    await page.waitForURL('/admin/posts');
}

test("a post's draft comes back through the history, and is discarded", async ({ page, run }) => {
    // Leaving the dirty form asks first (`unsaved_changes_alerts`), and the writer leaves.
    page.on('dialog', (dialog) => void dialog.accept());
    await logIn(page);
    const edit = await createPost(page, `Draft ${run}`);
    await page.goto(edit);
    await expect(restored(page), 'a form opened afresh restores nothing').toHaveCount(0);

    await title(page).fill(`Draft ${run}, rewritten`);
    await sidebarLink(page, 'Categories').click();
    await page.waitForURL('/admin/categories');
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

    await restored(page).getByRole('button', { name: 'Discard' }).click();
    await expect(title(page), "discarding starts over from the post's title").toHaveValue(`Draft ${run}`);
    await expect(restored(page), 'and hides the bar').toHaveCount(0);
    await sidebarLink(page, 'Categories').click();
    await page.waitForURL('/admin/categories');
    await page.goBack();
    await page.waitForURL(edit);
    await expect(title(page), 'a discarded draft stays gone').toHaveValue(`Draft ${run}`);
    await deletePost(page);
});

test("the Staff form's draft never keeps the password", async ({ page, run }) => {
    page.on('dialog', (dialog) => void dialog.accept());
    await logIn(page);
    await page.goto('/admin/staff/create');
    await page.getByLabel('Name', { exact: true }).fill(`Draft Tester ${run}`);
    await page.getByLabel('Email', { exact: true }).fill(`draft-${run}@example.com`);
    await page.getByRole('tab', { name: 'Security' }).click();
    await page.getByRole('textbox', { name: 'Password', exact: true }).fill('first-password');
    await page.getByLabel('Confirm password', { exact: true }).fill('first-password');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/staff\/\d+\/edit/);
    const edit = new URL(page.url()).pathname;

    await page.getByLabel('Name', { exact: true }).fill(`Draft Tester ${run}, renamed`);
    await page.getByRole('tab', { name: 'Security' }).click();
    await page.getByRole('textbox', { name: 'Password', exact: true }).fill('a-new-password');
    await page.getByLabel('Confirm password', { exact: true }).fill('a-new-password');
    await sidebarLink(page, 'Posts').click();
    await page.waitForURL('/admin/posts');
    await page.goBack();
    await page.waitForURL((url) => url.pathname === edit);
    await expect(page.getByLabel('Name', { exact: true }), 'going back restores the name').toHaveValue(
        `Draft Tester ${run}, renamed`,
    );
    await page.getByRole('tab', { name: 'Security' }).click();
    await expect(page.getByRole('textbox', { name: 'Password', exact: true }), 'but never the password').toHaveValue('');
    await expect(page.getByLabel('Confirm password', { exact: true }), 'nor its confirmation').toHaveValue('');
});

test('offline, the banner, a failed visit and a save that waits for the network', async ({ page, context, errors, run }) => {
    errors.allow(/ERR_INTERNET_DISCONNECTED/);
    await logIn(page);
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
    await expect(failed.getByRole('button', { name: 'Retry' }), 'with Retry').toBeVisible();
    await expect(page, 'and stays on the page').toHaveURL(edit);

    await title(page).fill(`Offline ${run}, saved later`);
    await page.getByRole('button', { name: 'Save changes', exact: true }).click();
    const notSaved = page.getByRole('alert').filter({ hasText: "Not saved, you're offline." });
    await expect(notSaved, 'an offline save says that nothing was saved').toBeVisible();
    await expect(notSaved.getByRole('button', { name: 'Retry' })).toBeVisible();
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
