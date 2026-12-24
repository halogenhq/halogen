// The login page before its bundle runs: the server draws a plain form that posts the login, the password and "Remember
// me" with the CSRF field, so a browser that never runs the bundle still logs in. A refused login comes back to the
// same form with its error and the address as typed. The author logs in, since the admin's and the editor's second
// factor needs the bundle.
import { expect, test } from './support';

test('the login page logs in with JavaScript blocked', async ({ browser }) => {
    const still = await browser.newContext({ javaScriptEnabled: false });
    const page = await still.newPage();
    await page.goto('/admin/login');
    const email = page.getByLabel('Email address');
    await expect(email, 'the plain form takes the focus').toBeFocused();

    await email.fill('author@example.com');
    await page.getByLabel('Password', { exact: true }).fill('wrong-password');
    await page.getByRole('button', { name: 'Log in', exact: true }).click();
    await expect(page, 'a refused login comes back to the form').toHaveURL(/\/admin\/login$/);
    await expect(page.getByText('Your login details are wrong. Check them and try again.')).toBeVisible();
    await expect(email, 'with the address as typed').toHaveValue('author@example.com');
    await expect(email, 'which names its error').toHaveAttribute('aria-invalid', 'true');

    await page.getByLabel('Password', { exact: true }).fill('password');
    await page.getByLabel('Remember me').check();
    await page.getByRole('button', { name: 'Log in', exact: true }).click();
    await page.waitForURL('/admin/forge');
    await expect(page.locator('[data-halogen-shell="app"]'), 'the dashboard paints its shell').toBeVisible();
    await still.close();
});

test('the bundle takes over what the plain form holds', async ({ page, renderer }) => {
    let release!: () => void;
    const released = new Promise<void>((resolve) => (release = resolve));
    await page.route(new RegExp(`/vendor/halogen-${renderer}/app\\.js`), async (route) => {
        await released;
        await route.continue();
    });
    await page.goto('/admin/login', { waitUntil: 'commit' });
    await page.getByLabel('Email address').fill('author@example.com');
    await page.getByLabel('Password', { exact: true }).fill('password');
    await page.getByLabel('Password', { exact: true }).focus();

    release();
    // The plain form has no "Forgot password?" link: once it shows, the renderer's form has taken the page.
    await expect(page.getByRole('link', { name: 'Forgot password?' })).toBeVisible();
    await expect(page.getByLabel('Email address'), 'the plain form gives way').toHaveCount(1);
    await expect(page.getByLabel('Email address'), 'what was typed stays').toHaveValue('author@example.com');
    await expect(page.getByLabel('Password', { exact: true }), 'with the focus where it was').toBeFocused();
    await page.getByRole('button', { name: 'Log in', exact: true }).click();
    await page.waitForURL('/admin/forge');
});
