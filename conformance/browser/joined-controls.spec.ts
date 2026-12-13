// The choice and joined controls as a browser lays them out: a venue's amenities are separate toggle buttons with the
// registry's gap, a post's stage is one joined group that never breaks onto a second row, and the venue's postal code
// and city are one control on one row, whose focus and invalid rings the row draws, which stacks into separate fields
// where its container is narrower than 20 rem. A required legend's mark is the colour of a required label's, and a
// disabled radio dims its label.
import type { Locator, Page } from '@playwright/test';
import { expect, logIn, test } from './support';

const box = async (locator: Locator) => (await locator.boundingBox())!;

/** The buttons' rows: each distinct top, rounded. */
const rows = async (buttons: Locator) =>
    new Set(await buttons.evaluateAll((all) => all.map((button) => Math.round(button.getBoundingClientRect().top))))
        .size;

async function venueForm(page: Page) {
    await logIn(page);
    await page.goto('/admin/forge/venues/1/edit');
}

test("a venue's amenities keep their gap, and its postal code and city share one row and one ring", async ({
    page,
}) => {
    await venueForm(page);
    const amenities = page.getByRole('group', { name: 'Amenities' }).last();
    expect(
        await amenities.evaluate((group) => getComputedStyle(group).columnGap),
        'separate buttons keep the toggle group gap',
    ).toBe('8px');

    // The group holds one row from 20 rem; the venue's form gives it that from 1280 px, and stacks it below.
    for (const width of [1440, 1280]) {
        await page.setViewportSize({ width, height: 900 });
        const postal = await box(page.getByRole('textbox', { name: 'Postal code' }));
        const city = await box(page.getByRole('combobox', { name: 'City' }));
        expect(Math.round(city.y), `the city sits beside the postal code at ${width}`).toBe(Math.round(postal.y));
        expect(city.width, `the city keeps its two columns at ${width}`).toBeGreaterThan(postal.width);
    }
    for (const width of [1024, 390]) {
        await page.setViewportSize({ width, height: 900 });
        const postal = await box(page.getByRole('textbox', { name: 'Postal code' }));
        const city = await box(page.getByRole('combobox', { name: 'City' }));
        expect(city.y, `the city stacks under the postal code at ${width}`).toBeGreaterThan(postal.y + postal.height);
    }

    await page.setViewportSize({ width: 1440, height: 900 });
    const postalCode = page.getByRole('textbox', { name: 'Postal code' });
    await postalCode.focus();
    await page.keyboard.press('Tab');
    await page.keyboard.press('Shift+Tab');
    const shadows = await postalCode.evaluate((input) => ({
        control: getComputedStyle(input).boxShadow,
        row: getComputedStyle(input.closest('[data-slot="grid"]')!).boxShadow,
    }));
    expect(shadows.control, "the control draws no ring that the row's neighbour would cover").toBe('none');
    expect(shadows.row, 'the row draws the focus ring').not.toBe('none');
});

test("a post's joined stage buttons stay on one row or stack, never wrap", async ({ page }) => {
    await logIn(page);
    for (const width of [1440, 1024, 390]) {
        await page.setViewportSize({ width, height: 900 });
        await page.goto('/admin/forge/posts/create');
        const buttons = page.getByRole('group', { name: 'Stage' }).last().getByRole('button');
        const count = await buttons.count();
        const lines = await rows(buttons);
        expect([1, count], `the stage is one row or one column at ${width}`).toContain(lines);
    }
});

test("a required legend's mark matches a label's, and a disabled radio dims its label", async ({ page }) => {
    await logIn(page);
    // The asterisk sits beside a label in the label's row, and inside a legend.
    const colour = (locator: Locator) =>
        locator.evaluate((text) => getComputedStyle(text.parentElement!.querySelector('[aria-hidden="true"]')!).color);
    await page.goto('/admin/forge/posts/create');
    const title = page.getByText('Title', { exact: true });
    await expect.poll(() => colour(title)).not.toBe('');
    const label = await colour(title);

    await page.goto('/admin/forge/issues/6/edit');
    await page.getByRole('navigation', { name: 'Steps' }).getByRole('button', { name: /^Schedule/ }).click();
    await expect.poll(() => colour(page.getByText(/^Track opens/)), "the legend's asterisk is a label's colour").toBe(label);
    const sent = page.getByText('Sent', { exact: true });
    await expect(sent, 'the disabled option dims').toHaveCSS('opacity', '0.5');
});
