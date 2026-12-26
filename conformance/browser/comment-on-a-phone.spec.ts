// A card of the comments' queue, which a moderator opens on a phone to read the whole comment. It changes nothing.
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
