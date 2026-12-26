// The width of the Post form: the post's record tabs sit above it, and its cards start where the page's title does
// and take the page's width; its `Flex::new().from(ContainerSize::Xl3)` row puts the Content section beside the
// Publishing and Search engines sections, which keep an aside's width, once the form's own region is 48 rem (768 px)
// wide, as it is beside the docked sidebar on a 1440 px window. On a 1024 px window the region is narrower and the
// sections stack, whatever the window's breakpoint. A staff member's form, without an aside, keeps 48 rem, while the
// Posts and Reviews tabs under it take the page's width from the same left edge, and so do the facts of the member's View
// page. A comment's View and Edit pages have one width, with the title at one place. It writes nothing.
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
    const heading = await box(page.getByRole('heading', { level: 1 }));
    const content = await box(section(page, 'Content'));
    const publishing = await box(section(page, 'Publishing'));
    expect(tabs.y + tabs.height, "the post's record tabs sit above the form").toBeLessThanOrEqual(content.y);
    expect(content.x, "the form's card starts where the page's title does").toBeCloseTo(heading.x, 0);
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

test('a View page of facts is as wide as Edit, and its facts fill a page of related records', async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto('/admin/forge/comments/1/edit');
    const title = page.getByRole('heading', { level: 1 });
    const edit = await box(title);
    const form = await box(page.locator('[data-halogen-form] > *').first());

    await page.goto('/admin/forge/comments/1');
    const activity = page
        .locator('[data-slot="card"]')
        .filter({ has: page.getByRole('heading', { name: 'Activity', exact: true }) });
    await expect(activity).toBeVisible();
    expect((await box(title)).x, 'the title keeps its place').toBe(edit.x);
    for (const card of [page.locator('[data-halogen-form] > *').first(), activity]) {
        const { x, width } = await box(card);
        expect({ x, width }, 'each card keeps the form’s edges').toEqual({ x: form.x, width: form.width });
    }

    await page.goto('/admin/forge/staff/3');
    const related = page.getByRole('region', { name: 'Related records' });
    await related.scrollIntoViewIfNeeded();
    const facts = await box(page.locator('[data-halogen-form] > *').first());
    expect(facts.width, 'the facts’ card fills the row').toBe((await box(related)).width);
});
