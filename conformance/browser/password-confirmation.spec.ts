// Changing a staff member's role asks the admin to confirm it's them: Linh Tran, the seeded admin, changes An Pham's
// role from the Staff list, the run leads to the confirm page, which asks for her authenticator app's code since she
// has one, and the list opens the Change role modal on An Pham again once she answers. Within the confirmation's time
// her next change runs at once, which puts An Pham back as an author, as the seed has her.
import { appCode, expect, logInThroughForm, records, SECRETS, test, toast } from './support';

test('a role change waits for the admin to confirm it is them, then resumes', async ({ browser }) => {
    // A login of its own rather than the run's shared session, where another scenario may have confirmed it's her.
    const page = await (await browser.newContext()).newPage();
    const staff = records(page.getByRole('table', { name: 'Staff', exact: true }));
    const row = staff.filter({ hasText: 'An Pham' });
    const modal = page.getByRole('dialog', { name: 'Change their role' });
    const role = modal.getByRole('combobox', { name: 'Role' });
    await logInThroughForm(page, 'admin');
    // The login document may have reached network idle before the dashboard's deferred requests even started.
    // Let the moderation queue arrive before a full navigation can interrupt it while it holds the session.
    const queue = page.getByRole('region', { name: 'Pending comments' });
    await queue.getByRole('cell', { name: 'Pending', exact: true }).first().waitFor();
    await page.goto('/admin/forge/staff?search=An%20Pham');

    await row.getByRole('button', { name: 'Open actions' }).click();
    await page.getByRole('menuitem', { name: 'Change role' }).click();
    await expect(role, 'the modal opens on her current role').toHaveText('Author');
    await role.click();
    await page.getByRole('option', { name: 'Editor', exact: true }).click();
    await modal.getByRole('button', { name: 'Change role' }).click();

    // No recent confirmation: the run changes nothing and leads to the confirm page, which asks for the second factor.
    await page.waitForURL((url) => url.pathname === '/admin/confirm-password');
    await expect(page.getByRole('heading', { name: "Confirm it's you" })).toBeVisible();
    await page.getByLabel('Code', { exact: true }).fill(await appCode(SECRETS['test@example.com']));

    // The confirmation resumes on the list, with the modal open again on An Pham.
    await page.waitForURL((url) => url.pathname === '/admin/forge/staff');
    await expect(role, 'the modal opens again on her role, which the first run left as it was').toHaveText('Author');
    await role.click();
    await page.getByRole('option', { name: 'Editor', exact: true }).click();
    await modal.getByRole('button', { name: 'Change role' }).click();
    await toast(page, 'Role changed.').waitFor();
    await expect(row).toContainText('Editor');

    // Within the confirmation's time, the next change runs without asking again.
    await row.getByRole('button', { name: 'Open actions' }).click();
    await page.getByRole('menuitem', { name: 'Change role' }).click();
    await role.click();
    await page.getByRole('option', { name: 'Author', exact: true }).click();
    await modal.getByRole('button', { name: 'Change role' }).click();
    await toast(page, 'Role changed.').waitFor();
    await expect(page).toHaveURL(/\/admin\/forge\/staff/);
    await expect(row).toContainText('Author');
});
