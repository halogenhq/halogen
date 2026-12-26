// The Media library, a resource over the record store of the rich editor's folder: an editor opens it from the
// Newsroom desk, finds the seeded photos of the Hanoi write-up by size and by name, renames one from its edit page and
// back, and sees Delete ask first, while a writer gets the panel's 403. It leaves the seeded images as it found them.
// The editor reads the panel in Vietnamese.
import type { Page } from '@playwright/test';

import { catalog } from './forge';
import { expect, navigation, records, signIn, test, toast } from './support';

const vi = catalog('vi');

// The editor reads the library under The Forge's Vietnamese name for it.
const images = (page: Page) => page.getByRole('table', { name: 'Thư viện ảnh', exact: true });

test('an editor browses, renames and deletes the images of the articles', async ({ page, run }) => {
    await signIn(page, 'editor');
    await page.goto('/admin/forge');
    await navigation(page, vi['layout.navigation']).getByRole('link', { name: 'Thư viện ảnh', exact: true }).click();
    await page.waitForURL('/admin/forge/media');
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Thư viện ảnh');

    // The largest first, then a search by name.
    await page.getByRole('button', { name: 'Dung lượng' }).click();
    await page.getByRole('textbox', { name: vi['table.search'], exact: true }).fill('crowd');
    await expect(records(images(page)), 'the search finds the crowd photo alone').toHaveCount(1);
    await expect(records(images(page)).first()).toContainText('hanoi-meetup-crowd.jpg');

    // A rename from the image's edit page, which the list then shows, and back to its seeded name.
    const rename = async (from: string, to: string) => {
        await page.goto(`/admin/forge/media/${from}/edit`);
        // The preview asks for the image by its name, which the save takes away.
        await expect(page.getByRole('main').locator('form img')).toHaveJSProperty('complete', true);
        await page.getByLabel('Tên tệp', { exact: true }).fill(to);
        await page.getByRole('button', { name: vi['resources.form.save'], exact: true }).click();
        const saved = vi['resources.notifications.saved'].replace(':label', 'ảnh');
        await toast(page, saved, vi['notifications.heading']).first().waitFor();
    };
    await rename('hanoi-meetup-crowd.jpg', `hanoi-meetup-crowd-${run}.jpg`);
    await page.goto(`/admin/forge/media?search=${run}`);
    await expect(records(images(page)).first()).toContainText(`hanoi-meetup-crowd-${run}.jpg`);
    await rename(`hanoi-meetup-crowd-${run}.jpg`, 'hanoi-meetup-crowd.jpg');

    // Delete asks first; cancelling keeps the photo.
    await page.goto('/admin/forge/media?search=crowd');
    await records(images(page)).first().getByRole('button', { name: vi['table.actions.open'] }).click();
    await page.getByRole('menuitem', { name: vi['actions.delete'] }).click();
    const confirm = page.getByRole('alertdialog');
    await expect(confirm.getByRole('button', { name: vi['actions.delete'] })).toBeVisible();
    await confirm.getByRole('button', { name: vi['actions.cancel'] }).click();
    await expect(records(images(page)), 'a cancelled delete keeps the photo').toHaveCount(1);
});

test("a writer gets the panel's 403 and no Media item", async ({ browser, errors }) => {
    const context = await browser.newContext();
    const page = await context.newPage();
    await signIn(page, 'author');
    await page.goto('/admin/forge');
    await expect(navigation(page).getByRole('link', { name: 'Media', exact: true })).toHaveCount(0);

    errors.allow(/403/);
    const response = await page.goto('/admin/forge/media');
    expect(response?.status()).toBe(403);
    await expect(page.getByRole('heading', { level: 1, name: 'No access' })).toBeVisible();
    await context.close();
});
