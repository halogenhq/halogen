// The lead of a newsletter's issue, a post or a meetup: the search of the records waits for the type, finds that type's
// records alone, and a change of the type clears the record. It saves nothing.
import { columnName } from './backend';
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
    const type = page.getByRole('combobox', { name: columnName('vi', 'lead_type'), exact: true });
    const lead = page.getByRole('combobox', { name: columnName('vi', 'lead'), exact: true });
    await expect(lead, 'the search waits for a type').toBeDisabled();
    expect(searched, 'and asks for nothing').toEqual([]);

    await type.click();
    await page.getByRole('option', { name: columnName('vi', 'meetup'), exact: true }).click();
    await lead.click();
    await lead.fill('WebAssembly');
    await page.getByRole('option', { name: /^WebAssembly beyond the browser/ }).click();
    await expect(lead).toHaveValue('WebAssembly beyond the browser');
    expect(new Set(searched), 'the search sends the type').toEqual(new Set(['meetup']));

    await type.click();
    await page.getByRole('option', { name: columnName('vi', 'post'), exact: true }).click();
    await expect(lead, 'a meetup leads no issue as a post').toHaveValue('');
    await lead.click();
    await lead.fill('WebAssembly components in practice');
    await page.getByRole('option', { name: 'WebAssembly components in practice', exact: true }).click();
    await expect(lead).toHaveValue('WebAssembly components in practice');
    expect(searched.at(-1), 'the search sends the new type').toBe('post');
});
