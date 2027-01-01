// Dates in a browser: the calendar's arrows are clear of its month and year; a date years away is two choices and a day;
// the dashboard's Days say that To is empty when only From is typed; and the comments' date filter names both ends and
// opens the calendar from either. It changes no data.
import type { Locator } from '@playwright/test';

import { expect, openDashboard, staff, test } from './support';

test.use({ storageState: staff('admin') });

async function box(locator: Locator) {
    const found = await locator.boundingBox();
    if (!found) throw new Error('not visible');
    return found;
}

test("the calendar's next month is clear of its year", async ({ page }) => {
    await openDashboard(page);
    await page
        .getByRole('form', { name: 'Filters' })
        .getByRole('button', { name: /^Choose a date for/ })
        .first()
        .click();
    await expect(page.getByRole('grid')).toBeVisible();
    const year = await box(page.getByRole('combobox', { name: 'Year' }));
    const next = await box(page.getByRole('button', { name: 'Next month' }));
    expect(next.x, 'Next sits after the year, not on it').toBeGreaterThanOrEqual(year.x + year.width);
});

test('a date years away is two choices and a day', async ({ page }) => {
    await page.goto('/admin/forge/meetups/6/edit');
    const date = page.getByRole('textbox', { name: 'Starts at' });
    await date.fill('');
    await expect(date, 'an empty date shows its format').toHaveAttribute('placeholder', 'MM/DD/YYYY');
    await page.getByRole('button', { name: 'Choose a date for Starts at' }).click();
    await page.getByRole('combobox', { name: 'Year' }).selectOption('2031');
    await page.getByRole('combobox', { name: 'Month' }).selectOption({ label: 'September' });
    await expect(page.getByRole('grid', { name: 'September 2031' })).toBeVisible();
});

test("a range says which end is empty", async ({ page }) => {
    await openDashboard(page);
    const filters = page.getByRole('form', { name: 'Filters' });
    await filters.getByRole('textbox', { name: 'From' }).fill('12/01/2026');
    await filters.getByRole('button', { name: 'Apply' }).click();
    await expect(
        filters.getByText('Enter both dates: To is empty'),
        'Apply with From alone says that To is empty',
    ).toBeVisible();
    await expect(filters.getByRole('textbox', { name: 'To' })).toHaveAttribute('aria-invalid', 'true');
});

test("the date filter's ends", async ({ page }) => {
    await page.goto('/admin/forge/comments');
    await page.getByRole('button', { name: /^Filters/ }).click();
    const received = page.getByRole('group', { name: 'Received' });
    // Each end is named by a label above it, as a form filter's are.
    for (const end of ['From', 'To']) {
        await expect(received.getByText(end, { exact: true }), `${end} shows its name`).toBeVisible();
        await expect(
            received.getByRole('textbox', { name: end, exact: true }),
            `${end} is its input's name`,
        ).toBeVisible();
    }
    await received.getByRole('button', { name: 'Choose a date for To' }).click();
    await expect(page.getByRole('grid'), 'the end opens the calendar too').toBeVisible();
});
