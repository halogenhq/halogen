// The staff's second factor: a new editor, whom the panel requires one of, sets up their authenticator app before
// anything else, from its QR code or its setup key, and keeps the recovery codes that it shows once. Their next login
// asks for a code, and the one after takes a recovery code instead. The admin adds a passkey on their profile, with
// the browser's virtual authenticator, answers the login's second step with it, then signs in with it from the login
// field's autofill alone, and removes it, and confirms it's them before each change. axe finds no violation on the
// set-up, challenge and confirm pages.
// The verification link comes from the emails that the `log` mailer writes to SERVER_LOG, as in auth-pages.spec.ts.
// It adds a staff member whose email is unique to the run.
import { readFileSync } from 'node:fs';

import type { Page } from '@playwright/test';

import {
    appCode,
    audit,
    CHALLENGE,
    enterRecoveryCode,
    expect,
    logInThroughForm,
    signIn,
    submitLogin,
    test,
    toast,
} from './support';

const SET_UP = '/admin/multi-factor-authentication/set-up';

/** The newest link in the server's log that matches `pattern`, once one is there. */
async function lastLink(pattern: RegExp) {
    const links = () =>
        [...readFileSync(process.env.SERVER_LOG!, 'utf8').replace(/\x1b\[[0-9;]*m/g, '').matchAll(pattern)].map(
            (match) => match[0].replaceAll('&amp;', '&'),
        );
    await expect.poll(() => links().length, { message: 'a link in the server log' }).toBeGreaterThan(0);
    return links().at(-1)!;
}

/** Logs `name` out through the user menu. */
async function logOut(page: Page, name: string) {
    await page.getByRole('button', { name }).click();
    await page.getByRole('menuitem', { name: 'Log out' }).click();
    await page.waitForURL('/admin/login');
}

/**
 * Confirms it's the admin, whom a change of a factor sent to the confirm page, with one of her recovery codes, and
 * returns on her profile, where the page leads back.
 */
async function confirmAsAdmin(page: Page) {
    await page.waitForURL('/admin/confirm-password');
    await page.getByRole('heading', { name: "Confirm it's you" }).waitFor();
    await audit(page, 'the confirm page');
    await enterRecoveryCode(page, 'admin');
    await page.waitForURL('/admin/forge/profile');
}

test("a new editor sets their authenticator app up, then logs in with a code and a recovery code", async ({
    page,
    browser,
    run,
}) => {
    const email = `mfa-${run}@example.com`;
    const name = `Second Factor ${run}`;

    // An admin invites an editor, who has no second factor yet, then gives them a password to log in with.
    const admin = await browser.newPage();
    await signIn(admin, 'admin');
    await admin.goto('/admin/forge/staff/create');
    await admin.getByLabel('Name', { exact: true }).fill(name);
    await admin.getByLabel('Email', { exact: true }).fill(email);
    await admin.getByRole('combobox', { name: 'Role', exact: true }).click();
    await admin.getByRole('option', { name: 'Editor', exact: true }).click();
    await admin.getByRole('button', { name: 'Create', exact: true }).click();
    await admin.waitForURL(/\/admin\/forge\/staff\/\d+\/edit(\?|$)/);
    await admin.getByRole('tab', { name: 'Security' }).click();
    await admin.getByRole('textbox', { name: 'Password', exact: true }).fill('a-long-password');
    await admin.getByLabel('Confirm password', { exact: true }).fill('a-long-password');
    await admin.getByRole('button', { name: 'Save changes', exact: true }).click();
    // The save lands back on the edit page it left, so its toast, rather than the URL, says the password is stored.
    await toast(admin, 'Staff member saved').first().waitFor();
    await admin.getByRole('tab', { name: 'Security' }).click();
    await expect(admin.getByText('Not set up'), 'a colleague reads that they have none').toBeVisible();
    await admin.close();

    // They verify their email with the link that the prompt sends, since an invitation sends none, then the panel sends
    // them to set a second factor up before anything else.
    await submitLogin(page, email, 'a-long-password');
    await page.waitForURL('/admin/verify-email');
    await page.getByRole('button', { name: 'Resend verification email' }).click();
    await toast(page, "We've emailed you a new verification link.").waitFor();
    await page.goto(await lastLink(/https?:\/\/[^\s"'\\]+\/(?:verify-email|email\/verify)\/\d+\/[^\s"'<\\]+/g));
    await page.waitForURL(SET_UP);
    await page.goto('/admin/forge/posts');
    await page.waitForURL(SET_UP);
    await page.getByRole('heading', { name: 'Set up multi-factor authentication' }).waitFor();
    await audit(page, 'the set-up page');

    // The app reads the QR code, or the setup key typed into it, and its code turns it on.
    const app = page.getByRole('group', { name: 'Multi-factor authentication' });
    await app.getByRole('button', { name: 'Set up', exact: true }).click();
    const dialog = page.getByRole('dialog', { name: 'Authenticator app' });
    await expect(dialog.getByRole('img', { name: 'QR code of the setup key' })).toBeVisible();
    const secret = await dialog.getByLabel('Setup key', { exact: true }).inputValue();
    expect(secret, 'a base32 setup key').toMatch(/^[A-Z2-7]{32}$/);
    await dialog.getByLabel('Code', { exact: true }).fill(appCode(secret));

    // The recovery codes show once, until they say they saved them.
    const codes = page.getByRole('dialog', { name: 'Recovery codes' });
    await codes.waitFor();
    const recoveryCodes = await codes.getByRole('listitem').allTextContents();
    expect(recoveryCodes).toHaveLength(8);
    await audit(page, 'the recovery codes');
    await codes.getByRole('button', { name: "I've saved them" }).click();
    await expect(codes).toBeHidden();
    await page.getByRole('link', { name: 'Continue' }).click();
    await page.waitForURL('/admin/forge/posts');

    // The next login asks for a code from the app.
    await logOut(page, name);
    await submitLogin(page, email, 'a-long-password');
    await page.waitForURL(CHALLENGE);
    await page.getByRole('heading', { name: "Confirm it's you" }).waitFor();
    await audit(page, 'the challenge');
    await page.getByLabel('Code', { exact: true }).fill(appCode(secret));
    await page.waitForURL('/admin/forge');

    // The one after takes a recovery code instead, which then no longer passes.
    await logOut(page, name);
    await submitLogin(page, email, 'a-long-password');
    await page.waitForURL(CHALLENGE);
    await page.getByRole('button', { name: 'Use a recovery code' }).click();
    await page.getByLabel('Recovery code', { exact: true }).fill(recoveryCodes[0]);
    await page.getByRole('button', { name: 'Verify' }).click();
    await page.waitForURL('/admin/forge');
    await logOut(page, name);
    await submitLogin(page, email, 'a-long-password');
    await page.getByRole('button', { name: 'Use a recovery code' }).click();
    await page.getByLabel('Recovery code', { exact: true }).fill(recoveryCodes[0]);
    await page.getByRole('button', { name: 'Verify' }).click();
    // A code that matches none is checked against each of the seven hashed codes left, which the run's debug build
    // takes seconds to do.
    await expect(page.getByText('This recovery code is invalid or has been used.')).toBeVisible({ timeout: 20_000 });
});

test('the admin adds a passkey on their profile, logs in with it, and removes it', async ({
    page,
    browserName,
    errors,
}) => {
    test.skip(browserName !== 'chromium', "the virtual authenticator is Chromium's");
    // Adding a passkey asks the admin to confirm it's them first, and what a page still loads as she logs out is refused.
    errors.allow(/status of (423|401)/);
    await logInThroughForm(page, 'admin');

    // The laptop's fingerprint reader, as the browser's virtual authenticator.
    const devtools = await page.context().newCDPSession(page);
    await devtools.send('WebAuthn.enable');
    const reader = () =>
        devtools.send('WebAuthn.addVirtualAuthenticator', {
            options: {
                protocol: 'ctap2',
                transport: 'internal',
                hasResidentKey: true,
                hasUserVerification: true,
                isUserVerified: true,
            },
        });
    let { authenticatorId } = await reader();

    await page.goto('/admin/forge/profile');
    const section = page.getByRole('group', { name: 'Multi-factor authentication' });
    await section.getByRole('button', { name: 'Add a passkey' }).click();
    await confirmAsAdmin(page);
    await section.getByRole('button', { name: 'Add a passkey' }).click();
    const dialog = page.getByRole('dialog', { name: 'Add a passkey' });
    await dialog.getByLabel('Name', { exact: true }).fill('Newsroom laptop');
    await dialog.getByRole('button', { name: 'Add a passkey' }).click();
    await expect(toast(page, 'Passkey added.')).toBeVisible();
    await expect(section.getByText('Newsroom laptop')).toBeVisible();

    // The virtual reader answers the login field's autofill as the page opens, without the pick that a person makes, so
    // the laptop is away while she logs in with her password, and comes back with the passkey that it keeps.
    const { credentials } = await devtools.send('WebAuthn.getCredentials', { authenticatorId });
    await devtools.send('WebAuthn.removeVirtualAuthenticator', { authenticatorId });

    // The next login asks for the app's code first, and the passkey answers instead.
    await logOut(page, 'Linh Tran');
    await submitLogin(page, 'test@example.com', 'password');
    await page.waitForURL(CHALLENGE);
    ({ authenticatorId } = await reader());
    await devtools.send('WebAuthn.addCredential', { authenticatorId, credential: credentials[0] });
    await page
        .getByRole('navigation', { name: 'Other ways to confirm' })
        .getByRole('link', { name: 'Passkey' })
        .click();
    await page.getByRole('button', { name: 'Use passkey' }).click();
    await page.waitForURL('/admin/forge');

    // The login field's autofill signs her in with the passkey alone, with neither her password nor a second step.
    await logOut(page, 'Linh Tran');
    await page.waitForURL('/admin/forge');

    // The seed's admin keeps only their app, as every other scenario expects.
    await page.goto('/admin/forge/profile');
    const remove = async () => {
        await section.getByRole('button', { name: 'Remove' }).click();
        await page.getByRole('alertdialog').getByRole('button', { name: 'Remove' }).click();
    };
    await remove();
    await confirmAsAdmin(page);
    await remove();
    await expect(toast(page, 'Passkey removed.')).toBeVisible();
    await expect(section.getByText('Newsroom laptop')).toBeHidden();
});
