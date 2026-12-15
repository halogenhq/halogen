// A login over its limit: five failed attempts in a minute, then the sixth keeps the form with what the user typed,
// and the error on the email field, which takes the focus, names the seconds to wait, as it does for the right
// password. The scenario is the setup project's teardown, which runs after every scenario that loads a saved session,
// so that none logs in from the address while it is over its limit.
import type { Page } from '@playwright/test';

import { expect, test } from './support';

/** Submits the login form with `password`, and waits for the panel's answer. */
async function attempt(page: Page, password: string) {
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password', { exact: true }).fill(password);
    await Promise.all([
        page.waitForResponse(
            (response) => response.request().method() === 'POST' && response.url().endsWith('/admin/login'),
        ),
        page.getByRole('button', { name: 'Log in' }).click(),
    ]);
}

test('the sixth failed login keeps the form and names the wait', async ({ page }) => {
    await page.goto('/admin/login');
    const email = page.getByLabel('Email address');

    // Each failed attempt moves the focus to the email field, which the next attempt waits for: a password typed
    // before the focus moves would land in the email.
    for (let failed = 0; failed < 5; failed++) {
        await attempt(page, 'wrong-password');
        await expect(page.getByText('These credentials do not match our records.')).toBeVisible();
        await expect(email).toBeFocused();
    }

    await attempt(page, 'wrong-password');
    await expect(page, 'the form stays').toHaveURL(/\/admin\/login$/);
    const wait = page.getByText(/^Too many attempts\. Try again in \d+ seconds?\.$/);
    await expect(wait, 'it names the wait').toBeVisible();
    await expect(email, 'with what the user typed').toHaveValue('test@example.com');
    await expect(email, 'and the focus on the field in error').toBeFocused();

    // Even the right password waits.
    await attempt(page, 'password');
    await expect(page, 'the right password stays on the form').toHaveURL(/\/admin\/login$/);
    await expect(wait).toBeVisible();
});
