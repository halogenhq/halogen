// E2E for the panel's auth pages: the "Forgot password?" link, the reset link that the email carries,
// which works once, the prompt that keeps an unverified user out until their link verifies them, the
// password form below the profile, and a new email that sends a link at once. axe finds no serious
// or critical violation on the reset and verification pages.
//
// The links come from the emails that the `log` mailer writes. Start the demo on a free port >= 8001
// over a database after `migrate:fresh --seed`, with `QUEUE_CONNECTION=sync`, `APP_URL` set to the
// server's URL (the verification link is signed for it) and its stderr in a file, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     SERVER_LOG=/path/to/server.log node examples/demo/e2e/auth-pages.mjs
//
// See `support.mjs` for the browser and axe. It adds a staff member whose email is unique to the run.
import { readFileSync } from 'node:fs';
import { setTimeout as sleep } from 'node:timers/promises';
import { audit, base, check, checkNoErrors, launch, logIn, run, watch } from './support.mjs';

const serverLog = process.env.SERVER_LOG;
if (!serverLog) throw new Error('Set SERVER_LOG to the file that holds the server’s stderr');

/** The links in the server's log that match `pattern`, oldest first. */
function links(pattern) {
    const log = readFileSync(serverLog, 'utf8').replace(/\x1b\[[0-9;]*m/g, '');
    return [...log.matchAll(pattern)].map((match) => match[0].replaceAll('&amp;', '&'));
}

/** Waits for a link that matches `pattern` and that wasn't in the log before `count` links. */
async function nextLink(pattern, count) {
    for (let tries = 0; tries < 50; tries++) {
        const found = links(pattern);
        if (found.length > count) return found.at(-1);
        await sleep(100);
    }
    throw new Error(`No new link that matches ${pattern} in ${serverLog}`);
}

const browser = await launch();
const errors = [];

async function newPage() {
    const page = await (await browser.newContext()).newPage();
    watch(page, errors);
    return page;
}

/** Logs in through the form, without waiting for where it leads. */
async function submitLogin(page, email, password) {
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').fill(email);
    await page.getByLabel('Password', { exact: true }).fill(password);
    await page.getByRole('button', { name: 'Log in' }).click();
}

const email = `auth-${run}@example.com`;
const name = `Auth Tester ${run}`;
const resetLinks = new RegExp(`https?://[^\\s"'\\\\]+/admin/reset-password/[^\\s"'\\\\]+${encodeURIComponent(email)}`, 'g');
const verifyLinks = /https?:\/\/[^\s"'\\]+\/verify-email\/\d+\/[^\s"'\\]+/g;

try {
    // An admin adds the staff member, whose email isn't verified.
    const admin = await newPage();
    await logIn(admin);
    await admin.goto(`${base}/admin/staff/create`);
    await admin.getByLabel('Name', { exact: true }).fill(name);
    await admin.getByLabel('Email', { exact: true }).fill(email);
    await admin.getByRole('tab', { name: 'Security' }).click();
    await admin.getByLabel('Password', { exact: true }).fill('first-password');
    await admin.getByLabel('Confirm password', { exact: true }).fill('first-password');
    await admin.getByRole('button', { name: 'Create', exact: true }).click();
    await admin.waitForURL(/\/admin\/staff\/\d+\/edit(\?|$)/);

    // The user forgot their password: the login page links to the request for a reset link.
    const page = await newPage();
    await page.goto(`${base}/admin/login`);
    await page.getByRole('link', { name: 'Forgot password?' }).click();
    await page.waitForURL(`${base}/admin/forgot-password`);
    await page.getByRole('heading', { name: 'Forgot your password?' }).waitFor();
    await audit(page, 'the reset request');
    const sentLinks = links(resetLinks).length;
    await page.getByLabel('Email address').fill(email);
    await page.getByRole('button', { name: 'Email password reset link' }).click();
    await page.getByText("If an account matches, we've emailed it a link to reset its password.").waitFor();
    check(true, 'the request shows the same toast whoever asks');

    // The link sets a new password, then leads to the login page.
    const reset = await nextLink(resetLinks, sentLinks);
    await page.goto(reset);
    await page.getByRole('heading', { name: 'Reset your password' }).waitFor();
    check((await page.getByLabel('Email address').inputValue()) === email, 'the reset page shows whose password it sets');
    await audit(page, 'the reset page');
    await page.getByLabel('New password').fill('second-password');
    await page.getByLabel('Confirm password').fill('second-password');
    await page.getByRole('button', { name: 'Reset password' }).click();
    await page.waitForURL(`${base}/admin/login`);
    await page.getByText('Your password has been reset. You can log in with it now.').waitFor();
    check(true, 'a reset leads to the login page with a toast');

    // The link works once.
    await page.goto(reset);
    await page.getByRole('heading', { name: 'This link has expired' }).waitFor();
    await page.getByRole('link', { name: 'Request a new link' }).waitFor();
    check(true, 'a used link offers a new one');

    // An unverified user gets the prompt instead of the panel, and a new link from it.
    await submitLogin(page, email, 'second-password');
    await page.waitForURL(`${base}/admin/verify-email`);
    await page.getByRole('heading', { name: 'Verify your email address' }).waitFor();
    await audit(page, 'the verification prompt');
    await page.goto(`${base}/admin/posts?page=2`);
    await page.waitForURL(`${base}/admin/verify-email`);
    check(true, 'every panel page leads an unverified user to the prompt');
    const sentVerifications = links(verifyLinks).length;
    await page.getByRole('button', { name: 'Resend verification email' }).click();
    await page.getByText("We've emailed you a new verification link.").waitFor();
    check(true, 'the prompt sends a new link');

    // The link verifies the address and brings the user back to the page they asked for.
    await page.goto(await nextLink(verifyLinks, sentVerifications));
    await page.waitForURL(`${base}/admin/posts?page=2`);
    check(true, 'the verification link leads back to the page the user asked for');

    // The profile leads the user menu, with the password form below it.
    await page.goto(`${base}/admin`);
    await page.getByRole('button', { name: new RegExp(name) }).click();
    await page.getByRole('menuitem', { name: 'Profile' }).click();
    await page.waitForURL(`${base}/admin/profile`);
    const passwordForm = page.locator('form', { has: page.getByRole('button', { name: 'Update password' }) });
    await passwordForm.getByLabel('Current password').fill('wrong-password');
    await passwordForm.getByLabel('New password').fill('third-password');
    await passwordForm.getByLabel('Confirm password').fill('third-password');
    await passwordForm.getByRole('button', { name: 'Update password' }).click();
    await passwordForm.getByText('The password is incorrect.').waitFor();
    check((await passwordForm.getByLabel('New password').inputValue()) === '', 'a failed update clears the passwords');
    await passwordForm.getByLabel('Current password').fill('second-password');
    await passwordForm.getByLabel('New password').fill('third-password');
    await passwordForm.getByLabel('Confirm password').fill('third-password');
    await passwordForm.getByRole('button', { name: 'Update password' }).click();
    await page.getByText('Password updated.').waitFor();
    check(page.url() === `${base}/admin/profile`, 'an update stays on the profile');

    // A new email needs the current password, and sends a link to the new address at once.
    const profileForm = page.locator('form', { has: page.getByRole('button', { name: 'Save changes' }) });
    const newEmail = `moved-${email}`;
    await profileForm.getByLabel('Email', { exact: true }).fill(newEmail);
    await profileForm.getByLabel('Current password').fill('third-password');
    const sentToNew = links(verifyLinks).length;
    await profileForm.getByRole('button', { name: 'Save changes' }).click();
    await page.waitForURL(`${base}/admin/verify-email`);
    await page.getByText(newEmail).waitFor();
    await nextLink(verifyLinks, sentToNew);
    check(true, 'a new email waits on the prompt for the link it was sent');

    checkNoErrors(errors);
} finally {
    await browser.close();
}
