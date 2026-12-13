// The choice and joined controls as a browser lays them out: a venue's amenities are separate toggle buttons with the
// registry's gap; a post's stage is one joined row of buttons while the row fits its field, and once it doesn't its
// buttons part and wrap, never into one column, in both densities and in Vietnamese (P72, audit 11); and the venue's
// postal code and city are one control on one row, whose focus and invalid rings the row draws, which stacks into
// separate fields where its container is narrower than 20 rem. A required legend's mark is the colour of a required
// label's, and a disabled radio dims its label.
import type { Locator, Page } from '@playwright/test';
import { compactDensity, expect, logIn, test } from './support';

const box = async (locator: Locator) => (await locator.boundingBox())!;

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

/**
 * How a post's Stage lays its buttons out once it has settled: whether UI SDK's toggle group joins them, with no space
 * between them, how many rows they take, how many there are, and by how much the row ends past its field.
 */
async function stage(page: Page) {
    // The field's fieldset, named by its legend, holds the toggle group that its legend names too.
    const field = page.getByRole('group', { name: 'Stage' }).first();
    const read = () =>
        field.evaluate((fieldset) => {
            const group = fieldset.querySelector('[role="group"]')!;
            const buttons = [...group.querySelectorAll('button')];
            const end = fieldset.getBoundingClientRect().right;
            return {
                joined: group.getAttribute('data-spacing') === '0',
                rows: new Set(buttons.map((button) => Math.round(button.getBoundingClientRect().top))).size,
                count: buttons.length,
                past: Math.max(0, ...buttons.map((button) => button.getBoundingClientRect().right - end)),
            };
        });
    // The group parts or joins once its observer has measured the field's new width, and the page around it has
    // settled: joined, it is one row inside the field, and parted, it wraps.
    let last = '';
    await expect
        .poll(async () => {
            const now = await read();
            const same = JSON.stringify(now) === last;
            last = JSON.stringify(now);
            return same && (now.joined ? now.rows === 1 && now.past <= 1 : now.rows > 1);
        }, 'the stage settles into one joined row that fits, or parts and wraps')
        .toBe(true);
    return JSON.parse(last) as Awaited<ReturnType<typeof read>>;
}

test("a post's stage buttons join in one row while it fits, and part and wrap where it doesn't", async ({ browser }) => {
    for (const [email, density] of [
        ['test@example.com', 'comfortable'],
        ['test@example.com', 'compact'],
        // Minh Nguyen works in Vietnamese.
        ['editor@example.com', 'comfortable'],
    ] as const) {
        const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
        if (density === 'compact') await compactDensity(page);
        await logIn(page, email);
        await page.goto('/admin/forge/posts/create');
        for (const width of [1440, 1280, 1024, 390]) {
            const at = `at ${width} px, ${density}, as ${email}`;
            await page.setViewportSize({ width, height: 900 });
            const { joined, rows, count, past } = await stage(page);
            if (width === 1440) expect(joined, `the stage is one joined row ${at}`).toBe(true);
            if (width === 390 && density === 'comfortable') expect(joined, `the stage parts ${at}`).toBe(false);
            if (!joined) expect(rows, `the parted stage never stacks one button a row ${at}`).toBeLessThan(count);
            expect(past, `the stage stays inside its field ${at}`).toBeLessThanOrEqual(1);
        }
        await page.context().close();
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
