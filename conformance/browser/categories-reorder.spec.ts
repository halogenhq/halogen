// The magazine's sections, in the order of the website's menu, which the admin puts in order from the categories list:
// Reorder records turns each row's leading cell into a handle and sets the row's link and actions aside,
// and Finish reordering brings them back. The order holds after a reload. The scenario puts the sections back in the
// seed's order before it ends.
import type { Locator, Page } from '@playwright/test';
import { expect, records, staff, test } from './support';

test.use({ storageState: staff('admin') });

/** The sections' names, in the order that the list shows them. */
const order = (categories: Locator) =>
    categories
        .locator('[data-halogen-table-cell]')
        .evaluateAll((cells) =>
            cells
                .filter((cell) => cell.getAttribute('data-halogen-table-cell') === 'name')
                .map((cell) => (cell as HTMLElement).innerText),
        );

/** Moves the row of the section named `name` up by one, from the keyboard, and waits for the server to keep it. */
async function moveUp(page: Page, categories: Locator, name: string) {
    const saved = page.waitForResponse(
        (response) => response.request().method() === 'POST' && response.url().endsWith('/categories/reorderings'),
    );
    await categories.getByRole('button', { name: `Reorder ${name}`, exact: true }).focus();
    await page.keyboard.press('Space');
    await page.keyboard.press('ArrowUp');
    await page.keyboard.press('Space');
    await saved;
}

test("the sections' order moves by keyboard and holds after a reload", async ({ page }) => {
    await page.goto('/admin/forge/categories');
    // The list sorts and searches in the browser once its chunk loads, which draws the table anew.
    await page.waitForLoadState('networkidle');
    const categories = page.getByRole('table', { name: 'Categories', exact: true });
    await records(categories).first().waitFor();
    const seeded = await order(categories);
    const [first, second, ...rest] = seeded;

    await page.getByRole('button', { name: 'Reorder records' }).click();
    await expect(page.getByRole('button', { name: 'Finish reordering' })).toBeVisible();
    await expect(categories.getByRole('button', { name: 'Open actions' }), 'the actions step aside').toHaveCount(0);

    await moveUp(page, categories, second);
    await expect.poll(() => order(categories)).toEqual([second, first, ...rest]);
    await page.getByRole('button', { name: 'Finish reordering' }).click();
    await expect(categories.getByRole('button', { name: `Reorder ${first}`, exact: true })).toHaveCount(0);
    await expect(categories.getByRole('button', { name: 'Open actions' }).first()).toBeVisible();

    await page.reload();
    await page.waitForLoadState('networkidle');
    await records(categories).first().waitFor();
    await expect.poll(() => order(categories), 'the order holds after a reload').toEqual([second, first, ...rest]);

    await page.getByRole('button', { name: 'Reorder records' }).click();
    await moveUp(page, categories, first);
    await expect.poll(() => order(categories)).toEqual(seeded);
});
