// Actions in forms: an admin regenerates a staff member's API token beside its field, after confirming, and the field
// shows the new token without a reload; Copy puts it on the clipboard, and the save writes it. It creates a staff
// member whose email is unique to the run.
import { expect, logIn, test } from './support';

test("an admin regenerates a staff member's API token in the form", async ({ context, page, run }) => {
    await context.grantPermissions(['clipboard-read', 'clipboard-write']);
    await logIn(page);

    await page.goto('/admin/staff/create');
    await page.getByLabel('Name', { exact: true }).fill(`Token Holder ${run}`);
    await page.getByLabel('Email', { exact: true }).fill(`token-${run}@example.com`);
    await page.getByRole('tab', { name: 'Security' }).click();
    await page.getByRole('textbox', { name: 'Password', exact: true }).fill('a-password');
    await page.getByLabel('Confirm password', { exact: true }).fill('a-password');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/staff\/\d+\/edit/);
    const edit = page.url().split('?')[0];

    await page.getByRole('tab', { name: 'Security' }).click();
    const token = page.getByLabel('API token', { exact: true });
    await expect(token, 'a new staff member has no token yet').toHaveValue('');
    // A full page load would drop this mark.
    await page.evaluate(() => Object.assign(window, { halogenUnloaded: false }));

    await page.getByRole('button', { name: 'Regenerate', exact: true }).click();
    const confirmation = page.getByRole('alertdialog');
    await expect(confirmation.getByText('Regenerate the API token'), 'the action asks first').toBeVisible();
    await confirmation.getByRole('button', { name: 'Regenerate', exact: true }).click();
    await expect(token, 'the field shows the new token').toHaveValue(/^[A-Za-z0-9]{40}$/);
    const regenerated = await token.inputValue();
    expect(await page.evaluate(() => 'halogenUnloaded' in window), 'the page shows it without a reload').toBe(true);
    expect(page.url().split('?')[0], 'the page stays where it was').toBe(edit);

    await page.getByRole('button', { name: 'Copy', exact: true }).click();
    await expect(page.getByText('Copied to the clipboard'), 'the copy says so').toBeVisible();
    expect(await page.evaluate(() => navigator.clipboard.readText()), 'the clipboard holds the token').toBe(
        regenerated,
    );

    const landed = page.waitForResponse(
        (response) => response.request().method() === 'GET' && response.url().split('?')[0] === edit,
    );
    await page.getByRole('button', { name: 'Save changes', exact: true }).click();
    await landed;
    await page.goto(edit);
    await page.getByRole('tab', { name: 'Security' }).click();
    await expect(page.getByLabel('API token', { exact: true }), 'the save writes the token').toHaveValue(regenerated);
});
