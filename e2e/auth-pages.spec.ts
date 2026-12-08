// The panel's auth pages: the "Forgot password?" link, the reset link that the email carries, which works once, the
// prompt that keeps an unverified user out until their link verifies them, the password form below the profile, and
// a new email that waits aside until the link sent to it is opened. axe finds no serious or critical violation on the reset and verification
// pages. The links come from the emails that the `log` mailer writes to the server's stderr, in SERVER_LOG; the server
// runs with `QUEUE_CONNECTION=sync` and `APP_URL` set to its own URL, for which the verification link is signed. It
// adds a staff member whose email is unique to the run.
import { readFileSync } from 'node:fs';

import type { Page } from '@playwright/test';

import { audit, expect, logIn, test, toast } from './support';

const serverLog = process.env.SERVER_LOG!;

/** The links in the server's log that match `pattern`, oldest first. */
function links(pattern: RegExp) {
    const log = readFileSync(serverLog, 'utf8').replace(/\x1b\[[0-9;]*m/g, '');
    return [...log.matchAll(pattern)].map((match) => match[0].replaceAll('&amp;', '&'));
}

/** Waits for a link that matches `pattern` and that wasn't in the log before `count` links. */
async function nextLink(pattern: RegExp, count: number) {
    await expect.poll(() => links(pattern).length, { message: `a new link in ${serverLog}` }).toBeGreaterThan(count);
    return links(pattern).at(-1)!;
}

/** Logs in through the form, without waiting for where it leads. */
async function submitLogin(page: Page, email: string, password: string) {
    await page.goto('/admin/login');
    await page.getByLabel('Email address').fill(email);
    await page.getByLabel('Password', { exact: true }).fill(password);
    await page.getByRole('button', { name: 'Log in' }).click();
}

test("a new staff member's reset, verification and profile", async ({ page, browser, run }) => {
    const email = `auth-${run}@example.com`;
    const name = `Auth Tester ${run}`;
    const resetLinks = new RegExp(
        `https?://[^\\s"'\\\\]+/admin/reset-password/[^\\s"'\\\\]+${encodeURIComponent(email)}`,
        'g',
    );
    const verifyLinks = /https?:\/\/[^\s"'\\]+\/verify-email\/\d+\/[^\s"'\\]+/g;

    // An admin adds the staff member, whose email isn't verified.
    const admin = await browser.newPage();
    await logIn(admin);
    await admin.goto('/admin/staff/create');
    await admin.getByLabel('Name', { exact: true }).fill(name);
    await admin.getByLabel('Email', { exact: true }).fill(email);
    await admin.getByRole('tab', { name: 'Security' }).click();
    await admin.getByRole('textbox', { name: 'Password', exact: true }).fill('first-password');
    await admin.getByLabel('Confirm password', { exact: true }).fill('first-password');
    await admin.getByRole('button', { name: 'Create', exact: true }).click();
    await admin.waitForURL(/\/admin\/staff\/\d+\/edit(\?|$)/);

    // The user forgot their password: the login page links to the request for a reset link.
    await page.goto('/admin/login');
    await page.getByRole('link', { name: 'Forgot password?' }).click();
    await page.waitForURL('/admin/forgot-password');
    await page.getByRole('heading', { name: 'Forgot your password?' }).waitFor();
    await audit(page, 'the reset request');
    const sentLinks = links(resetLinks).length;
    await page.getByLabel('Email address').fill(email);
    await page.getByRole('button', { name: 'Email password reset link' }).click();
    await expect(
        toast(page, "If an account matches, we've emailed it a link to reset its password."),
        'the request shows the same toast whoever asks',
    ).toBeVisible();

    // The link sets a new password, then leads to the login page.
    const reset = await nextLink(resetLinks, sentLinks);
    await page.goto(reset);
    await page.getByRole('heading', { name: 'Reset your password' }).waitFor();
    await expect(page.getByLabel('Email address'), 'the reset page shows whose password it sets').toHaveValue(email);
    await audit(page, 'the reset page');
    await page.getByLabel('New password').fill('second-password');
    await page.getByLabel('Confirm password').fill('second-password');
    await page.getByRole('button', { name: 'Reset password' }).click();
    await page.waitForURL('/admin/login');
    await expect(
        toast(page, 'Your password has been reset. You can log in with it now.'),
        'a reset leads to the login page with a toast',
    ).toBeVisible();

    // The link works once, and offers a new one.
    await page.goto(reset);
    await page.getByRole('heading', { name: 'This link has expired' }).waitFor();
    await expect(page.getByRole('link', { name: 'Request a new link' }), 'a used link offers a new one').toBeVisible();

    // An unverified user gets the prompt instead of the panel, and a new link from it.
    await submitLogin(page, email, 'second-password');
    await page.waitForURL('/admin/verify-email');
    await page.getByRole('heading', { name: 'Verify your email address' }).waitFor();
    await audit(page, 'the verification prompt');
    // Every panel page leads an unverified user to the prompt.
    await page.goto('/admin/posts?page=2');
    await page.waitForURL('/admin/verify-email');
    const sentVerifications = links(verifyLinks).length;
    await page.getByRole('button', { name: 'Resend verification email' }).click();
    await expect(
        toast(page, "We've emailed you a new verification link."),
        'the prompt sends a new link',
    ).toBeVisible();

    // The link verifies the address and brings the user back to the page they asked for.
    await page.goto(await nextLink(verifyLinks, sentVerifications));
    await page.waitForURL('/admin/posts?page=2');

    // The profile leads the user menu, with the password form below it.
    await page.goto('/admin');
    await page.getByRole('button', { name: new RegExp(name) }).click();
    await page.getByRole('menuitem', { name: 'Profile' }).click();
    await page.waitForURL('/admin/profile');
    const passwordForm = page.getByRole('group', { name: 'Update password' });
    await passwordForm.getByLabel('Current password').fill('wrong-password');
    await passwordForm.getByLabel('New password').fill('third-password');
    await passwordForm.getByLabel('Confirm password').fill('third-password');
    await passwordForm.getByRole('button', { name: 'Update password' }).click();
    await passwordForm.getByText('The password is incorrect.').waitFor();
    await expect(passwordForm.getByLabel('New password'), 'a failed update clears the passwords').toHaveValue('');
    await passwordForm.getByLabel('Current password').fill('second-password');
    await passwordForm.getByLabel('New password').fill('third-password');
    await passwordForm.getByLabel('Confirm password').fill('third-password');
    await passwordForm.getByRole('button', { name: 'Update password' }).click();
    await toast(page, 'Password updated.').waitFor();
    await expect(page, 'an update stays on the profile').toHaveURL('/admin/profile');

    // A new email needs the current password, and waits aside for the link that it sends to the new address, whose
    // opening makes the address the user's.
    const account = page.getByRole('group', { name: 'Account' });
    const newEmail = `moved-${email}`;
    const changeLinks = /https?:\/\/[^\s"'\\]+\/admin\/email-change\/verify\?[^\s"'\\]+/g;
    await account.getByLabel('Email', { exact: true }).fill(newEmail);
    await account.getByLabel('Current password').fill('third-password');
    const sentToNew = links(changeLinks).length;
    await page.getByRole('button', { name: 'Save changes' }).click();
    await toast(page, `We've emailed a link to ${newEmail}. Your address changes once you open it.`).waitFor();
    await expect(account.getByLabel('Email', { exact: true }), 'the old address stays').toHaveValue(email);
    await page.goto(await nextLink(changeLinks, sentToNew));
    await toast(page, `Your email address is now ${newEmail}.`).waitFor();
});
