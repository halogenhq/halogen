// A login over its limit: the form keeps what the user typed, and the error on the email field, which takes the focus,
// names the seconds to wait, as it does for the right password. The limit counts the address's failures, those of the
// scenarios before this one too, so this one fails until the panel refuses it, and each backend's tests count the
// attempts. The scenario is the setup project's teardown, which runs after every scenario that loads a saved session,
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
        page.getByRole('button', { name: 'Log in', exact: true }).click(),
    ]);
}

test('a login over its limit keeps the form and names the wait', async ({ page }) => {
    await page.goto('/admin/login');
    const email = page.getByLabel('Email address');
    const wait = page.getByText(/^Too many attempts\. Try again in \d+ seconds?\.$/);

    // The limit lets an attempt through every twelve seconds, so a wait about to end is failed again.
    const longWait = page.getByText(/^Too many attempts\. Try again in (?:[6-9]|\d{2,}) seconds\.$/);
    await expect(async () => {
        await attempt(page, 'wrong-password');
        await expect(longWait).toBeVisible({ timeout: 500 });
    }).toPass({ timeout: 60_000 });

    await expect(page, 'the form stays').toHaveURL(/\/admin\/login$/);
    await expect(email, 'with what the user typed').toHaveValue('test@example.com');
    await expect(email, 'and the focus on the field in error').toBeFocused();

    // Even the right password waits.
    await attempt(page, 'password');
    await expect(page, 'the right password stays on the form').toHaveURL(/\/admin\/login$/);
    await expect(wait).toBeVisible();
});
