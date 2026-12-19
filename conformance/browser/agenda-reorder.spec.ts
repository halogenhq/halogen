// A meetup's agenda, a table of slots that an editor, who sets the programme, reorders from the keyboard alone: Tab
// reaches a slot's handle, Space picks the slot up, the arrow keys move it and Space drops it, and screen readers hear
// each step. Escape puts a slot back where it was. It creates nothing: the meetup is never saved. The editor reads the
// panel in Vietnamese.
import { expect, staff, test } from './support';

test.use({ storageState: staff('editor') });

test("an agenda's slots reorder by keyboard alone, and the new order is announced", async ({ page }) => {
    await page.goto('/admin/forge/meetups/create');
    // The fieldset and the list inside it are both named after the field.
    const agenda = page.getByRole('group', { name: 'Chương trình', exact: true }).first();
    const titles = agenda.getByRole('textbox', { name: /^Tiêu đề/ });
    const announced = (text: string) => page.getByRole('alert').filter({ hasText: text });
    const order = () => titles.evaluateAll((inputs) => inputs.map((input) => (input as HTMLInputElement).value));

    for (const [index, title] of ['Doors open', 'Lightning talks', 'Keynote'].entries()) {
        await agenda.getByRole('button', { name: 'Thêm tiết mục' }).click();
        await titles.nth(index).fill(title);
    }
    await expect(agenda.getByRole('columnheader', { name: /^Bắt đầu lúc/ })).toBeVisible();

    // From the keynote's title, Shift+Tab reaches its row's handle.
    await titles.nth(2).focus();
    await page.keyboard.press('Shift+Tab');
    const handle = agenda.getByRole('button', { name: 'Sắp xếp lại Keynote' });
    await expect(handle, 'the handle takes the focus').toBeFocused();
    await expect(handle).toHaveAccessibleDescription(/Nhấn Space hoặc Enter để nhấc lên/);

    await page.keyboard.press('Space');
    await expect(announced('Đã nhấc Keynote, vị trí 3 trên 3.')).toBeAttached();
    await page.keyboard.press('ArrowUp');
    await expect(announced('Keynote, vị trí 2 trên 3.')).toBeAttached();
    await page.keyboard.press('ArrowUp');
    await expect(announced('Keynote, vị trí 1 trên 3.')).toBeAttached();
    await page.keyboard.press('Space');
    await expect(announced('Đã thả Keynote ở vị trí 1 trên 3.')).toBeAttached();
    await expect.poll(order, 'the keynote opens the agenda').toEqual(['Keynote', 'Doors open', 'Lightning talks']);
    await expect(handle, 'the handle keeps the focus').toBeFocused();

    // Escape puts a slot back.
    await page.keyboard.press('Space');
    await page.keyboard.press('End');
    await page.keyboard.press('Escape');
    await expect(announced('Đã đưa Keynote về vị trí 1 trên 3.')).toBeAttached();
    await expect.poll(order, 'the order stays').toEqual(['Keynote', 'Doors open', 'Lightning talks']);
});
