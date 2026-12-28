// The toasts of one response: a reader whom the community team adds shows the create's toast and, beside it, the toast
// of the subscribers' `after_create` hook, which mailed the reader the link that confirms their address, with its
// Markdown body rendered, tinted in its color. The server runs with `QUEUE_CONNECTION=sync`, so the mail goes out with
// the create. It adds a reader whose email is unique to the run.
import { expect, staff, test, toast } from './support';

test.use({ storageState: staff('admin') });

test("a create shows its own toast and its hook's together", async ({ page, run }) => {
    const email = `toasts-${run}@example.com`;
    await page.goto('/admin/forge/subscribers/create');
    await page.getByLabel('Email', { exact: true }).fill(email);
    await page.getByLabel('First name').fill('Toast');
    await expect(page.getByLabel('Send confirmation email'), 'the team mails a pending reader').toBeChecked();
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL('/admin/forge/subscribers');

    await expect(toast(page, 'Subscriber created'), "the create's toast shows").toBeVisible();
    const sent = toast(page, 'Confirmation email sent');
    await expect(sent, "the hook's toast shows beside it").toBeVisible();
    // UI SDK 0.1.0-beta.26 can wait for a height transition for ever, in microtasks that let the page do nothing else.
    await expect(sent, "a toast's height changes at once").not.toHaveCSS('transition-property', /height|all/);
    // The bold address is an element of its own, which the Markdown's `**` became.
    await expect(sent.getByText(email, { exact: true }), 'its Markdown body renders').toBeVisible();
});
