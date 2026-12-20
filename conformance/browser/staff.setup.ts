// The setup project: each seeded staff member logs in once for the run, and the scenarios load the session that it
// saves through `test.use({ storageState: staff(role) })`. The admin and the editor then make the run's recovery codes
// on their profile, which their other logins and confirmations take in place of their app's codes, so their saved
// sessions have confirmed it's them.
import { rmSync } from 'node:fs';

import { test as setup } from '@playwright/test';

import {
    ADMIN_RECOVERY_CODE,
    CHALLENGE,
    STAFF,
    dashboardReady,
    logInThroughForm,
    passChallenge,
    replaceRecoveryCodes,
    serverState,
    sessionFile,
    submitLogin,
    type Role,
} from './support';

// The run's server starts on a fresh seed, so what an earlier run kept for it, its sessions and its codes, no longer
// holds.
setup.beforeAll(({}, testInfo) => rmSync(serverState(testInfo.project.use.baseURL), { recursive: true, force: true }));

// The admin logs in with the seed's one recovery code, and confirms it's her with her app's code for the new set.
setup('admin logs in', async ({ page }) => {
    await submitLogin(page, STAFF.admin);
    await page.waitForURL(CHALLENGE);
    await page.getByRole('button', { name: 'Use a recovery code' }).click();
    await page.getByLabel('Recovery code', { exact: true }).fill(ADMIN_RECOVERY_CODE);
    await page.getByRole('button', { name: 'Verify' }).click();
    await page.waitForURL('/admin/forge');
    await dashboardReady(page);
    await replaceRecoveryCodes(page, 'admin');
    await page.context().storageState({ path: sessionFile('admin') });
});

// The editor has no recovery code until his first set, so his app's code logs him in and confirms it's him.
setup('editor logs in', async ({ page }) => {
    await submitLogin(page, STAFF.editor);
    await passChallenge(page, STAFF.editor);
    await page.waitForURL('/admin/forge');
    await dashboardReady(page);
    await replaceRecoveryCodes(page, 'editor');
    await page.context().storageState({ path: sessionFile('editor') });
});

for (const role of ['author', 'contributor', 'moderator', 'viewer'] satisfies Role[]) {
    setup(`${role} logs in`, async ({ page }) => {
        await logInThroughForm(page, role);
        await page.context().storageState({ path: sessionFile(role) });
    });
}
