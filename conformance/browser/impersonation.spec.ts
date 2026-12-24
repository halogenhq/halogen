// An admin's "Impersonate" on the Staff list: Linh Tran, the seeded admin, acts as An Pham, the seeded author, sees the
// panel as she does under a banner that says so, and "Return to your account" brings back the admin's own session. An
// admin's own row offers no impersonation. The admin logs in to a session of the scenario's own, which impersonating
// changes, rather than the one that the other scenarios load.
import { expect, logInThroughForm, records, test } from './support';

test('an admin sees the panel as a writer, then stops', async ({ page, errors }) => {
    // The run leads to the impersonation's signed link as an Inertia location visit, whose 409 the browser reports.
    errors.allow(/status of 409/);
    // Stopping ends the session under a page that may still be asking for its channels.
    errors.allow(/status of 401/);
    const staff = records(page.getByRole('table', { name: 'Staff', exact: true }));
    await logInThroughForm(page, 'admin');
    await page.goto('/admin/forge/staff?search=An%20Pham');

    await staff.filter({ hasText: 'An Pham' }).getByRole('button', { name: 'Open actions' }).click();
    await page.getByRole('menuitem', { name: 'Impersonate' }).click();
    await page.waitForURL('/admin/forge');
    const banner = page.getByRole('alert').filter({ hasText: "Acting as An Pham" });
    await expect(banner).toBeVisible();

    // The banner stays across visits, until the admin stops.
    await page.goto('/admin/forge/posts');
    await expect(banner).toBeVisible();
    await banner.getByRole('button', { name: 'Return to your account' }).click();
    await page.waitForURL('/admin/forge');
    await expect(banner).toHaveCount(0);
    await page.goto('/admin/forge/staff?search=Linh%20Tran');
    await staff.filter({ hasText: 'Linh Tran' }).getByRole('button', { name: 'Open actions' }).click();
    await expect(page.getByRole('menuitem', { name: 'Impersonate' })).toHaveCount(0);
});
