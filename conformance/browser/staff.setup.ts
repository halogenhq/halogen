// The setup project: each seeded staff member logs in once for the run, and the scenarios load the session that it
// saves through `test.use({ storageState: staff(role) })`.
import { rmSync } from 'node:fs';

import { test as setup } from '@playwright/test';

import {
    ADMIN_RECOVERY_CODE,
    CHALLENGE,
    STAFF,
    logInThroughForm,
    serverState,
    sessionFile,
    submitLogin,
    type Role,
} from './support';

// The run's server starts on a fresh seed, so what an earlier run kept for it, its sessions and the codes it spent, no
// longer holds.
setup.beforeAll(({}, testInfo) => rmSync(serverState(testInfo.project.use.baseURL), { recursive: true, force: true }));

// The admin's authenticator app answers the scenarios that log in themselves, so the setup spends the seed's one
// recovery code, which passes without waiting for an unspent period.
setup('admin logs in', async ({ page }) => {
    await submitLogin(page, STAFF.admin);
    await page.waitForURL(CHALLENGE);
    await page.getByRole('button', { name: 'Use a recovery code' }).click();
    await page.getByLabel('Recovery code', { exact: true }).fill(ADMIN_RECOVERY_CODE);
    await page.getByRole('button', { name: 'Verify' }).click();
    await page.waitForURL('/admin/forge');
    await page.context().storageState({ path: sessionFile('admin') });
});

for (const role of ['editor', 'author', 'contributor', 'moderator', 'viewer'] satisfies Role[]) {
    setup(`${role} logs in`, async ({ page }) => {
        await logInThroughForm(page, role);
        await page.context().storageState({ path: sessionFile(role) });
    });
}
