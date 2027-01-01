// Joined controls as a browser lays them out: a meetup's kind is one joined row of buttons while the row fits its field,
// and once it doesn't its buttons part and wrap, in both densities and in Vietnamese; and the venue's postal code and
// city stand on one row, which stacks where its container is narrower than 20 rem.
import type { Locator, Page } from '@playwright/test';
import { compactDensity, expect, signIn, sessionFile, test } from './support';

const box = async (locator: Locator) => (await locator.boundingBox())!;

async function venueForm(page: Page) {
    await signIn(page, 'admin');
    await page.goto('/admin/forge/venues/1/edit');
}

test("a venue's postal code and city share one row while it fits", async ({ page }) => {
    await venueForm(page);
    // The group holds one row from 20 rem, which the venue's form gives it on most phones, and stacks on the narrowest.
    for (const width of [1440, 1280, 1024, 390]) {
        await page.setViewportSize({ width, height: 900 });
        // What stands above may still settle at the new width between the two reads.
        await expect(async () => {
            const postal = await box(page.getByRole('textbox', { name: 'Postal code' }));
            const city = await box(page.getByRole('combobox', { name: 'City' }));
            expect(city.y, `the city sits beside the postal code at ${width}`).toBeLessThan(postal.y + postal.height);
            expect(Math.round(city.x), `and after it at ${width}`).toBeGreaterThanOrEqual(
                Math.round(postal.x + postal.width) - 1,
            );
        }).toPass({ timeout: 5000 });
    }
    await page.setViewportSize({ width: 320, height: 900 });
    await expect(async () => {
        const postal = await box(page.getByRole('textbox', { name: 'Postal code' }));
        const city = await box(page.getByRole('combobox', { name: 'City' }));
        expect(city.y, 'the city stacks under the postal code at 320').toBeGreaterThanOrEqual(postal.y + postal.height);
    }).toPass({ timeout: 5000 });
});

// How a meetup's Kind lays its buttons out once it has settled. UI SDK's toggle group joins its buttons with no space
// between them, and its fieldset, named by its legend in the user's language, holds it.
async function kind(page: Page, label: string) {
    const field = page.getByRole('group', { name: label }).first();
    const read = () =>
        field.evaluate((fieldset) => {
            const group = fieldset.querySelector('[role="group"]')!;
            const buttons = [...group.querySelectorAll('button')];
            const end = fieldset.getBoundingClientRect().right;
            return {
                joined: group.getAttribute('data-spacing') === '0',
                rowWidth: group.scrollWidth,
                fieldWidth: fieldset.clientWidth,
                rows: new Set(buttons.map((button) => Math.round(button.getBoundingClientRect().top))).size,
                past: Math.max(0, ...buttons.map((button) => button.getBoundingClientRect().right - end)),
            };
        });
    // The group parts or joins once its observer has measured the field's new width, which it does with the next frame
    // that the browser draws, and the page around it has settled: joined, it is one row inside the field, and parted,
    // it wraps.
    await page.evaluate(() => new Promise((drawn) => requestAnimationFrame(() => setTimeout(drawn))));
    let last = '';
    await expect
        .poll(async () => {
            const now = await read();
            const same = JSON.stringify(now) === last;
            last = JSON.stringify(now);
            return same && (now.joined ? now.rows === 1 && now.past <= 1 : now.rows > 1);
        }, 'the kind settles into one joined row that fits, or parts and wraps')
        .toBe(true);
    return JSON.parse(last) as Awaited<ReturnType<typeof read>>;
}

test("a meetup's kind buttons join in one row while it fits, and part and wrap where it doesn't", async ({ browser }) => {
    for (const [role, density] of [
        ['admin', 'comfortable'],
        ['admin', 'compact'],
        // Minh Nguyen works in Vietnamese, whose kinds are longer.
        ['editor', 'comfortable'],
    ] as const) {
        const label = role === 'editor' ? 'Loại' : 'Kind';
        const page = await (
            await browser.newContext({ viewport: { width: 1440, height: 900 }, storageState: sessionFile(role) })
        ).newPage();
        if (density === 'compact') await compactDensity(page);
        await page.goto('/admin/forge/meetups/create');
        // The buttons come with the field's chunk.
        await expect(page.getByRole('group', { name: label }).first().getByRole('button').first()).toBeVisible();
        let joinedWidth = Infinity;
        for (const width of [1440, 1280, 1024, 390, 320]) {
            const at = `at ${width} px, ${density}, as the ${role}`;
            await page.setViewportSize({ width, height: 900 });
            const { joined, past, rowWidth, fieldWidth } = await kind(page, label);
            if (width === 1440) expect(joined, `the kind is one joined row ${at}`).toBe(true);
            if (joined) joinedWidth = Math.min(joinedWidth, rowWidth);
            if (fieldWidth >= joinedWidth) expect(joined, `the kind joins when it fits ${at}`).toBe(true);
            expect(past, `the kind stays inside its field ${at}`).toBeLessThanOrEqual(1);
        }
        await page.context().close();
    }
});
