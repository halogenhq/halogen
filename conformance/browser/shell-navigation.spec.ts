// The sidebar and the error page: the toggle and the current page for assistive technology, a collapsed sidebar and a
// folded group that survive a reload, the groups that become menus when the sidebar is collapsed, and a viewer's 403
// inside the panel's layout, with axe gating the `region` rule. It changes nothing on the server.
import AxeBuilder from '@axe-core/playwright';
import type { Page } from '@playwright/test';

import { audit, expect, openDashboard, records, signIn, test } from './support';

const sidebar = (page: Page) => page.getByRole('complementary', { name: 'Sidebar' });
const toggle = (page: Page) => page.getByRole('main').getByRole('button', { name: 'Toggle sidebar' });
/** The sidebar's width, which its icons alone take when it is collapsed. */
const width = async (page: Page) => (await sidebar(page).boundingBox())?.width ?? 0;
const group = (page: Page, name: string) => sidebar(page).getByRole('button', { name, exact: true });

test('a link to the create page is current there in place of its list', async ({ page }) => {
    await signIn(page, 'admin');
    await page.goto('/admin/forge/posts/create');
    const current = sidebar(page).getByRole('navigation', { name: 'Navigation' }).locator('[aria-current="page"]');
    await expect(current).toHaveText(['New post']);
});

test('the collapsed sidebar and a folded group survive a reload', async ({ page }) => {
    await signIn(page, 'admin');
    await openDashboard(page);
    await expect(sidebar(page).getByRole('navigation', { name: 'Navigation' })).toBeVisible();
    await expect(sidebar(page).getByRole('link', { name: 'Dashboard' }), 'the current page is marked').toHaveAttribute(
        'aria-current',
        'page',
    );
    await expect(toggle(page)).toHaveAttribute('aria-expanded', 'true');
    await expect(toggle(page)).toHaveAttribute('aria-controls', 'halogen-sidebar');

    // Administration starts folded; the staff member opens it and folds Audience.
    await expect(group(page, 'Administration')).toHaveAttribute('aria-expanded', 'false');
    await group(page, 'Administration').click();
    await expect(sidebar(page).getByRole('link', { name: 'Staff', exact: true })).toBeVisible();
    await group(page, 'Audience').click();
    await expect(group(page, 'Audience')).toHaveAttribute('aria-expanded', 'false');

    await toggle(page).click();
    await expect(toggle(page)).toHaveAttribute('aria-expanded', 'false');
    await page.reload();
    await expect(toggle(page), 'the sidebar comes back collapsed').toHaveAttribute('aria-expanded', 'false');
    // The icons' 3 rem rail and the room round the page's sheet, against the open sidebar's 16 rem.
    await expect.poll(() => width(page), 'the sidebar shows only its icons').toBeLessThan(72);

    // Collapsed to its icons, a group with an icon is one menu of its items.
    await group(page, 'Newsroom').click();
    await expect(page.getByRole('menuitem', { name: 'Posts', exact: true })).toBeVisible();
    await page.keyboard.press('Escape');

    await toggle(page).click();
    await expect(group(page, 'Administration'), 'the opened group stays open').toHaveAttribute('aria-expanded', 'true');
    await expect(group(page, 'Audience'), 'the folded group stays folded').toHaveAttribute('aria-expanded', 'false');
    await page.reload();
    await expect.poll(() => width(page), 'the sidebar comes back expanded').toBeGreaterThan(200);
    await expect(group(page, 'Audience')).toHaveAttribute('aria-expanded', 'false');
});

test('the links of a scrolled sidebar fade under its header, and the focus lands clear of the fade', async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 500 });
    await signIn(page, 'admin');
    await openDashboard(page);
    const navigation = sidebar(page).getByRole('navigation', { name: 'Navigation' });
    const scroller = navigation.locator('xpath=..');
    await scroller.evaluate((element) => element.scrollTo(0, element.scrollHeight));
    const fade = () => scroller.evaluate((element) => getComputedStyle(element).maskImage);
    if (await page.evaluate(() => CSS.supports('animation-timeline: scroll()'))) {
        expect(await fade()).toContain('linear-gradient');
    }
    const comments = sidebar(page).getByRole('link', { name: /^Comments/ });
    await comments.focus();
    const [link, view] = [await comments.boundingBox(), await scroller.boundingBox()];
    expect(link!.y - view!.y, 'the focused link shows whole').toBeGreaterThanOrEqual(39);

    await toggle(page).click();
    await expect.poll(() => width(page), 'the sidebar shows only its icons').toBeLessThan(72);
    const faded = () => scroller.evaluate((element) => getComputedStyle(element).getPropertyValue('--scroll-fade-t'));
    expect(await faded(), 'the first icon shows whole').toBe('0px');
});

test('the fade of a scrolled sidebar goes once its folded groups leave nothing to scroll', async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 800 });
    await signIn(page, 'admin');
    await openDashboard(page);
    const navigation = sidebar(page).getByRole('navigation', { name: 'Navigation' });
    const scroller = navigation.locator('xpath=..');
    await scroller.evaluate((element) => element.scrollTo(0, element.scrollHeight));
    const fade = () => scroller.evaluate((element) => getComputedStyle(element).getPropertyValue('--scroll-fade-t'));
    if (await page.evaluate(() => CSS.supports('animation-timeline: scroll()'))) {
        await expect.poll(fade, 'the list has scrolled').not.toBe('0px');
    }
    for (const name of ['Newsroom', 'Audience']) await group(page, name).click();
    await expect
        .poll(() => scroller.evaluate((element) => element.scrollHeight - element.clientHeight), 'the list fits')
        .toBe(0);
    await expect.poll(fade, 'the first item shows whole').toBe('0px');
});

test("a viewer's 403 renders inside the panel's layout", async ({ browser, errors }) => {
    const context = await browser.newContext();
    const page = await context.newPage();
    await signIn(page, 'viewer');
    await page.goto('/admin/forge/posts');
    const view = await records(page.getByRole('table', { name: 'Posts', exact: true }))
        .first()
        .getByRole('link')
        .first()
        .getAttribute('href');
    errors.allow(/403/);

    const response = await page.goto(`${new URL(view!, page.url()).pathname}/edit`);
    expect(response?.status()).toBe(403);
    await expect(page.getByRole('heading', { level: 1, name: 'No access' })).toBeVisible();
    await expect(sidebar(page).getByRole('navigation', { name: 'Navigation' })).toBeVisible();
    await expect(page.getByRole('navigation', { name: 'Breadcrumb' }).getByRole('link', { name: 'Posts', exact: true })).toBeVisible();
    await expect(page.getByRole('link', { name: 'Go to Posts' })).toBeVisible();

    await audit(page, "a viewer's 403");
    const { violations } = await new AxeBuilder({ page }).withRules(['region']).analyze();
    expect(
        violations.flatMap((violation) => violation.nodes.map((node) => node.target.join(' '))),
        'every part of the page is in a landmark',
    ).toEqual([]);
    await context.close();
});
