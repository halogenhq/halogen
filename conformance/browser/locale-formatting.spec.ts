// The request's formatting locale: the panel writes numbers and amounts of money in the staff member's language,
// whatever the browser's (`src/admin/mod.rs`). From an English browser, the admin, Linh Tran, switches her profile to
// Vietnamese and reads the writers' fees as "2.500.000 ₫" in the posts' fee column, which she shows from the list's View
// menu, and the month's total beside the đồng sign in the Writer fees widget, which is "0 ₫" until a paid post runs in
// the month; types "2.500.000" into a post's fee, which saves the number 2500000 and reads back grouped beside the đồng
// sign; and switches back to English, where the same fee reads "₫2,500,000". It saves a seeded post's fee as the value
// it had.
import type { Page } from '@playwright/test';

import { columnName, newsroom } from './backend';
import { expect, records, staff, test } from './support';

test.use({ storageState: staff('admin') });

test.use({ locale: 'en-US' });

/**
 * The posts list narrowed to Bao Le's articles on WebAssembly components, which the seed pays 2,500,000 đồng each, so
 * that the posts that earlier scenarios created don't push them off the first page.
 */
const PAID_POSTS = '/admin/forge/posts?search=WebAssembly+components';

/** An amount of đồng as Vietnamese writes it: dots between the thousands, then a no-break space and the sign. */
const VIETNAMESE_DONG = /^\d{1,3}(\.\d{3})* ₫$/;

/**
 * Chooses the admin's language on her profile and saves it with the Save button of the profile's language, `save`,
 * then waits for the profile to come back in the chosen one, whose Save button reads `saved`: a visit that started
 * before the save had answered would still find the language she had.
 */
async function chooseLanguage(page: Page, language: string, save: string, saved: string) {
    await page.goto('/admin/forge/profile');
    await page.getByRole('radio', { name: language }).check();
    await page.getByRole('button', { name: save, exact: true }).click();
    await page.getByRole('button', { name: saved, exact: true }).waitFor();
}

test("an admin reads and types the writers' fees in her language", async ({ page }) => {
    await chooseLanguage(page, 'Tiếng Việt', 'Save changes', 'Lưu thay đổi');
    // The admin reads English again whatever fails, since the suite's other scenarios sign her in.
    try {
        await page.goto('/admin/forge');
        // The widget's heading reads in her language too, from The Forge's catalog.
        const fees = page.getByRole('region', { name: newsroom('vi')['widgets.writer_fees'], exact: true });
        await expect(fees.getByText(VIETNAMESE_DONG).first(), 'the Writer fees widget writes đồng in Vietnamese').toBeVisible();

        await page.goto(PAID_POSTS);
        // The posts' list takes its name from The Forge's catalog, in her language, and opens without its fee column,
        // which she shows from the list's View menu.
        const table = page.getByRole('table', { name: 'Bài viết', exact: true });
        await records(table).first().waitFor();
        await page.getByRole('button', { name: 'Hiển thị', exact: true }).click();
        await page.getByRole('button', { name: 'Cột', exact: true }).click();
        const columns = page.getByRole('dialog', { name: 'Cột' });
        await columns.getByRole('checkbox', { name: columnName('vi', 'fee'), exact: true }).click();
        await columns.getByRole('button', { name: 'Áp dụng', exact: true }).click();
        await expect(columns).toHaveCount(0);
        const paid = records(table).filter({ has: page.getByRole('cell', { name: '2.500.000 ₫', exact: true }) });
        await expect(paid.first(), "the posts' fee column writes the fee in Vietnamese").toBeVisible();
        await paid.first().getByRole('link').first().click();
        await page.waitForURL(/\/admin\/forge\/posts\/\d+\/edit$/);

        const fee = page.getByRole('spinbutton', { name: columnName('vi', 'fee'), exact: true });
        await expect(fee, 'the fee input groups the amount as Vietnamese does').toHaveValue('2.500.000');
        await expect(page.getByText('₫', { exact: true }), 'with the đồng sign beside it').toBeVisible();
        await fee.fill('2.500.000');
        await page.getByRole('button', { name: 'Lưu thay đổi', exact: true }).click();
        await page.waitForLoadState('networkidle');
        await expect(
            page.getByRole('spinbutton', { name: columnName('vi', 'fee'), exact: true }),
            'the save kept 2500000',
        ).toHaveValue('2.500.000');
        await expect(fee, 'with no error under it').toHaveAttribute('aria-invalid', 'false');
    } finally {
        await chooseLanguage(page, 'English', 'Lưu thay đổi', 'Save changes');
    }
    await page.goto(PAID_POSTS);
    await expect(
        records(page.getByRole('table', { name: 'Posts', exact: true })).getByRole('cell', {
            name: '₫2,500,000',
            exact: true,
        }),
        'in English the same fee reads ₫2,500,000',
    ).not.toHaveCount(0);
});

