// An editor pastes a meetup's running order into the modal of a form action, which adds a slot for each line to the
// form. A line without a time keeps the modal and its text. It creates nothing: the meetup is never saved. The editor
// reads the panel in Vietnamese.
import { expect, staff, test } from './support';

test.use({ storageState: staff('editor') });

test('an editor pastes a running order into the agenda', async ({ page, errors }) => {
    await page.goto('/admin/forge/meetups/create');
    const titles = page.getByRole('textbox', { name: /^Tiêu đề/ });
    const order = () => titles.evaluateAll((inputs) => inputs.map((input) => (input as HTMLInputElement).value));
    // The meetup's own title is the first, once the form is drawn.
    await expect(titles.first()).toBeVisible();
    const before = await order();

    await page.getByRole('button', { name: 'Dán chương trình', exact: true }).click();
    const modal = page.getByRole('dialog', { name: 'Dán chương trình' });
    const lines = modal.getByRole('textbox', { name: 'Chương trình' });
    const add = modal.getByRole('button', { name: 'Thêm các tiết mục', exact: true });
    errors.allow(/status of 422/);
    await lines.fill('18:30 Doors open\nThen the awards');
    await add.click();
    await expect(lines, 'the field says what is wrong').toHaveAccessibleDescription(
        /Bắt đầu mỗi dòng bằng giờ, ví dụ 18:30 Đón khách/,
    );
    await expect(lines, 'the modal keeps what the editor pasted').toHaveValue('18:30 Doors open\nThen the awards');

    await lines.fill('18:30 Doors open\n19:00 Awards');
    await add.click();
    await expect(modal, 'the modal closes once the slots are in the form').toBeHidden();
    await expect.poll(order).toEqual([...before, 'Doors open', 'Awards']);
});
