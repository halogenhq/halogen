// The Media library, a resource over the record store of the rich editor's folder: an editor opens it from the
// Newsroom desk, finds the seeded photos of the Hanoi write-up by size and by name, renames one from its edit page and
// back, and sees Delete ask first, while a writer gets the panel's 403. It leaves the seeded images as it found them.
import type { Page } from '@playwright/test';

import { expect, logIn, navigation, records, test, toast } from './support';

const images = (page: Page) => page.getByRole('table', { name: 'Images', exact: true });

test('an editor browses, renames and deletes the images of the articles', async ({ page, run }) => {
    await logIn(page, 'editor@example.com');
    await page.goto('/admin/forge');
    await navigation(page).getByRole('link', { name: 'Media', exact: true }).click();
    await page.waitForURL('/admin/forge/media');
    await expect(page.getByRole('heading', { level: 1 })).toHaveText('Images');

    // The largest first, then a search by name.
    await page.getByRole('button', { name: 'Size' }).click();
    await page.getByRole('searchbox').fill('crowd');
    await expect(records(images(page)), 'the search finds the crowd photo alone').toHaveCount(1);
    await expect(records(images(page)).first()).toContainText('hanoi-meetup-crowd.jpg');

    // A rename from the image's edit page, which the list then shows, and back to its seeded name.
    const rename = async (from: string, to: string) => {
        await page.goto(`/admin/forge/media/${from}/edit`);
        await page.getByLabel('File name', { exact: true }).fill(to);
        await page.getByRole('button', { name: 'Save changes', exact: true }).click();
        await toast(page, 'Saved.').first().waitFor();
    };
    await rename('hanoi-meetup-crowd.jpg', `hanoi-meetup-crowd-${run}.jpg`);
    await page.goto(`/admin/forge/media?search=${run}`);
    await expect(records(images(page)).first()).toContainText(`hanoi-meetup-crowd-${run}.jpg`);
    await rename(`hanoi-meetup-crowd-${run}.jpg`, 'hanoi-meetup-crowd.jpg');

    // Delete asks first; cancelling keeps the photo.
    await page.goto('/admin/forge/media?search=crowd');
    await records(images(page)).first().getByRole('button', { name: 'Open actions' }).click();
    await page.getByRole('menuitem', { name: 'Delete' }).click();
    const confirm = page.getByRole('alertdialog');
    await expect(confirm.getByRole('button', { name: 'Delete' })).toBeVisible();
    await confirm.getByRole('button', { name: 'Cancel' }).click();
    await expect(records(images(page)), 'a cancelled delete keeps the photo').toHaveCount(1);
});

test("a writer gets the panel's 403 and no Media item", async ({ browser, errors }) => {
    const context = await browser.newContext();
    const page = await context.newPage();
    await logIn(page, 'author@example.com');
    await page.goto('/admin/forge');
    await expect(navigation(page).getByRole('link', { name: 'Media', exact: true })).toHaveCount(0);

    errors.allow(/403/);
    const response = await page.goto('/admin/forge/media');
    expect(response?.status()).toBe(403);
    await expect(page.getByRole('heading', { level: 1, name: 'Forbidden' })).toBeVisible();
    await context.close();
});
