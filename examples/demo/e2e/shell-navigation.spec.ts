// The sidebar and the error page: the toggle and the current page for assistive technology, a collapsed sidebar and a
// folded group that survive a reload, the groups that become menus when the sidebar is collapsed, and a viewer's 403
// inside the panel's layout, with axe gating the `region` rule. It changes nothing on the server.
import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';

import { audit, expect, logIn, test } from './support';

const sidebar = (page: Page) => page.locator('[data-slot="sidebar"]');
const toggle = (page: Page) => page.locator('header').getByRole('button', { name: 'Toggle Sidebar' });
const group = (page: Page, name: string) => sidebar(page).getByRole('button', { name, exact: true });

test('the collapsed sidebar and a folded group survive a reload', async ({ page }) => {
    await logIn(page);
    await expect(sidebar(page).getByRole('navigation', { name: 'Navigation' })).toBeVisible();
    await expect(sidebar(page).getByRole('link', { name: 'Dashboard' }), 'the current page is marked').toHaveAttribute(
        'aria-current',
        'page',
    );
    await expect(toggle(page)).toHaveAttribute('aria-expanded', 'true');
    await expect(toggle(page)).toHaveAttribute('aria-controls', 'halogen-sidebar');

    // Administration starts folded; the staff member opens it and folds Audience.
    await expect(group(page, 'Administration')).toHaveAttribute('aria-expanded', 'false');
    await group(page, 'Administration').click();
    await expect(sidebar(page).getByRole('link', { name: 'Staff', exact: true })).toBeVisible();
    await group(page, 'Audience').click();
    await expect(group(page, 'Audience')).toHaveAttribute('aria-expanded', 'false');

    await toggle(page).click();
    await expect(toggle(page)).toHaveAttribute('aria-expanded', 'false');
    await page.reload();
    await expect(toggle(page), 'the sidebar comes back collapsed').toHaveAttribute('aria-expanded', 'false');
    await expect(sidebar(page)).toHaveAttribute('data-state', 'collapsed');

    // Collapsed to its icons, a group with an icon is one menu of its items.
    await group(page, 'Newsroom').click();
    await expect(page.getByRole('menuitem', { name: 'Posts', exact: true })).toBeVisible();
    await page.keyboard.press('Escape');

    await toggle(page).click();
    await expect(group(page, 'Administration'), 'the opened group stays open').toHaveAttribute('aria-expanded', 'true');
    await expect(group(page, 'Audience'), 'the folded group stays folded').toHaveAttribute('aria-expanded', 'false');
    await page.reload();
    await expect(sidebar(page)).toHaveAttribute('data-state', 'expanded');
    await expect(group(page, 'Audience')).toHaveAttribute('aria-expanded', 'false');
});

test("a viewer's 403 renders inside the panel's layout", async ({ browser, errors }) => {
    const context = await browser.newContext();
    const page = await context.newPage();
    await logIn(page, 'viewer@example.com');
    await page.goto('/admin/posts');
    const view = await page.locator('tbody a[href*="/admin/posts/"]').first().getAttribute('href');
    errors.allow(/403/);

    const response = await page.goto(`${new URL(view!, page.url()).pathname}/edit`);
    expect(response?.status()).toBe(403);
    await expect(page.getByRole('heading', { level: 1, name: 'Forbidden' })).toBeVisible();
    await expect(sidebar(page).getByRole('navigation', { name: 'Navigation' })).toBeVisible();
    await expect(page.getByRole('navigation', { name: 'Breadcrumb' }).getByRole('link', { name: 'Posts' })).toBeVisible();
    await expect(page.getByRole('link', { name: 'Go to dashboard' })).toBeVisible();

    await audit(page, "a viewer's 403");
    const { violations } = await new AxeBuilder({ page }).withRules(['region']).analyze();
    expect(
        violations.flatMap((violation) => violation.nodes.map((node) => node.target.join(' '))),
        'every part of the page is in a landmark',
    ).toEqual([]);
    await context.close();
});
