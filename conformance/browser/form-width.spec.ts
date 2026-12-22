// The width of the Post form: the post's record tabs sit above it, so the form starts at their first label and takes
// the page's width (P72, audit 9); its `Flex::new().from(ContainerSize::Xl3)` row puts the Content section beside the
// Publishing and Search engines sections, which keep an aside's width, once the form's own region is 48 rem (768 px)
// wide, as it is beside the docked sidebar on a 1440 px window. On a 1024 px window the region is narrower and the
// sections stack, whatever the window's breakpoint. A staff member's form, without an aside, keeps 48 rem, while the
// Posts and Reviews tabs under it take the page's width from the same left edge. It writes nothing.
import type { Locator, Page } from '@playwright/test';

import { expect, records, staff, test } from './support';

test.use({ storageState: staff('admin') });

const section = (page: Page, name: string) => page.getByRole('group', { name, exact: true });

/** Opens the edit page of the first record of the list at `list`, whose table is `table`. */
async function editFirst(page: Page, list: string, table: string) {
    await page.goto(`/admin/forge/${list}`);
    await records(page.getByRole('table', { name: table, exact: true }))
        .first()
        .getByRole('link')
        .first()
        .click();
    await page.waitForURL(/\/admin\/forge\/[a-z]+\/\d+\/edit/);
}

async function box(locator: Locator) {
    const box = await locator.boundingBox();
    if (!box) throw new Error('The element has no box');
    return box;
}

test('the post form lays its sections out in two columns on a wide screen', async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await editFirst(page, 'posts', 'Posts');

    // The page's deferred props can still move the form as it opens, so both columns are measured together until
    // they stand level.
    await expect
        .poll(async () => {
            const [content, publishing] = await Promise.all([
                box(section(page, 'Content')),
                box(section(page, 'Publishing')),
            ]);
            return publishing.y - content.y;
        }, 'the aside starts level with the main column')
        .toBe(0);
    const tablist = page.getByRole('navigation', { name: 'Pages' }).getByRole('tablist');
    const tabs = await box(tablist);
    // The row pulls back by its padding and the first tab's, so the first label starts at the content's edge.
    const label = await tablist
        .getByRole('tab')
        .first()
        .evaluate((tab) => {
            const style = getComputedStyle(tab);
            const inset = parseFloat(style.borderLeftWidth) + parseFloat(style.paddingLeft);
            return tab.getBoundingClientRect().left + inset;
        });
    const content = await box(section(page, 'Content'));
    const publishing = await box(section(page, 'Publishing'));
    expect(tabs.y + tabs.height, "the post's record tabs sit above the form").toBeLessThanOrEqual(content.y);
    expect(Math.abs(content.x - label), "the form starts at the first tab's label").toBeLessThanOrEqual(1);
    expect(publishing.x, 'the aside sits beside the main column').toBeGreaterThanOrEqual(content.x + content.width);
    expect(content.width, 'the main column takes the room that is left').toBeGreaterThan(publishing.width);

    await page.setViewportSize({ width: 1024, height: 900 });
    const stacked = await box(section(page, 'Content'));
    const under = await box(section(page, 'Publishing'));
    expect(under.y, 'in a narrower region, the aside sits under the main column').toBeGreaterThanOrEqual(
        stacked.y + stacked.height,
    );
    expect(under.width, 'and as wide as it').toBe(stacked.width);
});

test("a form without an aside keeps 48 rem, over relation managers that take the page's width", async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    // A writer's record, which has both tabs.
    await editFirst(page, 'staff?search=author%40example.com', 'Staff');

    const form = await box(page.locator('[data-halogen-form] > *').first());
    expect(form.width, 'the form is 48 rem wide').toBe(768);
    const related = page.getByRole('region', { name: 'Related records' });
    await related.scrollIntoViewIfNeeded();
    const managers = await box(related);
    expect(managers.x, "the managers start at the form's left edge").toBe(form.x);
    expect(managers.width, 'and take the room that is left').toBeGreaterThan(form.width);
});
