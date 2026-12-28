// The Permissions plugin's roles, as the seed leaves them. The editor-in-chief opens the viewers' role from Roles at the
// Administration desk, where the activity log, which she took from the board, is unchecked beside the matrix's hint,
// and the rest of the role stays checked. A search by a heading leaves its abilities alone in the matrix. A viewer then finds no Activity at the desk, and the page refuses them. It
// changes nothing on the server.
import type { Page } from '@playwright/test';

import { expect, navigation, openDashboard, signIn, test } from './support';

const sidebar = (page: Page) => page.getByRole('complementary', { name: 'Sidebar' });

const administration = async (page: Page) => {
    await openDashboard(page);
    await sidebar(page).getByRole('button', { name: 'Administration', exact: true }).click();
};

test("the editor-in-chief finds the activity log unchecked in the viewers' role", async ({ page }) => {
    await signIn(page, 'admin');
    await administration(page);
    await navigation(page).getByRole('link', { name: 'Roles', exact: true }).click();
    await page.waitForURL('/admin/forge/roles');

    await page.getByRole('link', { name: 'viewer', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/roles\/\d+\/edit(\?|$)/);
    await expect(page.getByText('What the policies may allow, not what they will', { exact: true })).toBeVisible();
    const forge = page.getByRole('group', { name: 'The Forge', exact: true });
    await expect(forge.getByRole('checkbox', { name: 'View activity', exact: true })).not.toBeChecked();
    await expect(forge.getByRole('checkbox', { name: 'View panel', exact: true })).toBeChecked();
    await expect(forge.getByRole('checkbox', { name: 'Create posts', exact: true })).toBeChecked();

    await page.getByRole('searchbox', { name: 'Search Abilities', exact: true }).fill('venues');
    await expect(page.getByRole('group', { name: 'Venues', exact: true })).toBeVisible();
    await expect(page.getByRole('button', { name: 'Deselect all Venues', exact: true })).toBeVisible();
    await expect(forge).toHaveCount(0);
});

test('a viewer has no Activity at the desk, and the page refuses them', async ({ page, errors }) => {
    // The browser reports the page's 403, which the scenario causes.
    errors.allow(/403/);
    await signIn(page, 'viewer');
    await administration(page);
    await expect(navigation(page).getByRole('link', { name: 'Staff', exact: true })).toBeVisible();
    await expect(navigation(page).getByRole('link', { name: 'Activity', exact: true })).toHaveCount(0);

    const response = await page.goto('/admin/forge/activity');
    expect(response?.status()).toBe(403);
});
