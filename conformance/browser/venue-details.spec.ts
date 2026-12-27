// A venue's details, which the community team reads at the door in the order that it sets: the door code, the Wi-Fi,
// then who to call. An admin moves a row from the keyboard alone, or by clicks alone, hears where it went, saves and
// finds the order after a reload, then moves it back, which leaves the seed as it was.
import type { Page } from '@playwright/test';
import { expect, signIn, test, toast } from './support';

async function save(page: Page, dropped: string) {
    await expect(page.getByRole('alert').filter({ hasText: dropped })).toBeAttached();
    await page.getByRole('button', { name: 'Save changes', exact: true }).click();
    await expect(toast(page, 'Venue saved')).toBeVisible();
}

async function move(page: Page, label: string, key: 'ArrowUp' | 'ArrowDown', dropped: string) {
    const handle = page.getByRole('button', { name: `Reorder ${label}`, exact: true });
    await handle.focus();
    await page.keyboard.press('Space');
    await page.keyboard.press(key);
    await page.keyboard.press('Space');
    await expect(handle, 'the handle keeps the focus').toBeFocused();
    await save(page, dropped);
}

test("a venue's details keep the order that the keyboard gives them", async ({ page }) => {
    await signIn(page, 'admin');
    await page.goto('/admin/forge/venues/1/edit');
    const keys = page.getByRole('textbox', { name: /^Detail \d+$/ });
    const order = () => keys.evaluateAll((inputs) => inputs.map((input) => (input as HTMLInputElement).value));
    await expect.poll(order, 'the door code comes first').toEqual(['Door code', 'Wi-Fi', 'Contact']);
    await expect(page.getByRole('button', { name: 'Reorder Contact', exact: true })).toHaveAccessibleDescription(
        /Press Space or Enter to pick it up/,
    );

    await move(page, 'Contact', 'ArrowUp', 'Dropped Contact at position 2 of 3');
    await page.reload();
    await expect.poll(order, 'the save keeps the order').toEqual(['Door code', 'Contact', 'Wi-Fi']);

    await move(page, 'Contact', 'ArrowDown', 'Dropped Contact at position 3 of 3');
    await page.reload();
    await expect.poll(order).toEqual(['Door code', 'Wi-Fi', 'Contact']);
});

test("a venue's details move by clicks alone", async ({ page }) => {
    await signIn(page, 'admin');
    await page.goto('/admin/forge/venues/1/edit');
    const keys = page.getByRole('textbox', { name: /^Detail \d+$/ });
    const order = () => keys.evaluateAll((inputs) => inputs.map((input) => (input as HTMLInputElement).value));
    const button = (name: string) => page.getByRole('button', { name, exact: true });
    await expect.poll(order).toEqual(['Door code', 'Wi-Fi', 'Contact']);
    await expect(button('Move Contact down'), 'it is the last').toBeDisabled();

    await button('Move Contact up').click();
    await expect(button('Move Contact up'), 'the button keeps the focus').toBeFocused();
    await save(page, 'Dropped Contact at position 2 of 3');
    await page.reload();
    await expect.poll(order, 'the save keeps the order').toEqual(['Door code', 'Contact', 'Wi-Fi']);

    await button('Move Contact down').click();
    await save(page, 'Dropped Contact at position 3 of 3');
    await page.reload();
    await expect.poll(order).toEqual(['Door code', 'Wi-Fi', 'Contact']);
});
