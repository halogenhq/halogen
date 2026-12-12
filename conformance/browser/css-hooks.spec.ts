// The frozen CSS hooks that a theme restyles the panel through, on every renderer: the login card; the sidebar, open
// and then collapsed from its toggle; the topbar and its breadcrumbs; the navigation's groups and items, the current
// item active; a list's tabs, the open one active, and its table's header, rows and cells, a selected row selected;
// and an edit form's fields, valid until a save fails. It saves nothing: the failed save is refused before it writes.
import { expect, logIn, navigation, records, test } from './support';

test('the login card carries its hook', async ({ page }) => {
    await page.goto('/admin/login');
    const card = page.locator('[data-halogen-auth-card]');
    await expect(card, 'the login card').toHaveCount(1);
    await expect(card).toHaveAttribute('data-halogen-card', '');
    await expect(card.getByRole('button', { name: 'Log in' })).toBeVisible();
});

test("the shell's hooks and their states", async ({ page }) => {
    await logIn(page);
    await page.goto('/admin/forge/posts/1');
    const sidebar = page.getByRole('complementary', { name: 'Sidebar' });
    await expect(sidebar).toHaveAttribute('data-halogen-sidebar', '');
    await expect(sidebar).toHaveAttribute('data-halogen-state', 'expanded');
    // A <header> inside the shell's <main> is no banner, which axe's landmark-banner-is-top-level keeps it from being.
    const topbar = page.locator('[data-halogen-topbar]');
    await expect(topbar, 'the topbar').toHaveCount(1);
    await expect(topbar).toBeVisible();
    await expect(topbar.locator('[data-halogen-breadcrumbs]'), 'the breadcrumbs in the topbar').toHaveCount(1);

    // An item holds its children's items, so the last item that holds a link is the link's own.
    const item = (name: string) =>
        navigation(page)
            .locator('[data-halogen-navigation-item]')
            .filter({ has: page.getByRole('link', { name, exact: true }) })
            .last();
    await expect(item('Posts'), 'the current item').toHaveAttribute('data-halogen-state', 'active');
    await expect(item('Dashboard')).toHaveAttribute('data-halogen-state', 'inactive');
    await expect(
        navigation(page).locator('[data-halogen-navigation-group]').first(),
        'a group of the navigation',
    ).toHaveAttribute('data-halogen-state', /^(expanded|collapsed)$/);

    const toggle = topbar.getByRole('button', { name: 'Toggle Sidebar' });
    await toggle.click();
    await expect(sidebar, 'the toggle collapses the sidebar').toHaveAttribute('data-halogen-state', 'collapsed');
    await toggle.click();
    await expect(sidebar).toHaveAttribute('data-halogen-state', 'expanded');
});

test("a list's tabs, header, rows and cells carry their hooks", async ({ page }) => {
    await logIn(page);
    await page.goto('/admin/forge/posts');
    const list = page.locator('[data-halogen-table]');
    const tabs = list.locator('[data-halogen-tabs]');
    await expect(tabs.getByRole('tab', { selected: true })).toHaveAttribute('data-halogen-state', 'active');
    await expect(tabs.getByRole('tab', { selected: false }).first()).toHaveAttribute('data-halogen-state', 'inactive');

    const table = list.getByRole('table');
    await expect(table.getByRole('rowgroup').first()).toHaveAttribute('data-halogen-table-header', '');
    const row = records(table).first();
    await expect(row).toHaveAttribute('data-halogen-table-row', '');
    await expect(row).toHaveAttribute('data-halogen-state', 'unselected');
    await expect(row.getByRole('cell').nth(1)).toHaveAttribute('data-halogen-table-cell', /.+/);
    // The row's selection, apart from the post's "Comments open" column (889401198).
    await row.getByRole('checkbox', { name: 'Select row' }).check();
    await expect(row, 'a selected row').toHaveAttribute('data-halogen-state', 'selected');
});

test("a form's fields carry their hook, invalid once a save fails", async ({ page }) => {
    await logIn(page);
    await page.goto('/admin/forge/posts/1/edit');
    const title = page.getByLabel('Title', { exact: true });
    const field = page.locator('[data-halogen-form]').locator('[data-halogen-field]').filter({ has: title });
    await expect(field).toHaveAttribute('data-halogen-field', 'TextInput');
    await expect(field).toHaveAttribute('data-halogen-state', 'valid');
    await title.fill('');
    await page.getByRole('button', { name: 'Save changes' }).click();
    await expect(field, 'the field whose value the save refused').toHaveAttribute('data-halogen-state', 'invalid');
});
