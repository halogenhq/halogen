//#region test-and-deploy/set-up-tests/browser-tests-4
import AxeBuilder from '@axe-core/playwright';
import { expect, test } from '@playwright/test';

test.beforeEach(async ({ page }) => {
    await page.goto('/admin/login');
    await page.getByLabel('Email address').fill('staff@example.com');
    await page.getByLabel('Password', { exact: true }).fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL('/admin');
    await page.goto('/admin/orders?tab=pending');
});

test('staff can ship an order from the pending queue', async ({ page }) => {
    const row = page.getByRole('row').filter({ hasText: '#10320' });
    await row.getByRole('button', { name: 'Mark as shipped' }).click();
    const notices = page.getByRole('region', { name: 'Notifications' });
    await expect(notices.getByText('Order #10320 shipped.', { exact: true })).toBeVisible();
    await expect(row).toHaveCount(0);
    await page.goto('/admin/orders?tab=shipped&search=10320');
    await expect(row.getByText('Shipped', { exact: true })).toBeVisible();
});

test('the pending queue passes the automated accessibility checks', async ({ page }) => {
    await expect(page.getByRole('table')).toBeVisible();
    const results = await new AxeBuilder({ page })
        .withTags(['wcag2a', 'wcag2aa', 'wcag22aa'])
        .analyze();
    expect(results.violations).toEqual([]);
});
//#endregion test-and-deploy/set-up-tests/browser-tests-4
