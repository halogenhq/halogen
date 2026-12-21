// What hosts and plugins add to the panel. On every renderer: the Redirects plugin's render hook puts its banner under
// the heading of a post's edit page, a custom element of the plugin's own module, which passes axe; the dashboard's
// navigation item shows the Forge's anvil, lucide's, that `Panel::icons` gives it; and the layout, navigation,
// page header, table and form carry their `data-halogen-*` hooks. On React, the demo's asset module registers a page,
// a field, a column and an entry as React components: the Calendar page renders inside the persistent layout, with no
// document swap and the sidebar left mounted, drawn by the panel's exported section and badge and styled by utilities
// that only the demo's theme compiles; the venue form's map picker draws its map, places the venue where it is
// clicked, gets its typed props, marks the coordinate that half a point lacks and round-trips its value through a
// save, which the location column in the venue's card and the View page's location entry then show; and the same picker
// in the form of the meetups' filter, which a venue's page fills in. The seed's meetups fall in every month, and the
// first scenario creates a venue named for the run.
import { audit, cards, expect, openDashboard, records, redirectsNotice, staff, test } from './support';

test.use({ storageState: staff('admin') });

declare global {
    interface Window {
        e2eDocument?: string;
    }
}

test("the plugin's custom element, the host's icon and the panel's hooks", async ({ page }) => {
    await openDashboard(page);
    const sidebar = page.getByRole('complementary', { name: 'Sidebar' });

    const anyNotice = redirectsNotice(page, false);
    await expect(anyNotice, 'the banner is on the edit pages of posts alone').toHaveCount(0);
    await page.goto('/admin/forge/posts/1/edit');
    const notice = redirectsNotice(page);
    await expect(
        notice,
        "the plugin's render hook shows its banner with its props, the post's old links",
    ).toBeVisible();
    expect(
        await notice.evaluate(
            (element) => element.closest('redirects-notice') instanceof customElements.get('redirects-notice')!,
        ),
        "the notice is the custom element that the plugin's module defines",
    ).toBe(true);
    await expect
        .poll(
            () =>
                sidebar
                    .getByRole('link', { name: 'Dashboard' })
                    .getByRole('img', { includeHidden: true })
                    .evaluate((icon) => [...icon.children].map((path) => path.getAttribute('d'))),
            {
                message:
                    "the dashboard's item draws lucide's anvil, which `Panel::icons` gives it in place of the panel's own",
            },
        )
        .toContain('M9 12v5');
    await expect(
        page.locator('[data-halogen-layout]').locator('[data-halogen-navigation]'),
        'the layout and its navigation',
    ).toHaveCount(1);

    await page.goto('/admin/forge/website/redirects');
    await expect(page.locator('[data-halogen-page-header]'), 'the page header').toContainText('Redirects');
    await expect(page.locator('[data-halogen-table]'), 'the table').toHaveCount(1);
    await expect(anyNotice, 'the banner stays off the lists').toHaveCount(0);
    await audit(page, "the Redirects plugin's list");

    await page.goto('/admin/forge/venues/create');
    await expect(page.locator('[data-halogen-form]'), 'the form').toHaveCount(1);
});

test("the host's page, field, column, entry and theme", { tag: '@react' }, async ({ page, renderer, run }) => {
    const venue = `The Anvil Room ${run}`;
    await openDashboard(page);

    // The host page arrives by an Inertia visit: the document, its sidebar and React's tree stay.
    const sidebar = page.getByRole('complementary', { name: 'Sidebar' });
    await sidebar.evaluate((element) => {
        element.dataset.e2eMark = 'kept';
        window.e2eDocument = 'kept';
    });
    await sidebar.getByRole('link', { name: 'Calendar' }).click();
    await page.waitForURL('/admin/forge/calendar');
    const calendar = page.getByRole('table', { name: /^Posts and meetups in / });
    await calendar.waitFor();
    expect(await page.evaluate(() => window.e2eDocument), 'the host page renders with no document swap').toBe('kept');
    await expect(sidebar, 'the sidebar does not remount').toHaveAttribute('data-e2e-mark', 'kept');
    await expect(
        page.getByRole('heading', { name: 'Calendar', level: 1 }),
        'the layout shows the page title',
    ).toHaveCount(1);
    const month = new Date().toLocaleString('en-US', { month: 'long', year: 'numeric', timeZone: 'UTC' });
    await expect(calendar, `the host's component renders the month of its typed props`).toHaveAccessibleName(
        `Posts and meetups in ${month}`,
    );
    await expect(calendar.getByText('Meetup', { exact: true }).first(), `and the meetups of ${month}`).toBeVisible();
    const today = await calendar.evaluate((table: HTMLTableElement) => {
        const cells = [...table.querySelectorAll<HTMLTableCellElement>('td[aria-current="date"]')];
        const header = table.tHead!.rows[0].cells[cells[0].cellIndex];
        const start = (element: Element) =>
            element.getBoundingClientRect().left + Number.parseFloat(getComputedStyle(element).paddingInlineStart);
        return { count: cells.length, offset: Math.abs(start(cells[0].querySelector('time')!) - start(header)) };
    });
    expect(today.count, 'the month marks today').toBe(1);
    expect(today.offset, "and a day's number starts where its weekday's name does").toBeLessThan(1);

    // The demo's theme compiles Halogen's stylesheet with the utilities of its components, which Halogen's own doesn't
    // have, and replaces it, so that every utility comes from one compile, in Tailwind's order. The magazine's house
    // style follows it, then the stylesheet of the one plugin that these pages show, Redirects, whose notice is in the
    // admin's sidebar. Tags and Media library show on neither page, so their stylesheets stay out.
    const stylesheets = await page.evaluate(() =>
        [...document.styleSheets].flatMap((sheet) => (sheet.href ? [new URL(sheet.href).pathname] : [])),
    );
    expect(
        stylesheets,
        "Halogen's fonts, the theme in place of Halogen's stylesheet, the house style, then the plugin's",
    ).toEqual([
        `/vendor/halogen-${renderer}/fonts.css`,
        '/build/halogen/theme.css',
        '/vendor/forge-theme/theme.css',
        '/vendor/redirects/redirects.css',
    ]);
    await expect(calendar, "the theme's utility lays the grid out").toHaveCSS('table-layout', 'fixed');
    await expect(calendar.getByRole('cell').first(), "and its days' cells").toHaveCSS('vertical-align', 'top');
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
    await page.goto('/admin/forge/venues/create');
    await page.getByLabel('Name', { exact: true }).fill(venue);
    await page.getByLabel('Capacity', { exact: true }).fill('60');
    await page.getByLabel('Street', { exact: true }).fill('12 Hang Bac');
    await page.getByLabel('City', { exact: true }).fill('Hanoi');
    await page.getByRole('combobox', { name: 'Country', exact: true }).click();
    await page.getByRole('option', { name: 'Vietnam', exact: true }).click();
    const latitude = page.getByRole('spinbutton', { name: 'Latitude' });
    const longitude = page.getByRole('spinbutton', { name: 'Longitude' });
    // The map opens at the center of the typed props, so a click on its middle places the venue there (B16).
    const map = page.getByRole('region', { name: 'Map: click to place the pin' });
    await expect(map, 'the map picker draws its map').toBeVisible();
    await map.click();
    await expect(latitude, 'a click on the map writes its latitude').toHaveValue(/^21\.0[23]/);
    await expect(longitude, 'and its longitude').toHaveValue(/^105\.8[45]/);
    await page.getByRole('button', { name: 'Use the center' }).click();
    await expect(latitude, 'the center comes from the typed props').toHaveValue('21.0285');
    await expect(longitude, 'the center comes from the typed props').toHaveValue('105.8542');
    // The server's `Location` has both coordinates, so the picker writes none until it has them again.
    await latitude.fill('');
    await expect(latitude, 'half a point marks the coordinate it lacks').toHaveAttribute('aria-invalid', 'true');
    await latitude.fill('21.0285');
    await expect(latitude, 'and a whole point clears the mark').toHaveAttribute('aria-invalid', 'false');
    await longitude.fill('105.85');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/venues\/\d+\/edit(\?|$)/);
    const edit = page.url().split('?')[0];
    await expect(latitude, 'the saved location comes back into the picker').toHaveValue('21.0285');
    await expect(longitude, 'the saved location comes back into the picker').toHaveValue('105.85');

    // The host column shows the location as a link to the map, at the zoom of its own props, in the venue card's
    // collapsed panel.
    await page.goto(`/admin/forge/venues?search=${run}`);
    const card = cards(page, 'Venues').filter({ hasText: venue });
    await card.getByRole('button', { name: 'Show details' }).click();
    const link = card.getByRole('link', { name: '21.0285, 105.8500' }).last();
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

test("the host's field in a filter's form", { tag: '@react' }, async ({ page }) => {
    await page.goto('/admin/forge/venues/1');
    await page.getByRole('link', { name: 'Meetups nearby', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/meetups\?/);
    const meetups = records(page.getByRole('table', { name: 'Meetups', exact: true }));
    const at = (venue: string) => meetups.filter({ hasText: venue });
    await expect(
        page.getByRole('button', { name: 'Remove Within 50 km of 21.0245, 105.8532', exact: true }),
        "the venue's page opens the list around the venue",
    ).toBeVisible();
    await expect(at('The Forge Loft').first(), 'with the meetups held there').toBeVisible();
    await expect(at('Han River Studio'), 'and none of Da Nang').toHaveCount(0);

    await page.getByRole('button', { name: /^Filters/ }).click();
    const filters = page.getByRole('dialog', { name: 'Filters' });
    const map = filters.getByRole('region', { name: 'Map: click to place the pin' });
    const latitude = filters.getByRole('spinbutton', { name: 'Latitude' });
    await expect(map, 'the popover draws the map').toBeVisible();
    await expect(latitude, "the picker reads the address's text as its value").toHaveValue('21.0245');
    await audit(page, "the meetups' filters");
    await map.click({ position: { x: 40, y: 40 } });
    await expect(latitude, "a click on the popover's map moves the pin").toHaveValue(/^21\.[12]/);
    await filters.getByLabel('Within', { exact: true }).fill('700');
    await filters.getByRole('button', { name: /^Apply/ }).click();
    await filters.waitFor({ state: 'detached' });
    await expect(
        page.getByRole('button', { name: /^Remove Within 700 km of 21\.[12]/ }),
        'Apply looks around the pin',
    ).toBeVisible();
    await expect(at('Han River Studio').first(), '700 km from Hanoi reach Da Nang').toBeVisible();
    await expect(at('Saigon Assembly Hall'), 'and not Ho Chi Minh City').toHaveCount(0);
});
