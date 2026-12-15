// What a page does beyond its form. A viewer reads the Settings page read-only, under the reason its submit policy
// gives, with no submit, and a submit that the browser sends anyway gets the policy's 403. A host page whose asset module
// fails to load is the panel's error page inside the layout, which names the page and the module, and the sidebar stays
// mounted across the visit, so the rest of the panel works.
import { expect, openDashboard, signIn, test } from './support';

declare global {
    interface Window {
        e2eDocument?: string;
    }
}

test("a viewer reads the settings under the submit policy's reason", async ({ page, errors }) => {
    // The browser reports the submit's 403, which the scenario causes.
    errors.allow(/403/);
    await signIn(page, 'viewer');
    await page.goto('/admin/forge/website/settings');

    await expect(page.getByRole('note'), 'the reason shows above the form').toContainText(
        'Only editors change the settings.',
    );
    await expect(page.getByRole('textbox', { name: 'Site name' }), 'the fields are read-only').not.toBeEditable();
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

test("a host page whose module is missing is the panel's error page", { tag: '@react' }, async ({ page, errors }) => {
    errors.allow(/asset module failed to load|Failed to load resource|dynamically imported module|ERR_FAILED/);
    await page.route('**/build/halogen-extensions/extensions.js*', (route) => route.abort());
    await signIn(page, 'admin');
    await openDashboard(page);

    const sidebar = page.getByRole('complementary', { name: 'Sidebar' });
    await sidebar.evaluate((element) => {
        element.dataset.e2eMark = 'kept';
        window.e2eDocument = 'kept';
    });
    await sidebar.getByRole('link', { name: 'Calendar' }).click();
    await page.waitForURL('/admin/forge/calendar');

    await expect(
        page.getByRole('heading', { name: 'Not found', level: 1 }),
        'the error page, in the layout',
    ).toBeVisible();
    await expect(
        page.getByText(/^Calendar can't show, since the asset module \/build\/halogen-extensions\/extensions\.js/),
        'which names the page and the module',
    ).toBeVisible();
    await expect(page.getByRole('link', { name: 'Go to Dashboard' })).toBeVisible();
    expect(await page.evaluate(() => window.e2eDocument), 'with no document swap').toBe('kept');
    await expect(sidebar, 'and the sidebar left mounted').toHaveAttribute('data-e2e-mark', 'kept');
});
