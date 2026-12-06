// The host registry: the demo's asset module registers a page, a field, a column, an entry and an icon with the
// panel's own React. The Calendar page renders inside the persistent layout, with no document swap and the sidebar
// left mounted, drawn by the panel's exported card and badge and styled by utilities that only the demo's theme
// compiles; the venue form's map picker gets its typed props and round-trips its value through a save, which the
// venues table's location column and the View page's location entry then show. The dashboard's navigation item shows
// the Forge's anvil, and the layout, page header, navigation, table and form carry their `data-halogen-*` hooks. The
// seed's meetups fall in every month. The Redirects plugin's render hook ends the sidebar's navigation with its own
// module's notice. It creates a venue named for the run.
import { expect, logIn, test } from './support';

declare global {
    interface Window {
        e2eDocument?: string;
    }
}

test("the host's page, field, column, entry, icon and theme", async ({ page, run }) => {
    const venue = `The Anvil Room ${run}`;
    await logIn(page);

    // The host page arrives by an Inertia visit: the document, its sidebar and React's tree stay.
    const sidebar = page.locator('[data-sidebar="sidebar"]').first();
    await expect(
        sidebar.getByRole('link', { name: 'Dashboard' }).locator('svg path[d="M4.5 7.5h15v3H15V21H9V10.5H4.5z"]'),
        "the dashboard's item shows the icon that `Panel::icons` gives it, which the asset module draws",
    ).toHaveCount(1);
    await expect(
        page.locator('[data-halogen-layout] [data-halogen-navigation]'),
        'the layout and its navigation',
    ).toHaveCount(1);
    await expect(
        sidebar.locator('[data-redirects-notice]'),
        "the plugin's render hook renders its asset module's component with its props",
    ).toHaveText('Renamed posts keep their old /posts/ links.');
    await sidebar.evaluate((element) => {
        element.dataset.e2eMark = 'kept';
        window.e2eDocument = 'kept';
    });
    await sidebar.getByRole('link', { name: 'Calendar' }).click();
    await page.waitForURL('/admin/calendar');
    const calendar = page.locator('[data-calendar]');
    await calendar.waitFor();
    expect(await page.evaluate(() => window.e2eDocument), 'the host page renders with no document swap').toBe('kept');
    await expect(
        page.locator('[data-sidebar="sidebar"][data-e2e-mark="kept"]'),
        'the sidebar does not remount',
    ).toHaveCount(1);
    await expect(
        page.getByRole('heading', { name: 'Calendar', level: 1 }),
        'the layout shows the page title',
    ).toHaveCount(1);
    const month = new Date().toISOString().slice(0, 7);
    await expect(calendar, `the host's component renders the month of its typed props`).toHaveAttribute(
        'data-calendar',
        month,
    );
    await expect(calendar.getByText('Meetup', { exact: true }).first(), `and the meetups of ${month}`).toBeVisible();
    await expect(page.locator('[data-halogen-page-header]'), 'the page header').toContainText('Calendar');

    // The demo's theme compiles Halogen's stylesheet with the utilities of its components, which Halogen's own doesn't
    // have, and replaces it, so that every utility comes from one compile, in Tailwind's order.
    const stylesheets = await page.evaluate(() =>
        [...document.styleSheets].flatMap((sheet) => (sheet.href ? [new URL(sheet.href).pathname] : [])),
    );
    expect(stylesheets, "Halogen's fonts and the theme in place of Halogen's stylesheet").toEqual([
        '/vendor/halogen-react/fonts.css',
        '/build/halogen/theme.css',
    ]);
    await expect(calendar, "the theme's utility lays the grid out").toHaveCSS('table-layout', 'fixed');
    await expect(calendar.locator('td').first(), "and its days' cells").toHaveCSS('vertical-align', 'top');
    const sheets = await page.evaluate(() => {
        const has = (rules: CSSRuleList): boolean =>
            [...rules].some((rule) =>
                rule instanceof CSSStyleRule
                    ? rule.selectorText === '.table-fixed'
                    : rule instanceof CSSGroupingRule && has(rule.cssRules),
            );
        return [...document.styleSheets]
            .filter((sheet) => sheet.href && has(sheet.cssRules))
            .map((sheet) => new URL(sheet.href!).pathname);
    });
    expect(sheets, 'only the theme has the utility').toEqual(['/build/halogen/theme.css']);

    // The host field gets its props from the server, and its value round-trips through a save.
    await page.goto('/admin/venues/create');
    await page.getByLabel('Name', { exact: true }).fill(venue);
    await page.getByLabel('Capacity', { exact: true }).fill('60');
    await page.getByLabel('Address', { exact: true }).fill('12 Hang Bac');
    await page.getByLabel('City', { exact: true }).fill('Hanoi');
    await page.getByLabel('Country', { exact: true }).fill('VN');
    await expect(page.locator('[data-halogen-form]'), 'the form').toHaveCount(1);
    const picker = page.locator('[data-map-picker]');
    await expect(picker.getByText('Zoom 12'), 'the map picker shows the zoom of its props').toHaveCount(1);
    await picker.getByRole('button', { name: 'Use the center' }).click();
    await expect(picker.getByLabel('Latitude'), 'the center comes from the typed props').toHaveValue('21.0285');
    await expect(picker.getByLabel('Longitude'), 'the center comes from the typed props').toHaveValue('105.8542');
    await picker.getByLabel('Longitude').fill('105.85');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/venues\/\d+\/edit$/);
    const edit = page.url();
    await expect(picker.getByLabel('Latitude'), 'the saved location comes back into the picker').toHaveValue('21.0285');
    await expect(picker.getByLabel('Longitude'), 'the saved location comes back into the picker').toHaveValue('105.85');

    // The host column shows the location as a link to the map, at the zoom of its own props.
    await page.goto(`/admin/venues?search=${run}`);
    await expect(page.locator('[data-halogen-table]'), 'the table').toHaveCount(1);
    const link = page
        .locator('tbody tr')
        .filter({ hasText: venue })
        .getByRole('link', { name: '21.0285, 105.8500' })
        .last();
    await expect(link, 'the location column links to the map at its zoom').toHaveAttribute(
        'href',
        /#map=15\/21\.0285\/105\.85$/,
    );

    // The host entry shows it on the View page.
    await page.goto(edit.replace(/\/edit$/, ''));
    await expect(
        page.getByRole('link', { name: 'Open the map at 21.0285, 105.8500' }),
        'the location entry links to the map',
    ).toHaveAttribute('href', /#map=16\/21\.0285\/105\.85$/);
});
