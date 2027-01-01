// The Website cluster: one item of the Administration desk leads to the publication's Settings, under the path
// `/admin/forge/website`, with the Website breadcrumb and a sub-navigation whose tabs, each a link, hold the Redirects
// plugin's redirects and missing pages too; the open page's tab is the current page. It changes nothing on the server.
import type { Page } from '@playwright/test';

import { expect, navigation, openDashboard, staff, test } from './support';

test.use({ storageState: staff('admin') });

const sidebar = (page: Page) => page.getByRole('complementary', { name: 'Sidebar' });
const pages = (page: Page) => page.getByRole('main').getByRole('navigation', { name: 'Pages' });
const breadcrumbs = (page: Page) => page.getByRole('navigation', { name: 'Breadcrumb' });
const website = (page: Page) => navigation(page).getByRole('link', { name: 'Website', exact: true });

test("the cluster's page shares its path, breadcrumb and sub-navigation", async ({ page }) => {
    await openDashboard(page);
    await sidebar(page).getByRole('button', { name: 'Administration', exact: true }).click();
    await website(page).click();

    await page.waitForURL('/admin/forge/website/settings');
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Settings');
    await expect(breadcrumbs(page).getByRole('link', { name: 'Website' })).toHaveAttribute('href', /\/admin\/forge\/website$/);
    await expect(pages(page).getByRole('tab')).toHaveText(['Settings', 'Redirects', 'Missing pages']);
    await expect(pages(page).getByRole('tab', { name: 'Settings' })).toHaveAttribute('aria-current', 'page');
    await expect(pages(page).getByRole('tab', { name: 'Settings' })).toHaveAttribute('aria-selected', 'true');
    await expect(website(page), "the cluster's item is the current one on its page").toHaveAttribute(
        'aria-current',
        'page',
    );

    await breadcrumbs(page).getByRole('link', { name: 'Website' }).click();
    await page.waitForURL('/admin/forge/website/settings');

    // The plugin's redirects, which the panel files in the cluster, keep the cluster's sub-navigation.
    await pages(page).getByRole('tab', { name: 'Redirects' }).click();
    await page.waitForURL('/admin/forge/website/redirects');
    await expect(pages(page).getByRole('tab', { name: 'Redirects' })).toHaveAttribute('aria-current', 'page');
    await expect(website(page)).toHaveAttribute('aria-current', 'page');
});
