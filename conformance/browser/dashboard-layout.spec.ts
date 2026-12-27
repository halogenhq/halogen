// The home that an admin arranges for herself: from the keyboard alone, she picks the next meetup up by its handle, puts
// it first and finds it there after a reload; on a phone, she adds the posts of each week, takes a widget off by its
// menu and gets the declared dashboard back with Reset. axe finds no violation while she arranges it. Each scenario ends
// with the dashboard that the seed has.
import type { Page } from '@playwright/test';

import { audit, expect, openDashboard, staff, test } from './support';

test.use({ storageState: staff('admin') });

const handles = (page: Page) => page.getByRole('button', { name: /^Reorder / });
const announced = (page: Page, text: string) =>
    page.getByRole('alert').or(page.getByRole('status')).filter({ hasText: text });
const saved = (page: Page, method: string) =>
    page.waitForResponse(
        (response) => response.url().endsWith('/admin/forge/layout') && response.request().method() === method,
    );

test('a widget moves by keyboard alone, and a reload keeps its place', async ({ page }) => {
    await openDashboard(page);
    await page.getByRole('button', { name: 'Customize', exact: true }).press('Enter');
    await expect(handles(page)).toHaveCount(6);
    await audit(page, 'the dashboard that the user arranges');

    const handle = page.getByRole('button', { name: 'Reorder Next meetup' });
    await handle.focus();
    await expect(handle).toHaveAccessibleDescription(/^Press Space or Enter to pick it up/);
    await page.keyboard.press('Space');
    await expect(announced(page, 'Picked up Next meetup, position 6 of 6')).toBeAttached();
    await page.keyboard.press('Home');
    await expect(announced(page, 'Next meetup, position 1 of 6')).toBeAttached();
    const write = saved(page, 'PUT');
    await page.keyboard.press('Space');
    await write;
    await expect(announced(page, 'Dropped Next meetup at position 1 of 6')).toBeAttached();
    await expect(handles(page).first()).toHaveAccessibleName('Reorder Next meetup');
    await expect(handle, 'the handle keeps the focus').toBeFocused();

    await openDashboard(page);
    await page.getByRole('button', { name: 'Customize', exact: true }).press('Enter');
    await expect(handles(page).first(), 'the server keeps the place').toHaveAccessibleName('Reorder Next meetup');

    await page.getByRole('button', { name: 'Reset', exact: true }).press('Enter');
    const reset = saved(page, 'DELETE');
    await page
        .getByRole('alertdialog', { name: 'Reset this dashboard?' })
        .getByRole('button', { name: 'Reset' })
        .press('Enter');
    await reset;
    await expect(handles(page).last()).toHaveAccessibleName('Reorder Next meetup');
});

test.describe('on a phone', () => {
    test.use({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });

    test('a tap adds a widget, takes one off and resets the dashboard', async ({ page }) => {
        await openDashboard(page);
        await page.getByRole('button', { name: 'Customize', exact: true }).tap();
        await expect(handles(page)).toHaveCount(6);
        await audit(page, 'the dashboard that the user arranges on a phone');

        const added = saved(page, 'PUT');
        await page.getByRole('button', { name: 'Add', exact: true }).tap();
        await page.getByRole('menuitem', { name: 'Published per week' }).tap();
        await added;
        await expect(handles(page)).toHaveCount(7);
        await expect(handles(page).last()).toHaveAccessibleName('Reorder Published per week');

        const removed = saved(page, 'PUT');
        await page.getByRole('button', { name: 'Options for Next meetup' }).tap();
        await page.getByRole('menuitem', { name: 'Remove' }).tap();
        await removed;
        await expect(page.getByRole('button', { name: 'Reorder Next meetup' })).toHaveCount(0);
        await page.getByRole('button', { name: 'Done', exact: true }).tap();
        await expect(handles(page)).toHaveCount(0);

        // The bar at the bottom leaves Customize to the header.
        await page.getByRole('heading', { name: 'Dashboard', level: 1 }).scrollIntoViewIfNeeded();
        await page.getByRole('button', { name: 'Customize', exact: true }).tap();
        await page.getByRole('button', { name: 'Reset', exact: true }).tap();
        const reset = saved(page, 'DELETE');
        await page
            .getByRole('alertdialog', { name: 'Reset this dashboard?' })
            .getByRole('button', { name: 'Reset' })
            .tap();
        await reset;
        await expect(handles(page)).toHaveCount(6);
        await expect(page.getByRole('button', { name: 'Reorder Next meetup' })).toBeVisible();
    });
});
