// Dates and times as a browser draws them, which jsdom can't: the calendar's month is seven equal columns with its
// arrows beside its month and year (UX-002); a date's input draws the same focus halo as a text input (UX-029); the
// dashboard's Days say that To is empty when only From is typed (UX-011); and the comments' date filter names both
// ends and opens the calendar from either (UX-018). It changes no data.
import type { Locator } from '@playwright/test';

import { expect, openDashboard, staff, test } from './support';

test.use({ storageState: staff('admin') });

async function box(locator: Locator) {
    const found = await locator.boundingBox();
    if (!found) throw new Error('not visible');
    return found;
}

test("the calendar's month is seven equal columns", async ({ page }) => {
    await openDashboard(page);
    await page
        .getByRole('form', { name: 'Filters' })
        .getByRole('button', { name: /^Choose a date for/ })
        .first()
        .click();
    const grid = page.getByRole('grid');
    await expect(grid).toBeVisible();
    const headers = grid.getByRole('columnheader');
    await expect(headers, 'a header for each day of the week').toHaveCount(7);
    const widths = await headers.evaluateAll((cells) => cells.map((cell) => cell.getBoundingClientRect().width));
    expect(Math.min(...widths), 'the columns are the cell size wide').toBeGreaterThanOrEqual(28);
    expect(Math.max(...widths) - Math.min(...widths), 'the columns are equal').toBeLessThan(1);
    const days = await grid
        .getByRole('row')
        .nth(2)
        .getByRole('gridcell')
        .evaluateAll((cells) => cells.map((cell) => cell.getBoundingClientRect().width));
    expect(days, 'a week has seven days').toHaveLength(7);
    expect(Math.max(...days) - Math.min(...days), 'the days are equal').toBeLessThan(1);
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
    const width = (await box(page.getByRole('grid'))).width;
    await page.getByRole('combobox', { name: 'Year' }).selectOption('2031');
    await page.getByRole('combobox', { name: 'Month' }).selectOption({ label: 'September' });
    await expect(page.getByRole('grid', { name: 'September 2031' })).toBeVisible();
    expect((await box(page.getByRole('grid'))).width, 'the longest month keeps the width').toBeCloseTo(width, 0);
});

test("the dates' rings and ranges", async ({ page }) => {
    await openDashboard(page);
    const filters = page.getByRole('form', { name: 'Filters' });
    await filters.getByRole('textbox', { name: 'From' }).fill('12/01/2026');
    await filters.getByRole('button', { name: 'Apply' }).click();
    await expect(
        filters.getByText('Enter both dates: To is empty.'),
        'Apply with From alone says that To is empty',
    ).toBeVisible();
    await expect(filters.getByRole('textbox', { name: 'To' })).toHaveAttribute('aria-invalid', 'true');

    await page.goto('/admin/forge/meetups/6/edit');
    /** The control's ring once its transition ends. */
    const ring = (control: Locator) =>
        control.evaluate(async (input) => {
            await Promise.all(input.getAnimations().map((animation) => animation.finished));
            return getComputedStyle(input).boxShadow;
        });
    const date = page.getByRole('textbox', { name: 'Starts at' });
    await date.focus();
    // Around the field's text and its calendar button, which share a group.
    const halo = await ring(page.getByRole('group').filter({ has: date }).last());
    // The meetup's own title, which comes before its agenda items' titles.
    const title = page.getByRole('textbox', { name: 'Title', exact: true }).first();
    await title.focus();
    expect(halo, "a date's focus ring is a text input's").toBe(await ring(title));
});

test("the date filter's ends", async ({ page }) => {
    await page.goto('/admin/forge/comments');
    await page.getByRole('button', { name: /^Filters/ }).click();
    const received = page.getByRole('group', { name: 'Received' });
    // Each end is named by a label above it, as a form filter's are.
    for (const end of ['From', 'Until']) {
        await expect(received.getByText(end, { exact: true }), `${end} shows its name`).toBeVisible();
        await expect(
            received.getByRole('textbox', { name: end, exact: true }),
            `${end} is its input's name`,
        ).toBeVisible();
    }
    await received.getByRole('button', { name: 'Choose a date for Until' }).click();
    await expect(page.getByRole('grid'), 'the end opens the calendar too').toBeVisible();
});
