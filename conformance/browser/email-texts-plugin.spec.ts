// The Email texts plugin on every renderer. The community team words the email that confirms a reader's address, and sees
// the whole email as they type, at the width of a computer and of a phone. Nothing is saved, since the other suites read
// the default text.
import { audit, expect, SANDBOXED_FRAME, staff, test } from './support';

test.use({ storageState: staff('admin') });

test('the draft of an email as the team types it', async ({ page, errors }) => {
    errors.allow(SANDBOXED_FRAME);
    await page.goto('/admin/forge/confirm-subscription/en/edit');
    const preview = page.locator('email-texts-preview');
    const email = preview.frameLocator('iframe');
    await expect(preview, 'the saved subject with the sample').toContainText('Confirm your subscription to The Forge');
    await expect(email.getByText('Hi Mai,'), 'the email greets the sample reader').toBeVisible();
    await expect(email.getByRole('link', { name: 'Confirm my address' }), 'and has its button').toBeVisible();
    await expect(email.locator('script'), 'and holds no script').toHaveCount(0);

    await page.getByRole('textbox', { name: 'Subject', exact: true }).fill('Welcome, {{ first_name }}');
    await expect(preview, 'the subject follows the input').toContainText('Welcome, Mai');
    await page.getByRole('textbox', { name: 'Body' }).click();
    await page.keyboard.press('ControlOrMeta+End');
    await page.keyboard.type(' See you soon.');
    await expect(email.getByText('See you soon.'), 'and the body follows the editor').toBeVisible();

    const phone = preview.getByRole('button', { name: 'Phone', exact: true });
    const frame = preview.locator('iframe');
    const wide = (await frame.boundingBox())!.width;
    await phone.click();
    await expect(phone).toHaveAttribute('aria-pressed', 'true');
    await expect
        .poll(async () => (await frame.boundingBox())!.width, { message: 'the phone is narrower' })
        .toBeLessThan(wide);
    await audit(page, "an email's text");
});
