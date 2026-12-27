// A page on paper: a list and a record's page print what the user reads and none of the panel's controls, light from a
// dark panel, and the screen comes back after. It changes nothing.
import type { Page } from '@playwright/test';

import { columnHeaders, expect, navigation, records, SELECT_RECORD, staff, test } from './support';

test.use({ storageState: staff('admin'), colorScheme: 'dark' });

/** Lays the page out for the paper, with the event that the browser fires before it prints. */
async function print(page: Page) {
    await page.evaluate(() => dispatchEvent(new Event('beforeprint')));
    await page.emulateMedia({ media: 'print' });
}

test('a list and a record print without the panel around them, light from a dark panel', async ({ page }) => {
    const root = page.getByRole('document');
    await page.goto('/admin/forge/meetups');
    const table = page.getByRole('table');
    const meetup = records(table).first();
    await expect(meetup.getByRole('checkbox', { name: SELECT_RECORD })).toBeVisible();
    await expect(root).toHaveClass(/\bdark\b/);

    await print(page);
    await expect(page.getByRole('heading', { level: 1, name: 'Meetups' })).toBeVisible();
    await expect(columnHeaders(table).filter({ hasText: 'Title' })).toBeVisible();
    await expect(meetup.getByRole('rowheader')).toBeVisible();
    await expect(root, 'the paper is light').not.toHaveClass(/\bdark\b/);
    await expect(navigation(page), 'the sidebar stays on the screen').toBeHidden();
    await expect(page.getByRole('searchbox')).toBeHidden();
    await expect(meetup.getByRole('checkbox')).toBeHidden();
    await expect(meetup.getByRole('button')).toHaveCount(0);

    await page.emulateMedia({ media: null });
    await page.evaluate(() => dispatchEvent(new Event('afterprint')));
    await expect(root, 'the panel is dark again').toHaveClass(/\bdark\b/);
    await expect(meetup.getByRole('checkbox', { name: SELECT_RECORD })).toBeVisible();

    await meetup.getByRole('rowheader').getByRole('link').click();
    const edit = page.getByRole('main').getByRole('link', { name: 'Edit', exact: true });
    await expect(edit).toBeVisible();
    await expect(page.getByRole('tab', { name: /^Agenda/ })).toBeVisible();
    await print(page);
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    await expect(page.getByRole('main').getByText('Capacity', { exact: true })).toBeVisible();
    await expect(page.getByRole('table')).toBeVisible();
    await expect(edit).toBeHidden();
    await expect(navigation(page)).toBeHidden();
});
