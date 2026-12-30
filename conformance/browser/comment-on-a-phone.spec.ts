// A card of the comments' queue on a phone, which a moderator opens to read the whole comment, and whose status it
// edits in place. It changes nothing.
import { expect, staff, test } from './support';

test.use({
    storageState: staff('admin'),
    viewport: { width: 390, height: 844 },
    isMobile: true,
    hasTouch: true,
});

test("an opened card shows its details under the card's text, as wide as it", async ({ page }) => {
    await page.goto('/admin/forge/comments?tab=pending');
    const card = page.getByRole('tabpanel').getByRole('listitem').first();
    await card.waitFor();
    const toggle = card.getByRole('button', { name: /^Show more of/ });
    const before = (await card.boundingBox())!;
    const id = await toggle.getAttribute('aria-controls');
    await toggle.click();

    const details = card.locator(`[id="${id}"]`);
    await expect(details.getByText('Comment', { exact: true })).toBeVisible();
    const [after, box] = [(await card.boundingBox())!, (await details.boundingBox())!];
    expect(after.width, 'the card keeps its width').toBeCloseTo(before.width, 0);
    expect(box.y, 'the details start under what the card showed').toBeGreaterThan(after.y + before.height / 2);
    expect(box.width, 'and take the width of its text').toBeGreaterThan(after.width * 0.75);
});

test("a status that the card edits stands on its label's line", async ({ page }) => {
    await page.goto('/admin/forge/comments?tab=pending');
    const status = page.getByRole('tabpanel').getByRole('listitem').first().locator('[data-column="status"]');
    // The value stands alone until its control has loaded.
    await status.locator('button').waitFor();
    const apart = await status.evaluate((value) => {
        const middle = (node: Node) => {
            const range = document.createRange();
            range.selectNodeContents(node);
            const { top, bottom } = range.getBoundingClientRect();
            return (top + bottom) / 2;
        };
        // A renderer may leave blank text nodes before the value's own, and those have no box.
        const text = document.createTreeWalker(value, NodeFilter.SHOW_TEXT, (node) =>
            node.nodeValue!.trim() ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_SKIP,
        ).nextNode()!;
        return Math.abs(middle(text) - middle(value.previousElementSibling!));
    });
    expect(apart).toBeLessThanOrEqual(1);
});
