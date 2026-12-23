// The password inputs of the Staff form's Security tab, a password typed twice: a server error keeps what the user
// typed, a save that lands back on the edit page empties both, and a later save of another field sends blank
// passwords, which keep the staff member's. It invites a staff member whose email is unique to the run, whose
// create page asks for no password.
import type { Page } from '@playwright/test';

import { expect, signIn, test } from './support';

const password = (page: Page) => page.getByRole('textbox', { name: 'Password', exact: true });
const confirmation = (page: Page) => page.getByLabel('Confirm password', { exact: true });

/** Fills the password and its confirmation on the Security tab. */
async function type(page: Page, value: string) {
    await page.getByRole('tab', { name: 'Security' }).click();
    await password(page).fill(value);
    await confirmation(page).fill(value);
}

/** Saves the edit form, waits for the edit page it lands back on, and returns the JSON it sent. */
async function save(page: Page) {
    const edit = page.url().split('?')[0];
    const request = page.waitForRequest((request) => request.method() === 'PATCH');
    const landed = page.waitForResponse(
        (response) => response.request().method() === 'GET' && response.url().split('?')[0] === edit,
    );
    await page.getByRole('button', { name: 'Save changes', exact: true }).click();
    await landed;
    return JSON.parse((await request).postData() ?? '{}');
}

test("the staff form's password and its confirmation", async ({ page, browser, run }) => {
    await signIn(page, 'admin');

    await page.goto('/admin/forge/staff/create');
    await page.getByLabel('Name', { exact: true }).fill(`Password Tester ${run}`);
    await page.getByLabel('Email', { exact: true }).fill(`password-${run}@example.com`);
    await expect(password(page), 'nobody types an invited colleague\'s password').toHaveCount(0);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/staff\/\d+\/edit(\?|$)/);
    await page.getByRole('tab', { name: 'Security' }).click();
    await expect(password(page), 'the edit page starts with an empty password').toHaveValue('');
    await expect(confirmation(page), 'and an empty confirmation').toHaveValue('');

    // A server error keeps the password the user typed.
    await type(page, 'short');
    await password(page).evaluate((input) => input.removeAttribute('minlength'));
    await save(page);
    await expect(password(page), 'the server marks the password invalid').toHaveAttribute('aria-invalid', 'true');
    await expect(password(page), 'a server error keeps the typed password').toHaveValue('short');
    await expect(confirmation(page), 'and its confirmation').toHaveValue('short');

    // A save empties the passwords, which the saved record never carries.
    await type(page, 'second-password');
    const saved = await save(page);
    expect(saved, 'the save sends the new password and its confirmation').toMatchObject({
        password: 'second-password',
        password_confirmation: 'second-password',
    });
    await expect(password(page), 'the save then empties the password').toHaveValue('');
    await expect(confirmation(page), 'and its confirmation').toHaveValue('');

    // A later save of another field sends blank passwords, which keep the staff member's.
    await page.getByRole('tab', { name: 'Profile' }).click();
    await page.getByLabel('Name', { exact: true }).fill(`Password Tester Renamed ${run}`);
    const renamed = await save(page);
    expect(renamed.password, 'a save of another field sends a blank password').toBe('');

    // The second password is the one that logs in, and the new staff member verifies their email next.
    const staff = await browser.newPage();
    await staff.goto('/admin/login');
    await staff.getByLabel('Email address').fill(`password-${run}@example.com`);
    await staff.getByLabel('Password', { exact: true }).fill('second-password');
    await staff.getByRole('button', { name: 'Log in', exact: true }).click();
    await staff.waitForURL('/admin/verify-email');
});
