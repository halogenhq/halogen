// The comments' trash: an editor deletes a comment from its row with no confirmation, and brings it back from the
// "Restore" under the delete's toast, which a moderator, who restores nothing, never sees. It files a pending comment
// from a reader named for the run. The seeded editor and moderator work in Vietnamese, so the panel's own words are the
// demo's `vi` catalog's, and English where it has none.
import type { Page } from '@playwright/test';

import { expect, logIn, records, test, toast } from './support';

const rows = (page: Page) => records(page.getByRole('table', { name: 'Comments' }));

/** Files a pending comment from `name` on a seeded post, which leads to its edit page. */
async function filePending(page: Page, name: string) {
    await page.goto('/admin/forge/comments/create');
    await page.getByRole('combobox', { name: 'Post', exact: true }).fill('React 19 in practice');
    await page.getByRole('option', { name: 'React 19 in practice', exact: true }).click();
    await page.getByLabel('Author name', { exact: true }).fill(name);
    await page
        .getByLabel('Author email', { exact: true })
        .fill(`${name.toLowerCase().replaceAll(' ', '.')}@example.net`);
    await page.getByLabel('Body', { exact: true }).fill('A fair point about lifetimes.');
    await page.getByRole('combobox', { name: 'Status', exact: true }).click();
    await page.getByRole('option', { name: 'Pending', exact: true }).click();
    await page.getByRole('button', { name: 'Tạo', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/comments\/\d+\/edit$/);
}

/** Deletes the one comment that the queue shows from its row's menu. */
async function deleteFromRow(page: Page) {
    await rows(page).first().getByRole('button', { name: 'Mở thao tác' }).click();
    await page.getByRole('menuitem', { name: 'Xóa', exact: true }).click();
}

test('an editor deletes a comment and restores it from the toast', async ({ page, run }) => {
    await logIn(page, 'editor@example.com');
    await filePending(page, `Trash reader ${run}`);
    await page.goto(`/admin/forge/comments?tab=pending&search=${run}`);
    await expect(rows(page), 'the Pending tab holds the comment').toHaveCount(1);

    await deleteFromRow(page);
    await expect(page.getByRole('alertdialog'), 'a delete into the trash asks nothing').toHaveCount(0);
    const deleted = toast(page, 'Đã xóa.', 'Thông báo');
    await deleted.waitFor();
    await expect(page.getByText('Không có comments nào khớp'), 'the deleted comment leaves the queue').toBeVisible();

    await deleted.getByRole('button', { name: 'Restore', exact: true }).click();
    await toast(page, 'Restored.', 'Thông báo').waitFor();
    await expect(deleted, 'the restore closes the toast that offered it').toHaveCount(0);
    await page.goto(`/admin/forge/comments?tab=pending&search=${run}`);
    await expect(rows(page), 'the comment is back in the queue').toHaveCount(1);
});

test('a moderator who restores nothing sees no Restore under the delete', async ({ page, run }) => {
    await logIn(page, 'moderator@example.com');
    await filePending(page, `Trash moderator ${run}`);
    await page.goto(`/admin/forge/comments?tab=pending&search=${run}`);

    await deleteFromRow(page);
    const deleted = toast(page, 'Đã xóa.', 'Thông báo');
    await deleted.waitFor();
    await expect(deleted.getByRole('button', { name: 'Restore', exact: true })).toHaveCount(0);
});
