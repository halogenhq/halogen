// The file fields on UI SDK's File Input: a post's Cover, whose refusal of a narrow image names the field as its save
// does, and a venue's Photos, whose grid shows square tiles. Images are drawn in the page's canvas. It writes nothing
// that it keeps: the refused cover never uploads.
import type { Page } from '@playwright/test';

import { expect, staff, test } from './support';

test.use({ storageState: staff('admin') });

async function png(page: Page, width: number, height: number) {
    const url = await page.evaluate(
        ([width, height]) => {
            const canvas = Object.assign(document.createElement('canvas'), { width, height });
            canvas.getContext('2d')!.fillRect(0, 0, width, height);
            return canvas.toDataURL('image/png');
        },
        [width, height],
    );
    return Buffer.from(url.split(',')[1], 'base64');
}

test("a cover's refusal names the field by its label", async ({ page, errors }) => {
    errors.allow(/status of 422/);
    await page.goto('/admin/forge/posts/create');
    const chooser = page.waitForEvent('filechooser');
    await page.getByRole('button', { name: 'Cover', exact: true }).click();
    await (await chooser).setFiles({ name: 'narrow.png', mimeType: 'image/png', buffer: await png(page, 320, 180) });
    await expect(
        page.getByText('The cover field must be at least 640 pixels wide.'),
        'the refusal names the field as its save does (UX-027)',
    ).toBeVisible();
});

test("a venue's photos show as square tiles", async ({ page }) => {
    await page.goto('/admin/forge/venues/1/edit');
    // The field's label, apart from the sidebar's Photos page that the Media library plugin adds.
    const photos = page.locator('label[for="photos"]');
    // The previews draw once their images load.
    await expect
        .poll(() => photos.evaluate((label) => label.closest('[data-slot="field"]')!.querySelectorAll('img').length))
        .toBeGreaterThan(0);
    const tiles = await photos.evaluate((label) =>
        Array.from(label.closest('[data-slot="field"]')!.querySelectorAll('img'), (image) => {
            const { width, height } = image.getBoundingClientRect();
            return { width, height };
        }),
    );
    expect(tiles.length, 'the seeded venue has photos').toBeGreaterThan(0);
    for (const { width, height } of tiles) {
        expect(Math.abs(width - height), 'a grid preview is square (UX-030)').toBeLessThan(2);
    }
});
