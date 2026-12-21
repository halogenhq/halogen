// The selects of a standard's codes: the server sends codes, and the browser names them in the user's language. A
// moderator who reads Vietnamese finds a venue's country as "Việt Nam" on its page, and among the three that the
// magazine runs meetups in on its form. An editor finds a colleague's time zone by its city. They save nothing.
import { words } from './backend';
import { audit, expect, staff, test } from './support';

const vi = words('vi');

test.describe('a moderator', () => {
    test.use({ storageState: staff('moderator') });

    test("reads a venue's country in Vietnamese", async ({ page }) => {
        await page.goto('/admin/forge/venues/1');
        await expect(page.getByText('Việt Nam', { exact: true }), 'the page names the country').toBeVisible();

        await page.goto('/admin/forge/venues/1/edit');
        const country = page.getByRole('combobox', { name: 'Quốc gia', exact: true });
        await expect(country, 'and so does the form').toHaveText('Việt Nam');
        await country.click();
        await expect(page.getByRole('option'), 'by their names in Vietnamese').toHaveText([
            'Singapore',
            'Thái Lan',
            'Việt Nam',
        ]);
        await audit(page, "a venue's countries");
    });
});

test.describe('an editor', () => {
    test.use({ storageState: staff('editor') });

    test("finds a colleague's time zone by its city", async ({ page }) => {
        await page.goto('/admin/forge/staff/3/contact-details');
        const zone = page.getByRole('combobox', { name: 'Múi giờ', exact: true });
        await zone.fill('ho chi');
        const hanoi = page.getByRole('option', { name: 'Asia/Ho Chi Minh (GMT+7)', exact: true });
        await expect(hanoi, 'with its offset').toBeVisible();
        await expect(page.getByRole('option')).toHaveCount(1);
        await hanoi.click();
        await expect(zone).toHaveValue('Asia/Ho Chi Minh (GMT+7)');
        await expect(page.getByRole('button', { name: vi['resources.form.save'], exact: true })).toBeEnabled();
    });
});
