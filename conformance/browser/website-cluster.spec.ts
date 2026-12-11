// The Website cluster: one item of the Administration desk leads to the publication's Settings, under the path
// `/admin/forge/website`, with the Website breadcrumb and a sub-navigation. It changes nothing on the server.
import type { Page } from '@playwright/test';

import { expect, logIn, navigation, test } from './support';

const sidebar = (page: Page) => page.getByRole('complementary', { name: 'Sidebar' });
const pages = (page: Page) => page.getByRole('main').getByRole('navigation', { name: 'Pages' });
const breadcrumbs = (page: Page) => page.getByRole('navigation', { name: 'Breadcrumb' });
const website = (page: Page) => navigation(page).getByRole('link', { name: 'Website', exact: true });

test("the cluster's page shares its path, breadcrumb and sub-navigation", async ({ page }) => {
    await logIn(page);
    await sidebar(page).getByRole('button', { name: 'Administration', exact: true }).click();
    await website(page).click();

    await page.waitForURL('/admin/forge/website/settings');
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Settings');
    await expect(breadcrumbs(page).getByRole('link', { name: 'Website' })).toHaveAttribute('href', /\/admin\/forge\/website$/);
    await expect(pages(page).getByRole('link')).toHaveText(['Settings']);
    await expect(pages(page).getByRole('link', { name: 'Settings' })).toHaveAttribute('aria-current', 'page');
    await expect(website(page), "the cluster's item is the current one on its page").toHaveAttribute(
        'aria-current',
        'page',
    );

    await breadcrumbs(page).getByRole('link', { name: 'Website' }).click();
    await page.waitForURL('/admin/forge/website/settings');
});
