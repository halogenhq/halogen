// The file fields on UI SDK's File Input: the profile's Portrait, which holds a file and keeps a Replace button that
// its label names; a post's Cover, whose hint states its size and shape before a file is picked, and whose refusal of
// a narrow image names the field as its save does; and a venue's Photos, whose grid shows square tiles. Images are
// drawn in the page's canvas. It writes nothing that it keeps: the refused cover never uploads.
import type { Page } from '@playwright/test';

import { expect, logIn, test } from './support';

/** A PNG of `width` by `height` pixels, drawn by the page's canvas. */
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

test('a portrait that the field holds can be replaced, from its label or its Replace button', async ({ page }) => {
    await logIn(page);
    await page.goto('/admin/forge/profile');
    const replace = page.getByRole('button', { name: 'Portrait', exact: true });
    await expect(replace, "the field's label names its Replace button (UX-020)").toHaveText('Replace');
    const chooser = page.waitForEvent('filechooser');
    await page.getByText('Portrait', { exact: true }).click();
    expect((await chooser).isMultiple(), 'the label opens the picker for one file').toBe(false);
});

test("a cover's hint states its size and shape, and a refusal names the field by its label", async ({
    page,
    errors,
}) => {
    errors.allow(/status of 422/);
    await logIn(page);
    await page.goto('/admin/forge/posts/create');
    await expect(page.getByText('Up to 2048 KB.'), 'one file has no "each" (UX-071)').toBeVisible();
    await expect(page.getByText('An aspect ratio of 16:9.')).toBeVisible();
    await expect(page.getByText('At least 640 px wide.')).toBeVisible();

    const chooser = page.waitForEvent('filechooser');
    await page.getByRole('button', { name: 'Cover', exact: true }).click();
    await (await chooser).setFiles({ name: 'narrow.png', mimeType: 'image/png', buffer: await png(page, 320, 180) });
    await expect(
        page.getByText('The cover field must be at least 640 pixels wide.'),
        'the refusal names the field as its save does (UX-027)',
    ).toBeVisible();
});

test("a venue's photos show as square tiles", async ({ page }) => {
    await logIn(page);
    await page.goto('/admin/forge/venues/1/edit');
    const photos = page.getByText('Photos', { exact: true });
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
