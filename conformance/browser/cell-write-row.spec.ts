// A cell's write on the moderation queue, which scrolls without end, reloads the written comment's row alone: the
// redirect names the row, the reload asks for the row's props alone, the row shows the saved status in its place, and
// the address bar keeps the queue's URL. It files a pending comment from a reader named for the run. The moderator
// works in Vietnamese, but the statuses are the demo's own labels.
import type { Page } from '@playwright/test';

import { expect, records, staff, test } from './support';

test.use({ storageState: staff('moderator') });

/** Files a pending comment from `name` on a seeded post. */
async function filePending(page: Page, name: string) {
    await page.goto('/admin/forge/comments/create');
    await page.getByRole('combobox', { name: 'Post', exact: true }).fill('React 19 in practice');
    await page.getByRole('option', { name: 'React 19 in practice', exact: true }).click();
    await page.getByLabel('Author name', { exact: true }).fill(name);
    await page
        .getByLabel('Author email', { exact: true })
        .fill(`${name.toLowerCase().replaceAll(' ', '.')}@example.net`);
    await page.getByLabel('Body', { exact: true }).fill('Thanks for the write-up.');
    await page.getByRole('combobox', { name: 'Status', exact: true }).click();
    await page.getByRole('option', { name: 'Pending', exact: true }).click();
    await page.getByRole('button', { name: 'Tạo', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/comments\/\d+\/edit$/);
}

test("a status cell's write reloads the comment's row alone, in its place", async ({ page, run }) => {
    const reader = `Row reader ${run}`;
    await filePending(page, reader);
    await page.goto(`/admin/forge/comments?tab=pending&search=${encodeURIComponent(run)}`);
    const row = records(page.getByRole('table', { name: 'Bình luận' })).filter({ hasText: reader });
    await expect(row, 'the Pending tab holds the comment').toContainText('Pending');

    const reload = page.waitForResponse((response) => new URL(response.url()).searchParams.has('row'));
    await row.getByRole('combobox').click();
    await page.getByRole('option', { name: 'Approved', exact: true }).click();
    const reloaded = await reload;
    const only = (await reloaded.request().allHeaders())['x-inertia-partial-data']?.split(',') ?? [];
    expect(only, "the reload asks for the row's props").toEqual(expect.arrayContaining(['records', 'recordVersions', 'tabCounts', 'actionBadges']));
    expect(only, "the reload leaves the list's other props").not.toContain('groups');

    await expect(row, 'the row shows the saved status in its place').toContainText('Approved');
    await expect(page, "the address bar keeps the queue's URL").not.toHaveURL(/[?&]row=/);
});
