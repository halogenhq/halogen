// Approve then Undo: a moderator approves the pending comments that they selected in the Comments queue, whose rows show
// them approved at once, and puts them back in the queue from the "Undo" under the run's toast. The seeded moderator
// works in Vietnamese. The test files two pending comments from readers named for the run.
import type { Page } from '@playwright/test';

import { expect, filePending, records, signIn, test, toast } from './support';

const rows = (page: Page) => records(page.getByRole('table', { name: 'Bình luận' }));

test('a moderator approves the selected comments, then undoes it from the toast', async ({ page, run }) => {
    await signIn(page, 'moderator');
    await filePending(page, `Undo reader one ${run}`, 'vi');
    await filePending(page, `Undo reader two ${run}`, 'vi');
    await page.goto(`/admin/forge/comments?tab=pending&search=${run}`);
    await expect(rows(page), 'the Pending tab holds both comments').toHaveCount(2);

    // The run waits at the network until the rows showed it, so that their first change is the page's own.
    let release = () => {};
    const held = new Promise<void>((resolve) => (release = resolve));
    await page.route('**/admin/forge/comments/bulk-actions/approve-selected**', async (route) => {
        await held;
        await route.continue();
    });
    await page.getByRole('checkbox', { name: 'Chọn cả trang' }).click();
    await page.getByRole('region', { name: 'bình luận đã chọn' }).getByRole('button', { name: 'Duyệt' }).click();
    await expect(
        rows(page).filter({ hasText: 'Đã duyệt' }),
        'both rows show the comments approved before the server answers',
    ).toHaveCount(2);
    release();
    const approved = toast(page, 'Duyệt: đã xong 2', 'Thông báo');
    await approved.waitFor();
    await expect(
        page.getByText('Không có bình luận nào khớp'),
        'the approved comments leave the Pending tab',
    ).toBeVisible();

    await approved.getByRole('button', { name: 'Hoàn tác', exact: true }).click();
    await toast(page, 'Đã hoàn tác', 'Thông báo').waitFor();
    await expect(approved, 'the undo closes the toast that offered it').toHaveCount(0);
    await expect(rows(page), 'the comments are pending again').toHaveCount(2);
});
