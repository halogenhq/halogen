// Export: the subscribers' workbook export, which is queued: the list opens again with a toast, and the
// notification links the admin to the file in a new tab. The server's queue is `sync`, so the batch runs during its
// request. The scenario adds a read notification.
import type { Browser, Page } from '@playwright/test';

import { expect, logIn, test } from './support';

async function newPage(browser: Browser) {
    const context = await browser.newContext();
    const page = await context.newPage();
    await logIn(page);
    return page;
}

/** Opens the bell's drawer and returns the notification titled `title`. */
async function notification(page: Page, title: string) {
    await page.getByRole('button', { name: /^Notifications/ }).click();
    const drawer = page.getByRole('dialog', { name: 'Notifications' });
    return drawer.getByRole('listitem').filter({ hasText: title }).first();
}

test("the mailing list's workbook reaches the admin who asked for it", async ({ browser }) => {
    const page = await newPage(browser);
    await page.goto('/admin/subscribers');
    await page.getByRole('button', { name: 'Export', exact: true }).click();
    await page.waitForURL(/\/admin\/subscribers(\?|$)/);
    await expect(page.locator('[data-sonner-toast]').filter({ hasText: 'Export started' })).toBeVisible();

    const ready = await notification(page, 'Export ready');
    const download = ready.getByRole('button', { name: 'Download', exact: true });
    await expect(download).toHaveAttribute('target', '_blank');
    const file = await page.request.get((await download.getAttribute('href'))!);
    expect(file.status()).toBe(200);
    expect(file.headers()['content-type']).toBe('application/vnd.openxmlformats-officedocument.spreadsheetml.sheet');
    expect(file.headers()['content-disposition']).toContain('subscribers.xlsx');
    await page.context().close();
});
