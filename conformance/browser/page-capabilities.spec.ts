// What a page does beyond its form. A viewer reads the Settings page read-only, under the reason its submit policy
// gives, with no submit, and a submit that the browser sends anyway gets the policy's 403.
import { expect, signIn, test } from './support';

test("a viewer reads the settings under the submit policy's reason", async ({ page, errors }) => {
    // The browser reports the submit's 403, which the scenario causes.
    errors.allow(/403/);
    await signIn(page, 'viewer');
    await page.goto('/admin/forge/website/settings');

    await expect(page.getByRole('note'), 'the reason shows above the form').toContainText(
        'Only editors change the settings',
    );
    await expect(page.getByRole('group', { name: 'Site name' }), 'the fields show as text').toBeVisible();
    await expect(page.getByRole('textbox', { name: 'Site name' }), 'and take no input').toHaveCount(0);
    await expect(page.getByRole('button', { name: 'Save changes' }), 'and there is no submit').toHaveCount(0);

    // The form's submit, sent anyway with the session's XSRF token, as the panel's client sends it.
    const status = await page.evaluate(async () => {
        const token = document.cookie
            .split('; ')
            .find((cookie) => cookie.startsWith('XSRF-TOKEN='))
            ?.slice('XSRF-TOKEN='.length);
        const response = await fetch('/admin/forge/website/settings', {
            method: 'PATCH',
            headers: {
                Accept: 'application/json',
                'Content-Type': 'application/json',
                'X-XSRF-TOKEN': decodeURIComponent(token ?? ''),
            },
            body: JSON.stringify({ site_name: 'Nope' }),
        });
        return response.status;
    });
    expect(status, 'the server refuses the submit').toBe(403);
});
