// The lists' Views menus, at the start of each list's tabs: the moderator's default view of the Comments queue, "My spam
// sweep", which a visit to the queue from the sidebar opens it on, with the view's query in the address; and the
// editor's "This week's tutorials" on the Posts list, which they share with the newsroom, and which the admin applies
// and may copy but not change. It saves nothing.
import { expect, navigation, openDashboard, signIn, test } from './support';

test("the moderator's default view opens the comments queue", async ({ page }) => {
    await signIn(page, 'moderator');
    await openDashboard(page);
    // The moderator works in Vietnamese, the language of their profile.
    await navigation(page, 'Điều hướng').getByRole('link', { name: 'Bình luận', exact: true }).click();

    await page.waitForURL('/admin/forge/comments?group=&tab=spam');
    await expect(page.getByRole('tab', { name: /^Thư rác \d+$/, selected: true })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Chế độ xem: My spam sweep', exact: true })).toBeVisible();

    // Another tab changes the list, which stays in the view until the moderator picks another.
    await page.getByRole('tab', { name: /^Đang chờ \d+$/ }).click();
    await page.waitForURL(/[?&]tab=pending/);
    await expect(page.getByRole('button', { name: 'Chế độ xem: My spam sweep, Đã thay đổi' })).toBeVisible();
});

test("a shared view applies for the newsroom, which copies it but doesn't change it", async ({ page }) => {
    await signIn(page, 'admin');
    await page.goto('/admin/forge/posts');
    await page.getByRole('button', { name: 'Views', exact: true }).click();

    const menu = page.getByRole('menu');
    await expect(menu.getByRole('group', { name: 'Shared with the team' })).toBeVisible();
    await menu.getByRole('menuitemradio', { name: "This week's tutorials" }).click();
    await page.waitForURL(/[?&]group=stage/);
    expect(new URL(page.url()).searchParams.get('filter[category]'), 'the view filters the Tutorials').toMatch(/^\d+$/);

    await page.getByRole('button', { name: "Views: This week's tutorials" }).click();
    await expect(page.getByRole('menuitem', { name: 'Save a copy…' })).toBeVisible();
    await expect(page.getByRole('menuitem', { name: 'Rename…' })).toHaveCount(0);
    await expect(page.getByRole('menuitem', { name: 'Delete…' })).toHaveCount(0);
});
