// Dates and times as a browser draws them, which jsdom can't: the calendar's month is seven equal columns with its
// arrows beside the heading (UX-002); a date's input and a time's segments draw the same focus halo as a text input
// (UX-029); a meetup's stepped times and typed times share one clock (UX-017); the dashboard's Days say that To is
// empty when only From is typed (UX-011); the comments' date filter names both ends and opens the calendar from either
// (UX-018); and the range's zone note stays on the controls' row under an error (UX-069). It changes no data.
import type { Locator } from '@playwright/test';

import { expect, logIn, test } from './support';

/** The box of `locator` in the page. */
async function box(locator: Locator) {
    const found = await locator.boundingBox();
    if (!found) throw new Error('not visible');
    return found;
}

test("the calendar's month is seven equal columns", async ({ page }) => {
    await logIn(page);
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
    const heading = await box(
        page
            .getByRole('dialog')
            .getByText(/\d{4}$/)
            .first(),
    );
    const next = await box(page.getByRole('button', { name: 'Next month' }));
    expect(next.x, 'Next sits after the heading, not on it').toBeGreaterThanOrEqual(heading.x + heading.width);
});

test("the dates' rings and ranges", async ({ page }) => {
    await logIn(page);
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
    const halo = await ring(date);
    // The meetup's own title, which comes before its agenda items' titles.
    const title = page.getByRole('textbox', { name: 'Title', exact: true }).first();
    await title.focus();
    expect(halo, "a date's focus ring is a text input's").toBe(await ring(title));
    // A time's segments draw their values from their attributes, and a 12-hour clock has a segment for its period.
    const twelve = await page
        .getByRole('combobox', { name: /^Time of / })
        .or(page.getByRole('group', { name: /^Time of / }))
        .evaluateAll((clocks) =>
            clocks.map(
                (clock) =>
                    /AM|PM/.test((clock as HTMLElement).innerText) || !!clock.querySelector('[data-type="dayPeriod"]'),
            ),
        );
    expect(new Set(twelve).size, "the form's times share one clock").toBe(1);

    await page.goto('/admin/forge/meetups/create');
    const saved = page.waitForResponse(
        (response) =>
            response.request().method() === 'POST' && new URL(response.url()).pathname === '/admin/forge/meetups',
    );
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await saved;
    const offset = page.getByRole('group', { name: 'When' }).getByText(/^GMT/);
    const time = page.getByRole('group', { name: 'When' }).getByRole('combobox', { name: 'Time of Ends at' });
    // The browser shows the required fields' errors at once, and the server's answer renders the form again.
    await expect
        .poll(
            async () => {
                const [note, control] = [await box(offset), await box(time)];
                return Math.abs(note.y + note.height / 2 - (control.y + control.height / 2));
            },
            { message: 'the zone note stays on the row' },
        )
        .toBeLessThan(4);
});

test("the date filter's ends", async ({ page }) => {
    await logIn(page);
    await page.goto('/admin/forge/comments');
    await page.getByRole('button', { name: /^Filters/ }).click();
    const received = page.getByRole('group', { name: 'Received' });
    for (const end of ['From', 'Until']) {
        await expect(received.getByRole('textbox', { name: end }), `${end} shows its name`).toHaveAttribute(
            'placeholder',
            end,
        );
    }
    await received.getByRole('button', { name: 'Choose a date for Until' }).click();
    await expect(page.getByRole('grid'), 'the end opens the calendar too').toBeVisible();
});
