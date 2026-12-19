// The lead of a newsletter's issue, a post or a meetup: the search of the records waits for the type, finds that type's
// records alone, and a change of the type clears the record. A post comes from the posts' table too, which a meetup
// doesn't open. It saves nothing.
import { expect, staff, test } from './support';

test.use({ storageState: staff('editor') });

const OPTIONS = '/admin/forge/issues/fields/lead_id/options';

test("a lead's type decides which records its search finds", async ({ page }) => {
    const searched: (string | null)[] = [];
    page.on('request', (request) => {
        const url = new URL(request.url());
        if (url.pathname === OPTIONS) searched.push(url.searchParams.get('parent'));
    });
    await page.goto('/admin/forge/issues/create');
    const type = page.getByRole('combobox', { name: 'Loại mở đầu', exact: true });
    const lead = page.getByRole('combobox', { name: 'Mở đầu', exact: true });
    await expect(lead, 'the search waits for a type').toBeDisabled();
    expect(searched, 'and asks for nothing').toEqual([]);

    await type.click();
    await page.getByRole('option', { name: 'Buổi gặp mặt', exact: true }).click();
    await lead.click();
    await lead.fill('WebAssembly');
    await page.getByRole('option', { name: /^WebAssembly beyond the browser/ }).click();
    await expect(lead).toHaveValue('WebAssembly beyond the browser');
    expect(new Set(searched), 'the search sends the type').toEqual(new Set(['meetup']));

    await type.click();
    await page.getByRole('option', { name: 'Bài viết', exact: true }).click();
    await expect(lead, 'a meetup leads no issue as a post').toHaveValue('');
    await lead.click();
    await lead.fill('WebAssembly components in practice');
    await page.getByRole('option', { name: 'WebAssembly components in practice', exact: true }).click();
    await expect(lead).toHaveValue('WebAssembly components in practice');
    expect(searched.at(-1), 'the search sends the new type').toBe('post');
});

test("a lead's post comes from the posts' table, which a meetup doesn't open", async ({ page }) => {
    await page.goto('/admin/forge/issues/create');
    const type = page.getByRole('combobox', { name: 'Loại mở đầu', exact: true });
    const lead = page.getByRole('combobox', { name: 'Mở đầu', exact: true });
    const table = page.getByRole('button', { name: 'Chọn Mở đầu từ bảng', exact: true });
    await expect(table, 'no type opens no table').toHaveCount(0);

    await type.click();
    await page.getByRole('option', { name: 'Buổi gặp mặt', exact: true }).click();
    await expect(table, 'a meetup opens no table').toHaveCount(0);

    await type.click();
    await page.getByRole('option', { name: 'Bài viết', exact: true }).click();
    await table.click();
    const dialog = page.getByRole('dialog', { name: 'Chọn Mở đầu từ bảng', exact: true });
    await dialog.getByRole('textbox', { name: 'Tìm kiếm' }).fill('WebAssembly components in practice');
    const row = dialog.getByRole('row').filter({ hasText: 'WebAssembly components in practice' });
    await row.getByRole('checkbox').click();
    await dialog.getByRole('button', { name: 'Chọn', exact: true }).click();
    await expect(dialog).toHaveCount(0);
    await expect(lead).toHaveValue('WebAssembly components in practice');
});
