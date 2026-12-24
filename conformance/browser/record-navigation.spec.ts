// A moderator works the Pending tab from one comment's page to the next: the page opens from the row, says where the
// comment stands, and J leads to the next one, also once the comment is approved and has left the tab. The seeded
// moderator works in Vietnamese. The test files three pending comments from readers named for the run.
import type { Locator, Page } from '@playwright/test';

import { words } from './forge';
import { audit, expect, records, staff, test, toast } from './support';

const vi = words('vi');

test.use({ storageState: staff('moderator') });

/** Files a pending comment from `name` on a seeded post. */
async function filePending(page: Page, name: string) {
    await page.goto('/admin/forge/comments/create');
    await page.getByRole('combobox', { name: 'Bài viết', exact: true }).fill('React 19 in practice');
    await page.getByRole('option', { name: 'React 19 in practice', exact: true }).click();
    await page.getByLabel('Tên người bình luận', { exact: true }).fill(name);
    await page.getByLabel('Email người bình luận', { exact: true }).fill('reader@example.net');
    await page.getByLabel('Nội dung', { exact: true }).fill('Thanks for the write-up.');
    await page.getByRole('combobox', { name: 'Trạng thái', exact: true }).click();
    await page.getByRole('option', { name: 'Đang chờ', exact: true }).click();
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
    // Until the save is done, the form is unsaved, and leaving it asks first.
    await toast(page, 'Đã lưu bình luận', 'Thông báo').waitFor();
    await expect(place, 'a save stays in the list').toContainText('1 trên 2');
    await next.click();
    await expect(author, 'Next opens the last one').toHaveValue(readers[2]);
    // The neighbours load after the page, and K leads nowhere before.
    await expect(place, 'the last of the two').toContainText('2 trên 2');
    await expect(next, 'nothing comes after it').toHaveCount(0);
    await page.keyboard.press('k');
    await expect(author, 'K goes back').toHaveValue(readers[1]);
});

test("the links keep their place beside a title that wraps, and stay beside it on a phone, whose form holds the actions", async ({
    page,
    run,
}) => {
    const long = 'A reader whose name is long enough to wrap the title over more lines than the name of the next';
    await filePending(page, `${long} ${run}`);
    await filePending(page, `Short ${run}`);
    await page.goto(`/admin/forge/comments?tab=pending&search=${run}`);
    const rows = records(page.getByRole('table', { name: 'Bình luận' }));
    await rows.first().getByRole('button', { name: 'Mở thao tác' }).click();
    await page.getByRole('menuitem', { name: vi['actions.edit'], exact: true }).click();

    const place = page.getByRole('navigation', { name: vi['resources.navigation.label'], exact: true });
    const title = page.getByRole('heading', { level: 1 });
    const box = async (part: Locator) => (await part.boundingBox())!;
    // Where the links end, since the position before them is as wide as its digits.
    const end = async () => {
        const { x, y, width } = await box(place);
        return { x: Math.round(x + width), y: Math.round(y) };
    };
    await expect(place, 'the first of the two').toContainText('1 trên 2');
    const [first, height] = [await end(), (await box(title)).height];
    await place.getByRole('link', { name: vi['resources.navigation.next'], exact: true }).click();
    await expect(place, 'the second is the last').toContainText('2 trên 2');
    expect((await box(title)).height, 'one title wraps over more lines').not.toBe(height);
    expect(await end(), 'the links stay where they were').toEqual(first);

    await page.setViewportSize({ width: 390, height: 844 });
    const more = page.getByRole('button', { name: vi['actions.more'], exact: true });
    await expect(async () => {
        const [links, heading] = [await box(place), await box(title)];
        expect(links.x, 'beside the title').toBeGreaterThanOrEqual(heading.x + heading.width);
        const [menu, save] = [await box(more), await box(page.getByRole('button', { name: vi['resources.form.save'], exact: true }))];
        expect(menu.y + menu.height / 2, "the actions' menu and Save are one row").toBeCloseTo(save.y + save.height / 2, 0);
    }).toPass();
    await more.click();
    await expect(page.getByRole('menuitem', { name: 'Duyệt', exact: true }), 'the menu holds every action').toBeVisible();
    await expect(
        page.getByRole('menuitem', { name: vi['actions.view'], exact: true }),
        "the menu's View keeps the list",
    ).toHaveAttribute('href', /\?list=/);
});
