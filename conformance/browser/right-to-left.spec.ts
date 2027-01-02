// A panel in a right-to-left language, whose sides only a browser lays out: the sidebar at the right, the next page
// pointing left, and a modal's close button and a menu's check at the left. It changes no data.
import type { Locator } from '@playwright/test';

import { expect, gotoRightToLeft, staff, test } from './support';

test.use({ storageState: staff('admin') });

const middle = async (locator: Locator) => {
    const box = (await locator.boundingBox())!;
    return box.x + box.width / 2;
};

test('the sidebar, the pager, a modal and a menu take the other side', async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await gotoRightToLeft(page, '/admin/forge/posts');
    const main = page.getByRole('main');
    const sidebar = page.getByRole('complementary', { name: 'Sidebar' });
    await expect
        .poll(async () => (await middle(sidebar)) - (await middle(main)), 'the sidebar is at the right of the page')
        .toBeGreaterThan(0);

    const pager = main.getByRole('navigation', { name: 'Pagination' });
    const next = pager.getByRole('button', { name: 'Next', exact: true });
    const previous = pager.getByRole('button', { name: 'Previous', exact: true });
    expect(await middle(next), 'the next page is at the left of the previous').toBeLessThan(await middle(previous));
    // How far to the right the tip of the button's chevron is from its ends, as the page draws it.
    const points = (button: Locator) =>
        button.locator('svg path').evaluate((path: SVGPathElement) => {
            const drawn = (length: number) => path.getPointAtLength(length).matrixTransform(path.getScreenCTM()!).x;
            return drawn(path.getTotalLength() / 2) - drawn(0);
        });
    expect(await points(next), 'and points left').toBeLessThan(0);
    expect(await points(previous), 'while the previous points right').toBeGreaterThan(0);

    await page.getByRole('button', { name: 'Import', exact: true }).click();
    const modal = page.getByRole('dialog', { name: 'Import Posts' });
    const close = modal.getByRole('button', { name: 'Close', exact: true });
    expect(await middle(close), "the modal's close button is at its left").toBeLessThan(await middle(modal));
    await close.click();
    await expect(modal).toBeHidden();

    await page.getByRole('button', { name: /^Linh Tran/ }).click();
    const theme = page.getByRole('menuitemradio', { name: 'System', exact: true });
    await expect(theme).toBeChecked();
    // The check comes before the theme's own icon, which is at the right.
    const check = theme.locator('svg').first();
    expect(await middle(check), "the menu's check is at its item's left").toBeLessThan(await middle(theme));
});
