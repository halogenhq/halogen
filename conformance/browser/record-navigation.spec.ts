// A moderator works the Pending tab from one comment's page to the next: the page opens from the row, says where the
// comment stands, and J leads to the next one, also once the comment is approved and has left the tab. The seeded
// moderator works in Vietnamese. The test files three pending comments from readers named for the run.
import type { Page } from '@playwright/test';

import { words } from './backend';
import { audit, expect, records, staff, test, toast } from './support';

const vi = words('vi');

test.use({ storageState: staff('moderator') });

/** Files a pending comment from `name` on a seeded post. */
async function filePending(page: Page, name: string) {
    await page.goto('/admin/forge/comments/create');
    await page.getByRole('combobox', { name: 'Bài viết', exact: true }).fill('React 19 in practice');
    await page.getByRole('option', { name: 'React 19 in practice', exact: true }).click();
    await page.getByLabel('Tên người bình luận', { exact: true }).fill(name);
    await page
        .getByLabel('Email người bình luận', { exact: true })
        .fill(`${name.toLowerCase().replaceAll(' ', '.')}@example.net`);
    await page.getByLabel('Nội dung', { exact: true }).fill('Thanks for the write-up.');
    await page.getByRole('combobox', { name: 'Trạng thái', exact: true }).click();
    await page.getByRole('option', { name: 'Chờ duyệt', exact: true }).click();
    await page.getByRole('button', { name: 'Tạo', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/comments\/\d+\/edit$/);
}

test('a moderator works the pending comments from one page to the next', async ({ page, run }) => {
    for (const reader of ['One', 'Two', 'Three']) await filePending(page, `${reader} ${run}`);
    const place = page.getByRole('navigation', { name: vi['resources.navigation.label'], exact: true });
    await expect(place, 'a page that no list opened shows no neighbours').toHaveCount(0);

    await page.goto(`/admin/forge/comments?tab=pending&search=${run}`);
    const rows = records(page.getByRole('table', { name: 'Bình luận' }));
    await expect(rows, 'the Pending tab holds the three comments').toHaveCount(3);
    const readers = (await rows.allInnerTexts()).map((row) => /(?:One|Two|Three) \S+/.exec(row)![0]);
    await rows.first().getByRole('button', { name: 'Mở thao tác' }).click();
    await page.getByRole('menuitem', { name: vi['actions.edit'], exact: true }).click();

    const author = page.getByLabel('Tên người bình luận', { exact: true });
    const previous = place.getByRole('link', { name: vi['resources.navigation.previous'], exact: true });
    const next = place.getByRole('link', { name: vi['resources.navigation.next'], exact: true });
    await expect(author).toHaveValue(readers[0]);
    await expect(place, 'the first of the three').toContainText('1 trên 3');
    await expect(previous, 'nothing comes before it').toHaveCount(0);
    await audit(page, 'a record page with its neighbours');

    await page.keyboard.press('a');
    await page.getByRole('dialog').getByRole('button', { name: 'Duyệt', exact: true }).click();
    await toast(page, 'Đã duyệt bình luận.', 'Thông báo').waitFor();
    await expect(place, 'the approved comment has no place in the tab').not.toContainText('trên');
    await expect(next, 'and still leads to the next one').toBeVisible();
    await page.getByRole('heading', { level: 1 }).click();
    await page.keyboard.press('j');
    await expect(author, 'J opens the next comment').toHaveValue(readers[1]);
    await expect(place, 'the first of the two that are left').toContainText('1 trên 2');

    await page.getByLabel('Nội dung', { exact: true }).fill('Thanks for the write-up, and for the code.');
    await page.getByRole('button', { name: vi['resources.form.save'], exact: true }).click();
    await expect(place, 'a save stays in the list').toContainText('1 trên 2');
    await next.click();
    await expect(author, 'Next opens the last one').toHaveValue(readers[2]);
    await expect(next, 'nothing comes after it').toHaveCount(0);
    await page.keyboard.press('k');
    await expect(author, 'K goes back').toHaveValue(readers[1]);
});

test('the links keep their place on a phone, whatever the title of the next comment', async ({ page, run }) => {
    await filePending(page, `A reader whose name wraps the title over three lines ${run}`);
    await filePending(page, `Short ${run}`);
    await page.goto(`/admin/forge/comments?tab=pending&search=${run}`);
    const rows = records(page.getByRole('table', { name: 'Bình luận' }));
    await rows.first().getByRole('button', { name: 'Mở thao tác' }).click();
    await page.getByRole('menuitem', { name: vi['actions.edit'], exact: true }).click();
    await page.setViewportSize({ width: 390, height: 844 });

    const place = page.getByRole('navigation', { name: vi['resources.navigation.label'], exact: true });
    const approve = page.getByRole('button', { name: 'Duyệt', exact: true });
    const more = page.getByRole('button', { name: vi['actions.more'], exact: true });
    const title = page.getByRole('heading', { level: 1 });
    const next = place.getByRole('link', { name: vi['resources.navigation.next'], exact: true });
    await expect(next).toBeVisible();
    const [box, first] = [(await place.boundingBox())!, (await title.boundingBox())!];
    for (const control of [approve, more]) {
        const { y, height } = (await control.boundingBox())!;
        expect(y + height / 2, 'the actions and the links are one row').toBeCloseTo(box.y + box.height / 2, 0);
    }
    await more.click();
    await expect(
        page.getByRole('menuitem', { name: vi['actions.view'], exact: true }),
        "the menu's View keeps the list",
    ).toHaveAttribute('href', /\?list=/);
    await page.keyboard.press('Escape');

    await next.click();
    await expect(next, 'the second is the last').toHaveCount(0);
    await expect(place).toBeVisible();
    expect((await title.boundingBox())!.height, 'one title wraps over more lines').not.toBe(first.height);
    expect(await place.boundingBox(), 'the links stay where they were').toEqual(box);
});
