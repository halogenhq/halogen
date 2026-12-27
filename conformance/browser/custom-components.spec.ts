// What hosts and plugins add to the panel. On every renderer: the Redirects plugin's render hook puts its banner under
// the heading of a post's edit page, a custom element of the plugin's own module, which passes axe; the dashboard's
// navigation item shows the Forge's anvil, lucide's, that `Panel::icons` gives it; and the layout, navigation,
// page header, table and form carry their `data-halogen-*` hooks. The demo's asset module registers the
// dashboard's next meetup, written for the renderer and styled by utilities that only the demo's theme compiles.
import { audit, builtURL, expect, openDashboard, redirectsNotice, staff, test } from './support';

test.use({ storageState: staff('admin') });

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

test("the host's component and theme", async ({ page, renderer }) => {
    await openDashboard(page);
    await expect(page.locator('[data-next-meetup]'), "the dashboard draws the host's card").toBeVisible();

    // The demo's theme compiles Halogen's stylesheet with the utilities of its components, which Halogen's own doesn't
    // have, and replaces it, so that every utility comes from one compile, in Tailwind's order. The magazine's house
    // style follows it, then the stylesheet of the one plugin that the dashboard shows, Redirects, whose notice is in the
    // admin's sidebar. Tags, Media library and Maps don't show on it, so their stylesheets stay out. A chart's chunk may bring
    // a stylesheet of its own.
    const stylesheets = (
        await page.evaluate(() =>
            [...document.styleSheets].flatMap((sheet) => (sheet.href ? [new URL(sheet.href).pathname] : [])),
        )
    ).filter((path) => !path.startsWith(`/vendor/halogen-${renderer}/assets/`));
    expect(
        stylesheets,
        "Halogen's fonts, the theme in place of Halogen's stylesheet, the house style, then the plugin's",
    ).toEqual([
        `/vendor/halogen-${renderer}/fonts.css`,
        builtURL(renderer, 'halogen/theme.css'),
        '/vendor/forge-theme/theme.css',
        '/vendor/redirects/redirects.css',
    ]);
    // The card's columns, `grid-cols-[minmax(0,1.4fr)_..]`.
    const sheets = await page.evaluate(() => {
        const has = (rules: CSSRuleList): boolean =>
            [...rules].some((rule) =>
                rule instanceof CSSStyleRule
                    ? rule.selectorText.includes('1\\.4fr')
                    : rule instanceof CSSGroupingRule && has(rule.cssRules),
            );
        return [...document.styleSheets]
            .filter((sheet) => sheet.href && has(sheet.cssRules))
            .map((sheet) => new URL(sheet.href!).pathname);
    });
    expect(sheets, 'only the theme has the utility').toEqual([builtURL(renderer, 'halogen/theme.css')]);
});
