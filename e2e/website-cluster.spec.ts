// The Website cluster: one item of the Administration desk leads to the first of its pages, which share the path
// `/admin/website`, the Website breadcrumb and a sub-navigation, whose links move between them without leaving the
// cluster. It changes nothing on the server.
import type { Page } from '@playwright/test';

import { expect, logIn, navigation, test } from './support';

const sidebar = (page: Page) => page.getByRole('complementary', { name: 'Sidebar' });
const pages = (page: Page) => page.getByRole('main').getByRole('navigation', { name: 'Pages' });
const breadcrumbs = (page: Page) => page.getByRole('navigation', { name: 'Breadcrumb' });

test("the cluster's pages share its path, breadcrumb and sub-navigation", async ({ page }) => {
    await logIn(page);
    await sidebar(page).getByRole('button', { name: 'Administration', exact: true }).click();
    await navigation(page).getByRole('link', { name: 'Website', exact: true }).click();

    await page.waitForURL('/admin/website/settings');
    await expect(breadcrumbs(page).getByRole('link', { name: 'Website' })).toHaveAttribute('href', /\/admin\/website$/);
    await expect(pages(page).getByRole('link')).toHaveText(['Settings', 'Check a link']);
    await expect(pages(page).getByRole('link', { name: 'Settings' })).toHaveAttribute('aria-current', 'page');
    await expect(
        navigation(page).getByRole('link', { name: 'Website', exact: true }),
        "the cluster's item is the current one on each of its pages",
    ).toHaveAttribute('aria-current', 'page');

    await pages(page).getByRole('link', { name: 'Check a link' }).click();
    await page.waitForURL('/admin/website/check-link');
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Check a link');
    await expect(pages(page).getByRole('link', { name: 'Check a link' })).toHaveAttribute('aria-current', 'page');
    await expect(navigation(page).getByRole('link', { name: 'Website', exact: true })).toHaveAttribute(
        'aria-current',
        'page',
    );

    await breadcrumbs(page).getByRole('link', { name: 'Website' }).click();
    await page.waitForURL('/admin/website/settings');
});
