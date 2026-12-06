// The width of the Post form: from the `xl` breakpoint up, its `Flex` row puts the Content section beside the
// Publishing and Search engines sections, which keep an aside's fixed width, and its Tags manager below it shares the
// form's left and right edges. Below the breakpoint the sections stack. It writes nothing.
import type { Locator, Page } from '@playwright/test';

import { expect, logIn, records, test } from './support';

const section = (page: Page, name: string) => page.getByRole('group', { name, exact: true });

/** Opens the edit page of the first post in the index. */
async function editPost(page: Page) {
    await page.goto('/admin/posts');
    await records(page.getByRole('table', { name: 'Posts', exact: true }))
        .first()
        .getByRole('link')
        .first()
        .click();
    await page.waitForURL(/\/admin\/posts\/\d+\/edit/);
}

async function box(locator: Locator) {
    const box = await locator.boundingBox();
    if (!box) throw new Error('The element has no box');
    return box;
}

test('the post form lays its sections out in two columns on a wide screen', async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await logIn(page);
    await editPost(page);

    const content = await box(section(page, 'Content'));
    const publishing = await box(section(page, 'Publishing'));
    expect(publishing.y, 'the aside starts level with the main column').toBe(content.y);
    expect(publishing.x, 'the aside sits beside the main column').toBeGreaterThanOrEqual(content.x + content.width);
    expect(publishing.width, 'the aside keeps its fixed width').toBe(320);
    expect(content.width, 'the main column takes the room that is left').toBeGreaterThan(publishing.width);

    const form = await box(page.locator('[data-halogen-form]'));
    const tags = page.getByRole('region', { name: 'Tags' });
    await tags.scrollIntoViewIfNeeded();
    const manager = await box(tags);
    expect(manager.x, "the Tags manager starts at the form's left edge").toBe(form.x);
    expect(manager.x + manager.width, 'and ends at its right edge').toBe(form.x + form.width);

    await page.setViewportSize({ width: 1024, height: 900 });
    const stacked = await box(section(page, 'Content'));
    const under = await box(section(page, 'Publishing'));
    expect(under.y, 'below xl, the aside sits under the main column').toBeGreaterThanOrEqual(
        stacked.y + stacked.height,
    );
    expect(under.width, 'and as wide as it').toBe(stacked.width);
});
