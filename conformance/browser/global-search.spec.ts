// The global search in the command palette, opened from the top bar's search field: typing searches the magazine's
// records, posts first with their author and category, under the pages that match; the open palette with its records
// passes axe; and the arrow keys and Enter open a post, which a click with Ctrl or Cmd opens in a tab. It searches the
// seeded posts and changes nothing.
import type { Page } from '@playwright/test';

import { audit, expect, openDashboard, staff, test } from './support';

test.use({ storageState: staff('admin') });

const palette = (page: Page) => page.getByRole('dialog', { name: 'Command palette' });

test('the top bar opens the palette, which finds a post by its title, and Enter opens it', async ({ page }) => {
    await openDashboard(page);
    // The top bar heads the page's main landmark, as it does for the sidebar's toggle.
    await page.getByRole('main').getByRole('button', { name: 'Search' }).click();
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
    ).toHaveAccessibleName('Posts');
    await expect(post).toContainText('Author: ');
    await expect(post).toContainText('Category: ');
    await audit(page, 'the palette with records');

    while ((await input.getAttribute('aria-activedescendant')) !== (await post.getAttribute('id'))) {
        await page.keyboard.press('ArrowDown');
    }
    await page.keyboard.press('Enter');
    await page.waitForURL(/\/admin\/forge\/posts\/\d+\/edit$/);
    await expect(page.getByRole('heading', { level: 1 })).toContainText('React 19 in practice');
});

test('a click with Ctrl or Cmd opens a result in a tab, and leaves the palette open', async ({ page, context }) => {
    await page.goto('/admin/forge/posts');
    await page.getByRole('heading', { level: 1 }).waitFor();
    await page.keyboard.press('ControlOrMeta+k');
    await palette(page).getByRole('combobox').fill('React 19');
    const opened = context.waitForEvent('page');
    await palette(page)
        .getByRole('option', { name: /^React 19 in practice/ })
        .click({ modifiers: ['ControlOrMeta'] });
    await expect(await opened).toHaveURL(/\/admin\/forge\/posts\/\d+\/edit$/);
    await expect(palette(page)).toBeVisible();
    await expect(page).toHaveURL('/admin/forge/posts');
});

test('the first word typed after the shortcut reaches the palette whole', async ({ page }) => {
    // As soon as the page shows. An idle network says nothing here: it comes while a slow device still draws the page.
    await page.goto('/admin/forge/posts', { waitUntil: 'commit' });
    await page.getByRole('heading', { level: 1 }).waitFor();
    await page.keyboard.press('ControlOrMeta+k');
    await page.keyboard.type('rust', { delay: 60 });
    await expect(palette(page).getByRole('combobox')).toHaveValue('rust');
});

test('the palette ends within the window of a phone held sideways', async ({ page }) => {
    await page.setViewportSize({ width: 844, height: 390 });
    await page.goto('/admin/forge/posts');
    await page.getByRole('button', { name: /^Search/ }).click();
    const last = palette(page).getByRole('option').last();
    await last.scrollIntoViewIfNeeded();
    await expect(last).toBeInViewport({ ratio: 1 });
});
