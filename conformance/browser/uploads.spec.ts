// A post's Cover, on UI SDK's File Input, whose refusal of a narrow image names the field as its save does. Images are
// drawn in the page's canvas. It writes nothing that it keeps: the refused cover never uploads.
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
    await page.getByRole('button', { name: 'Cover: browse' }).click();
    await (await chooser).setFiles({ name: 'narrow.png', mimeType: 'image/png', buffer: await png(page, 320, 180) });
    await expect(
        page.getByText('The cover field must be at least 640 pixels wide.'),
        'the refusal names the field as its save does (UX-027)',
    ).toBeVisible();
});
