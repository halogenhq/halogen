// Changing a staff member's role asks the admin to confirm it's them: Linh Tran, the seeded admin, changes An Pham's
// role from the Staff list, a dialog over the modal asks for her authenticator app's code since she has one, and the
// change goes through with the role she had chosen. Within the confirmation's time her next change runs at once, which
// puts An Pham back as an author, as the seed has her.
import { appCode, expect, logInThroughForm, records, SECRETS, test, toast } from './support';

test('a role change waits for the admin to confirm it is them, where they are', async ({ browser }) => {
    // A login of its own, with one of her recovery codes: the run's shared session confirmed it's her in the setup.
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

    // Escape closes the question alone, and the modal keeps what she chose.
    const question = page.getByRole('dialog', { name: "Confirm it's you" });
    const code = question.getByLabel('Code', { exact: true });
    await expect(code).toBeFocused();
    await page.keyboard.press('Escape');
    await expect(question).toBeHidden();
    await expect(role).toHaveText('Editor');
    await expect(modal.getByRole('button', { name: 'Change role' })).toBeFocused();
    await expect(row, 'nothing ran').toContainText('Author');

    await modal.getByRole('button', { name: 'Change role' }).click();
    await code.fill(appCode(SECRETS['test@example.com']));
    await toast(page, 'Role changed').waitFor();
    await expect(row).toContainText('Editor');

    // Within the confirmation's time, the next change runs without asking again.
    await row.getByRole('button', { name: 'Open actions' }).click();
    await page.getByRole('menuitem', { name: 'Change role' }).click();
    await role.click();
    await page.getByRole('option', { name: 'Author', exact: true }).click();
    await modal.getByRole('button', { name: 'Change role' }).click();
    await toast(page, 'Role changed').waitFor();
    await expect(page).toHaveURL(/\/admin\/forge\/staff/);
    await expect(row).toContainText('Author');
});
