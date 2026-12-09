// The global search in the command palette: ⌘K or Ctrl+K, or the top bar's search field, opens it; typing searches
// the magazine's records, posts first with their author and category, under the pages that match; the arrow keys and
// Enter open a post; Escape clears the search, as UI SDK's Command does, then closes the palette and gives the focus
// back to the field that opened it; and the open palette with its records passes axe. It searches the seeded posts and
// changes nothing.
import type { Page } from '@playwright/test';

import { audit, expect, logIn, test } from './support';

const palette = (page: Page) => page.getByRole('dialog', { name: 'Command palette' });

test('the palette finds a post by its title, and Enter opens it', async ({ page }) => {
    await logIn(page);
    await page.keyboard.press('ControlOrMeta+k');
    const input = palette(page).getByRole('combobox');
    await input.fill('React 19');
    const title = /^React 19 in practice/;
    const post = palette(page).getByRole('option', { name: title });
    await expect(post).toBeVisible();
    // Posts come first among the records, and each says who wrote it and where it runs. The group's filter takes a
    // locator relative to the group.
    await expect(
        palette(page)
            .getByRole('group')
            .filter({ has: page.getByRole('option', { name: title }) }),
    ).toHaveAccessibleName(/posts/i);
    await expect(post).toContainText('Author: ');
    await expect(post).toContainText('Category: ');

    while ((await input.getAttribute('aria-activedescendant')) !== (await post.getAttribute('id'))) {
        await page.keyboard.press('ArrowDown');
    }
    await page.keyboard.press('Enter');
    await page.waitForURL(/\/admin\/forge\/posts\/\d+$/);
    await expect(page.getByRole('heading', { level: 1 })).toContainText('React 19 in practice');
});

test('the top bar opens the search, and Escape gives the focus back to it', async ({ page }) => {
    await logIn(page);
    // The top bar heads the page's main landmark, as it does for the sidebar's toggle.
    const field = page.getByRole('main').getByRole('button', { name: 'Search' });
    await field.click();
    await palette(page).getByRole('combobox').fill('React 19');
    await expect(palette(page).getByRole('option', { name: /^React 19 in practice/ })).toBeVisible();
    await audit(page, 'the palette with records');

    await page.keyboard.press('Escape');
    await expect(palette(page).getByRole('combobox'), 'the first Escape clears the search').toHaveValue('');
    await expect(palette(page)).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(palette(page)).toBeHidden();
    await expect(field).toBeFocused();
});

test('the palette says when no record matches', async ({ page }) => {
    await logIn(page);
    await page.keyboard.press('ControlOrMeta+k');
    await palette(page).getByRole('combobox').fill('subscribers');
    // The Subscribers page matches, and no record does.
    await expect(palette(page).getByRole('option', { name: /^Subscribers/ })).toBeVisible();
    await expect(palette(page).getByText('No records match')).toBeVisible();
});
