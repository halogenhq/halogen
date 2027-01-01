// The frozen CSS hooks of the login card and of an edit form's field, valid until a save fails, on The Forge; Vitest
// holds the shell's and the list's. The initials of a panel without a logo, which the page's props take from The Forge,
// have the colors that a theme gives the sidebar. It saves nothing: the failed save is refused before it writes.
import { changeProps, expect, staff, test } from './support';

test('the login card carries its hook', async ({ page }) => {
    await page.goto('/admin/login');
    const card = page.locator('[data-halogen-auth-card]');
    await expect(card, 'the login card').toHaveCount(1);
    await expect(card).toHaveAttribute('data-halogen-card', '');
    await expect(card.getByRole('button', { name: 'Log in', exact: true })).toBeVisible();
    await expect(page.locator('[data-halogen-auth-page]').filter({ has: card }), 'the page around it').toHaveCount(1);
});

test.describe('as the admin', () => {
    test.use({ storageState: staff('admin') });
    test.afterEach(({ page }) => page.unrouteAll({ behavior: 'ignoreErrors' }));

    test("a panel's initials take the colors of its sidebar", async ({ page }) => {
        await changeProps(page, ({ panel }) => {
            if (panel) Object.assign(panel, { brandName: 'Paper Street', brandLogo: undefined });
        });
        await page.goto('/admin/forge/tags');
        const sidebar = page.locator('[data-halogen-sidebar]');
        await sidebar.evaluate((element: HTMLElement) => {
            element.style.setProperty('--sidebar-accent', 'rgb(1, 2, 3)');
            element.style.setProperty('--sidebar-accent-foreground', 'rgb(250, 251, 252)');
        });
        const initials = sidebar.getByText('PS', { exact: true });
        await expect(initials).toHaveCSS('color', 'rgb(1, 2, 3)');
        await expect(initials).toHaveCSS('background-color', 'rgb(250, 251, 252)');
    });

    test("a form's fields carry their hook, invalid once a save fails", async ({ page }) => {
        await page.goto('/admin/forge/posts/1/edit');
        const title = page.getByLabel('Title', { exact: true });
        const field = page.locator('[data-halogen-form]').locator('[data-halogen-field]').filter({ has: title });
        await expect(field).toHaveAttribute('data-halogen-field', 'TextInput');
        await expect(field).toHaveAttribute('data-halogen-state', 'valid');
        await title.fill('');
        await page.getByRole('button', { name: 'Save changes' }).click();
        await expect(field, 'the field whose value the save refused').toHaveAttribute('data-halogen-state', 'invalid');
    });
});
