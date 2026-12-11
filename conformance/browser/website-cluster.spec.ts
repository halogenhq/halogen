// The Website cluster: one item of the Administration desk leads to the first of its resource and pages, which share
// the path `/admin/forge/website`, the Website breadcrumb and a sub-navigation, whose links move between them without
// leaving the cluster. It changes nothing on the server.
import type { Page } from '@playwright/test';

import { expect, logIn, navigation, test } from './support';

const sidebar = (page: Page) => page.getByRole('complementary', { name: 'Sidebar' });
const pages = (page: Page) => page.getByRole('main').getByRole('navigation', { name: 'Pages' });
const breadcrumbs = (page: Page) => page.getByRole('navigation', { name: 'Breadcrumb' });
const website = (page: Page) => navigation(page).getByRole('link', { name: 'Website', exact: true });

test("the cluster's resource and pages share its path, breadcrumb and sub-navigation", async ({ page }) => {
    await logIn(page);
    await sidebar(page).getByRole('button', { name: 'Administration', exact: true }).click();
    await website(page).click();

    await page.waitForURL('/admin/forge/website/redirects');
    await expect(page.getByRole('table', { name: 'Redirects', exact: true })).toBeVisible();
    await expect(breadcrumbs(page).getByRole('link', { name: 'Website' })).toHaveAttribute('href', /\/admin\/forge\/website$/);
    await expect(pages(page).getByRole('link')).toHaveText(['Redirects', 'Settings', 'Check a link']);
    await expect(pages(page).getByRole('link', { name: 'Redirects' })).toHaveAttribute('aria-current', 'page');
    await expect(website(page), "the cluster's item is the current one on each of its pages").toHaveAttribute(
        'aria-current',
        'page',
    );

    await pages(page).getByRole('link', { name: 'Check a link' }).click();
    await page.waitForURL('/admin/forge/website/check-link');
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Check a link');
    await expect(pages(page).getByRole('link', { name: 'Check a link' })).toHaveAttribute('aria-current', 'page');
    await expect(website(page)).toHaveAttribute('aria-current', 'page');

    await pages(page).getByRole('link', { name: 'Settings' }).click();
    await page.waitForURL('/admin/forge/website/settings');
    await breadcrumbs(page).getByRole('link', { name: 'Website' }).click();
    await page.waitForURL('/admin/forge/website/redirects');
});
