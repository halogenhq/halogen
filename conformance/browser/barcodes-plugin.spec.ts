// The Barcodes plugin on every renderer: a streamed meetup's page draws its stream's address as a QR code, by the
// address for a reader who can't see it, which stays on paper, black on white from a dark panel. A meetup in a room has
// none. It changes nothing.
import { audit, expect, staff, test } from './support';

test.use({ storageState: staff('admin'), colorScheme: 'dark' });

const STREAM = 'https://example.com/?live=admin-panels';

test("a streamed meetup's page prints the code of its stream", async ({ page }) => {
    await page.goto('/admin/forge/meetups/5');
    const code = page.getByRole('main').getByRole('img', { name: STREAM, exact: true });
    await expect(page.getByText('Watch the stream', { exact: true })).toBeVisible();
    await expect(code).toBeVisible();
    const box = (await code.boundingBox())!;
    expect(box.width, 'the code is square').toBeCloseTo(box.height, 0);
    expect(box.width, 'and large enough for a phone').toBeGreaterThan(50);
    await audit(page, "a streamed meetup's page");

    await page.evaluate(() => dispatchEvent(new Event('beforeprint')));
    await page.emulateMedia({ media: 'print' });
    await expect(code, 'the paper has the code').toBeVisible();
});

test('a meetup in a room has no code', async ({ page }) => {
    await page.goto('/admin/forge/meetups/6');
    await expect(page.getByRole('main').getByText('Capacity', { exact: true })).toBeVisible();
    await expect(page.getByText('Watch the stream', { exact: true })).toHaveCount(0);
});
