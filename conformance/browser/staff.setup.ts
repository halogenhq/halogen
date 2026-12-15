// The setup project: each seeded staff member logs in once for the run, and the scenarios load the session that it
// saves through `test.use({ storageState: staff(role) })`.
import { test as setup } from '@playwright/test';

import { ADMIN_RECOVERY_CODE, CHALLENGE, STAFF, logInThroughForm, staff, submitLogin, type Role } from './support';

// The admin's authenticator app answers the scenarios that log in themselves, so the setup spends the seed's one
// recovery code, which passes without waiting for an unspent period.
setup('admin logs in', async ({ page }) => {
    await submitLogin(page, STAFF.admin);
    await page.waitForURL(CHALLENGE);
    await page.getByRole('button', { name: 'Use a recovery code' }).click();
    await page.getByLabel('Recovery code', { exact: true }).fill(ADMIN_RECOVERY_CODE);
    await page.getByRole('button', { name: 'Verify' }).click();
    await page.waitForURL('/admin/forge');
    await page.context().storageState({ path: staff('admin') });
});

for (const role of ['editor', 'author', 'contributor', 'moderator', 'viewer'] satisfies Role[]) {
    setup(`${role} logs in`, async ({ page }) => {
        await logInThroughForm(page, role);
        await page.context().storageState({ path: staff(role) });
    });
}
