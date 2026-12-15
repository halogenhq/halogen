// Import and export: an admin imports a partner's feed of syndicated posts through the list's dialog, which offers the
// example file, reads the header of the partner's semicolon-separated file, guesses the Original URL column by its
// label and leaves the others to choose, then finds the
// post filed under its original URL and the notification that says how the import went; axe on the dialog in light
// and dark mode. The workbook of the subscribers selected for a sponsor's report, which is queued once its dialog
// confirms the columns: the list opens again with a toast, and the notification links the admin to the file in a new
// tab. The server's queue is `sync`, so each batch runs during its request. The scenario adds one post, under a title and URL unique to the run,
// and two read notifications.
import type { Browser, Page } from '@playwright/test';

import { audit, expect, openDashboard, records, signIn, test, toast } from './support';

async function newPage(browser: Browser, colorScheme: 'light' | 'dark' = 'light') {
    const context = await browser.newContext({ colorScheme });
    const page = await context.newPage();
    await signIn(page, 'admin');
    await openDashboard(page);
    return page;
}

/** Opens the bell's drawer and returns the notification titled `title`. */
async function notification(page: Page, title: string) {
    await page.getByRole('button', { name: /^Notifications/ }).click();
    const drawer = page.getByRole('dialog', { name: 'Notifications' });
    return drawer.getByRole('listitem').filter({ hasText: title }).first();
}

test('a partner feed is imported as syndicated posts, filed under their original URL', async ({ browser, run }) => {
    const page = await newPage(browser);
    const title = `Syndicated ${run}`;
    const url = `https://partner.example/${run}`;
    await page.goto('/admin/forge/posts');
    await page.getByRole('button', { name: 'Import', exact: true }).click();
    const dialog = page.getByRole('dialog', { name: 'Import Posts' });
    await expect(dialog.getByRole('link', { name: 'Download example CSV' })).toHaveAttribute(
        'href',
        /\/admin\/forge\/posts\/imports\/example$/,
    );
    // The label names the drop zone's browse button (54f6a94fb), which opens the picker.
    const choosing = page.waitForEvent('filechooser');
    await dialog.getByLabel('File', { exact: true }).click();
    const chooser = await choosing;
    await chooser.setFiles({
        name: 'feed.csv',
        mimeType: 'text/csv',
        buffer: Buffer.from(`Headline;Original URL;Section\r\n${title};${url};Opinion\r\n`),
    });
    // The file's Original URL matches the column's label; Headline and Section are for the user to choose.
    await expect(dialog.getByRole('combobox', { name: 'Original URL' })).toContainText('Original URL');
    await expect(dialog.getByRole('combobox', { name: 'Title', exact: true })).toContainText("Don't import");
    await audit(page, 'the import dialog');

    await dialog.getByRole('button', { name: 'Import', exact: true }).click();
    await expect(dialog.getByText("Choose the file's column for Title.")).toBeVisible();
    await dialog.getByRole('combobox', { name: 'Title', exact: true }).click();
    await page.getByRole('option', { name: 'Headline', exact: true }).click();
    await dialog.getByRole('combobox', { name: 'Category' }).click();
    await page.getByRole('option', { name: 'Section', exact: true }).click();
    await dialog.getByRole('button', { name: 'Import', exact: true }).click();
    await expect(dialog).toBeHidden();
    await expect(toast(page, 'Import started')).toBeVisible();

    const imported = await notification(page, 'Import finished');
    await expect(imported).toContainText('1 row imported.');
    await page.keyboard.press('Escape');
    await page.goto(`/admin/forge/posts?search=${encodeURIComponent(title)}`);
    const row = page.getByRole('table', { name: 'Posts', exact: true }).getByRole('row', { name: new RegExp(title) });
    await expect(row).toContainText('Opinion');
    await page.context().close();

    const dark = await newPage(browser, 'dark');
    await dark.goto('/admin/forge/posts');
    await dark.getByRole('button', { name: 'Import', exact: true }).click();
    await expect(dark.getByRole('dialog', { name: 'Import Posts' })).toBeVisible();
    await audit(dark, 'the import dialog in dark mode');
    await dark.context().close();
});

test("the mailing list's workbook reaches the admin who asked for it", async ({ browser }) => {
    const page = await newPage(browser);
    await page.goto('/admin/forge/subscribers');
    // A sponsor's report holds the readers that the team selects.
    const readers = records(page.getByRole('table', { name: 'Subscribers', exact: true }));
    await readers.nth(0).getByRole('checkbox', { name: 'Select row' }).check();
    await readers.nth(1).getByRole('checkbox', { name: 'Select row' }).check();
    await page.getByRole('button', { name: 'Export', exact: true }).click();
    // The dialog chooses the file's columns, all of them to begin with.
    const dialog = page.getByRole('dialog', { name: 'Export Subscribers' });
    await dialog.getByRole('button', { name: 'Export', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/subscribers(\?|$)/);
    await expect(toast(page, 'Export started')).toBeVisible();

    const ready = await notification(page, 'Export ready');
    const download = ready.getByRole('link', { name: 'Download', exact: true });
    await expect(download).toHaveAttribute('target', '_blank');
    const file = await page.request.get((await download.getAttribute('href'))!);
    expect(file.status()).toBe(200);
    expect(file.headers()['content-type']).toBe('application/vnd.openxmlformats-officedocument.spreadsheetml.sheet');
    expect(file.headers()['content-disposition']).toContain('subscribers.xlsx');
    await page.context().close();
});
