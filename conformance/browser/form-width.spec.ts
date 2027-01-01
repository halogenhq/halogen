// The Post form's `Flex::new().from(ContainerSize::Xl3)` row puts the Content section beside the Publishing and Search
// engines sections once the form's own region is 48 rem wide, as it is beside the docked sidebar on a 1440 px window.
// On a 1024 px window with the sidebar open the region is narrower and the sections stack, whatever the window's
// breakpoint. It writes nothing.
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

    // The page's deferred props can still move the form as it opens.
    await expect(async () => {
        const [content, publishing] = [await box(section(page, 'Content')), await box(section(page, 'Publishing'))];
        expect(publishing.x, 'the aside sits beside the main column').toBeGreaterThanOrEqual(content.x + content.width);
        expect(content.width, 'which takes the room that is left').toBeGreaterThan(publishing.width);
    }).toPass({ timeout: 5000 });

    await page.setViewportSize({ width: 1024, height: 900 });
    // It starts as icons on this window, and slides open.
    await page.getByRole('main').getByRole('button', { name: 'Toggle sidebar' }).click();
    await expect(async () => {
        const [stacked, under] = [await box(section(page, 'Content')), await box(section(page, 'Publishing'))];
        expect(under.y, 'in a narrower region, the aside sits under the main column').toBeGreaterThanOrEqual(
            stacked.y + stacked.height,
        );
    }).toPass({ timeout: 5000 });
});
