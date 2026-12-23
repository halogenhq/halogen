// The staff list's Top writers lens: a tab of the list's sub-navigation opens it at its own address, with columns of its
// own under a breadcrumb back to the staff. Its search asks that address, and the browser keeps each list's search apart.
// It changes nothing on the server.
import type { Page } from '@playwright/test';

import { columnHeaders, expect, staff, test } from './support';

const STAFF = '/admin/forge/staff';
const LENS = `${STAFF}/lenses/top-writers`;

test.use({ storageState: staff('admin') });

const lists = (page: Page) => page.getByRole('main').getByRole('navigation', { name: 'Pages' });
const searchedLens = (url: URL) => url.pathname === LENS && url.searchParams.get('search') === 'minh';
const breadcrumbs = (page: Page) => page.getByRole('navigation', { name: 'Breadcrumb' });

test("a lens is another list of the resource's records", async ({ page }) => {
    await page.goto(STAFF);
    await expect(lists(page).getByRole('tab')).toHaveText(['Staff', 'Top writers']);
    await lists(page).getByRole('tab', { name: 'Top writers' }).click();

    await page.waitForURL(LENS);
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Top writers');
    await expect(lists(page).getByRole('tab', { name: 'Top writers' })).toHaveAttribute('aria-current', 'page');
    const headers = columnHeaders(page.getByRole('table'));
    await expect(headers.filter({ hasText: 'Posts this quarter' })).toBeVisible();
    await expect(headers.filter({ hasText: 'Email' })).toHaveCount(0);

    const searched = page.waitForRequest(
        (request) => request.url().includes('search=') && !!request.headers()['x-inertia'],
    );
    await page.getByRole('textbox', { name: 'Search', exact: true }).fill('minh');
    expect(new URL((await searched).url()).pathname, "the search asks for the lens's list").toBe(LENS);
    await page.waitForURL(searchedLens);

    await breadcrumbs(page).getByRole('link', { name: 'Staff' }).click();
    await page.waitForURL(STAFF);
    await expect(page.getByRole('textbox', { name: 'Search', exact: true }), "the staff list has none of the lens's search").toHaveValue('');

    await lists(page).getByRole('tab', { name: 'Top writers' }).click();
    await page.waitForURL(searchedLens);
    await expect(page.getByRole('textbox', { name: 'Search', exact: true })).toHaveValue('minh');
});
