// The Signature plugin on every renderer. A meetup's page shows who took the venue's room back, with the picture on white
// paper from a dark panel. The action on a page whose room isn't back takes the tablet to the caretaker, who signs with a
// pointer and accepts. Nothing is saved, since the other suites read the seed's meetups: the HTTP case hands a room back.
import { audit, expect, staff, test } from './support';

test.use({ storageState: staff('admin'), colorScheme: 'dark' });

test("a meetup's page shows the caretaker's signature", async ({ page }) => {
    await page.goto('/admin/forge/meetups/1');
    const entry = page.getByRole('main').locator('signature-entry');
    await expect(entry).toContainText('Quang Dinh');
    await expect(entry).toContainText('The room was returned in good order.');
    const picture = entry.getByRole('img', { name: 'Signature of Quang Dinh', exact: true });
    await picture.scrollIntoViewIfNeeded();
    await expect
        .poll(() => picture.evaluate((image: HTMLImageElement) => image.naturalWidth), {
            message: 'the signed link opens the picture',
        })
        .toBeGreaterThan(0);
    await expect(page.getByRole('button', { name: 'Hand back the room' }), 'the room is back').toHaveCount(0);
    await audit(page, "a meetup's page with a signature");
});

test('the caretaker signs on the tablet', async ({ page }) => {
    await page.goto('/admin/forge/meetups/3');
    await page.getByRole('button', { name: 'Hand back the room', exact: true }).click();
    const dialog = page.getByRole('dialog');
    await expect(dialog).toContainText('The room was returned in good order.');
    await dialog.getByRole('textbox', { name: 'Room accepted by' }).fill('Thanh Le');

    const box = dialog.getByRole('img', { name: 'Sign here', exact: true });
    await box.scrollIntoViewIfNeeded();
    const { x, y, width, height } = (await box.boundingBox())!;
    await page.mouse.move(x + width * 0.2, y + height * 0.6);
    await page.mouse.down();
    await page.mouse.move(x + width * 0.5, y + height * 0.3, { steps: 8 });
    await page.mouse.move(x + width * 0.8, y + height * 0.6, { steps: 8 });
    await page.mouse.up();
    await dialog.getByRole('button', { name: 'Accept', exact: true }).click();

    await expect(dialog.getByRole('img', { name: 'Signature of Thanh Le', exact: true })).toBeVisible();
    await expect(dialog.getByRole('button', { name: 'Sign again', exact: true })).toBeFocused();
    await audit(page, 'an accepted signature');
});
