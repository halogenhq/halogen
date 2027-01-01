// Import and export. An admin imports a partner's feed of syndicated posts through the list's dialog, which offers the
// example file, reads the header of the partner's semicolon-separated file, guesses the Original URL column by its
// label and leaves the others to choose, then finds the post filed under its original URL and the notification that
// says how the import went. They import a meetup's sign-up sheet into the mailing list, and ask its new reader to
// confirm. The workbook of the subscribers selected for a sponsor's report is queued once its dialog confirms the
// columns: a toast says that it is ready, and the notification links the admin to the file in a new tab. The report as
// a CSV file downloads at once, with the addresses masked as its dialog asks. On a short phone the import's sheet keeps
// its columns and its buttons in reach. axe checks each dialog, the feed's in light and dark mode. The server's queue
// is `sync`, so each batch runs during its request. The scenarios add one post and one reader, each under a name unique
// to the run, and read notifications.
import { readFileSync } from 'node:fs';

import type { Browser, Locator, Page } from '@playwright/test';

import { audit, cellsOf, expect, openDashboard, records, SELECT_RECORD, signIn, test, toast } from './support';

async function newPage(browser: Browser, colorScheme: 'light' | 'dark' = 'light') {
    const context = await browser.newContext({ colorScheme });
    const page = await context.newPage();
    await signIn(page, 'admin');
    await openDashboard(page);
    return page;
}

/** Gives the import's `dialog` a CSV file of `rows`. */
async function choose(page: Page, dialog: Locator, name: string, rows: string[]) {
    const choosing = page.waitForEvent('filechooser');
    await dialog.getByRole('button', { name: 'File: browse' }).click();
    const chooser = await choosing;
    await chooser.setFiles({ name, mimeType: 'text/csv', buffer: Buffer.from(`${rows.join('\r\n')}\r\n`) });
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
    await choose(page, dialog, 'feed.csv', ['Headline;Original URL;Section', `${title};${url};Opinion`]);
    // The file's Original URL matches the column's label; Headline and Section are for the user to choose.
    await expect(dialog.getByRole('combobox', { name: 'Original URL' })).toContainText('Original URL');
    await expect(dialog.getByRole('combobox', { name: 'Title', exact: true })).toContainText("Don't import");
    await audit(page, 'the import dialog');

    await dialog.getByRole('button', { name: 'Import', exact: true }).click();
    await expect(dialog.getByText("Choose the file's column for Title")).toBeVisible();
    await dialog.getByRole('combobox', { name: 'Title', exact: true }).click();
    await page.getByRole('option', { name: 'Headline', exact: true }).click();
    await dialog.getByRole('combobox', { name: 'Category' }).click();
    await page.getByRole('option', { name: 'Section', exact: true }).click();
    await dialog.getByRole('button', { name: 'Import', exact: true }).click();
    await expect(dialog).toBeHidden();
    await expect(toast(page, 'Import finished')).toBeVisible();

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
    await readers.nth(0).getByRole('checkbox', { name: SELECT_RECORD }).check();
    await readers.nth(1).getByRole('checkbox', { name: SELECT_RECORD }).check();
    await page.getByRole('button', { name: 'Export', exact: true }).click();
    // The dialog chooses the file's columns, all of them to begin with.
    const dialog = page.getByRole('dialog', { name: 'Export Subscribers' });
    await dialog.getByRole('button', { name: 'Export', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/subscribers(\?|$)/);
    await expect(toast(page, 'Export ready')).toBeVisible();

    const ready = await notification(page, 'Export ready');
    const download = ready.getByRole('link', { name: 'Download', exact: true });
    await expect(download).toHaveAttribute('target', '_blank');
    const file = await page.request.get((await download.getAttribute('href'))!);
    expect(file.status()).toBe(200);
    expect(file.headers()['content-type']).toBe('application/vnd.openxmlformats-officedocument.spreadsheetml.sheet');
    expect(file.headers()['content-disposition']).toContain('subscribers.xlsx');
    await page.context().close();
});

test("a sponsor's report masks the addresses of its readers", async ({ browser, errors }) => {
    // The export leaves for the file's one-time link as an Inertia location visit, whose 409 the browser reports.
    errors.allow(/status of 409/);
    const page = await newPage(browser);
    await page.goto('/admin/forge/subscribers');
    const readers = records(page.getByRole('table', { name: 'Subscribers', exact: true }));
    const addresses: string[] = [];
    for (const row of [0, 1]) {
        await readers.nth(row).getByRole('checkbox', { name: SELECT_RECORD }).check();
        addresses.push((await cellsOf(readers.nth(row)).nth(1).innerText()).trim());
    }
    await page.getByRole('button', { name: 'Export', exact: true }).click();
    const dialog = page.getByRole('dialog', { name: 'Export Subscribers' });
    const masks = dialog.getByRole('switch', { name: 'Mask the addresses' });
    await expect(masks, 'the mailing service needs the whole addresses').not.toBeChecked();
    await audit(page, "the export's dialog with its options");

    await dialog.getByRole('radio', { name: 'CSV', exact: true }).click();
    await masks.click();
    const downloading = page.waitForEvent('download');
    await dialog.getByRole('button', { name: 'Export', exact: true }).click();
    const report = readFileSync(await (await downloading).path(), 'utf8');
    for (const address of addresses) {
        const [name, domain] = address.split('@');
        expect(report).toContain(`${name[0]}•••@${domain}`);
        expect(report, 'the report tells no address').not.toContain(address);
    }
    await page.context().close();
});

test("the import's sheet keeps its columns and its buttons in reach on a short phone", async ({ browser }) => {
    const page = await newPage(browser);
    await page.setViewportSize({ width: 390, height: 664 });
    await page.goto('/admin/forge/posts');
    const actions = page.getByRole('group', { name: 'Page actions' });
    const more = actions.getByRole('button', { name: 'More', exact: true });
    const button = actions.getByRole('button', { name: 'Import', exact: true });
    await expect(button.or(more).first()).toBeVisible();
    // The bar folds what it has no room for into its menu.
    if (await more.isVisible()) {
        await more.click();
        await page.getByRole('menuitem', { name: 'Import', exact: true }).click();
    } else await button.click();
    const dialog = page.getByRole('dialog', { name: 'Import Posts' });
    await choose(page, dialog, 'feed.csv', ['Headline;Original URL', 'Title;https://partner.example/phone']);
    const columns = dialog.getByRole('combobox');
    await expect(columns).toHaveCount(6);
    const buttons = ['Cancel', 'Import'].map((name) => dialog.getByRole('button', { name, exact: true }));
    for (const control of [...(await columns.all()), ...buttons]) {
        // A trial scrolls to the control and checks that nothing covers it, without the click.
        await control.click({ trial: true });
        await expect(control).toBeInViewport({ ratio: 0.9 });
    }
    await page.context().close();
});

test("a sign-up sheet's new reader is asked to confirm", async ({ browser, run }) => {
    const page = await newPage(browser);
    const email = `reader-${run}@example.com`;
    await page.goto('/admin/forge/subscribers');
    await page.getByRole('button', { name: 'Import', exact: true }).click();
    const dialog = page.getByRole('dialog', { name: 'Import Subscribers' });
    await choose(page, dialog, 'sign-ups.csv', ['Email,First name', `${email},Mai`]);
    const confirms = dialog.getByRole('switch', { name: 'Send the confirmation email' });
    await expect(confirms, 'no reader gets an email that nobody asked for').not.toBeChecked();
    await expect(confirms).toHaveAccessibleDescription('Every new address gets a confirmation email');
    await confirms.click();
    await expect(confirms).toBeChecked();
    await audit(page, "the import's dialog with its options");
    await dialog.getByRole('button', { name: 'Import', exact: true }).click();
    await expect(dialog).toBeHidden();

    await expect(await notification(page, 'Import finished')).toContainText('1 row imported.');
    await page.keyboard.press('Escape');
    // The list opens on the readers who confirmed.
    await page.goto(`/admin/forge/subscribers?filter[]=&search=${encodeURIComponent(email)}`);
    const reader = page.getByRole('table', { name: 'Subscribers', exact: true }).getByRole('row', { name: email });
    await expect(reader).toContainText('Pending');
    await page.context().close();
});
