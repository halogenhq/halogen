// The meetups' calendar, which the toolbar offers beside the list: an organiser drags a meetup to another day of
// its week and back, moves it and makes it longer from the keyboard, and selects a day to plan one. The meetup ends
// each scenario where the seed put it.
import type { Locator, Page } from '@playwright/test';
import { audit, expect, signIn, staff, test } from './support';

const TITLE = 'WebAssembly beyond the browser';

// The seed plans the meetup six days ahead, at 18:00 in Hanoi, which is 11:00 UTC on the same day.
const planned = () => new Date(Date.now() + 6 * 86_400_000).toISOString().slice(0, 10);

// Another day of the meetup's week, whichever day the week starts on.
function another(day: string): string {
    const at = new Date(`${day}T00:00:00Z`);
    at.setUTCDate(at.getUTCDate() + (at.getUTCDay() === 3 ? 1 : 3 - at.getUTCDay()));
    return at.toISOString().slice(0, 10);
}

const meetup = (page: Page) => page.getByRole('main').locator('[data-event]').filter({ hasText: TITLE });
const day = (page: Page, date: string) => page.locator(`[data-date="${date}"]`).first();

const written = (page: Page, column: string) =>
    page.waitForResponse(
        (response) => response.request().method() === 'PATCH' && response.url().endsWith(`/columns/${column}`),
    );

async function middle(locator: Locator) {
    await locator.scrollIntoViewIfNeeded();
    const box = (await locator.boundingBox())!;
    return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
}

async function drag(page: Page, event: Locator, target: Locator) {
    // Scrolling to the target moves the event, so its place is read last.
    await target.scrollIntoViewIfNeeded();
    const [from, to] = [await middle(event), await middle(target)];
    await page.mouse.move(from.x, from.y);
    await page.mouse.down();
    await page.mouse.move(from.x + 4, from.y + 4, { steps: 3 });
    await page.mouse.move(to.x, to.y, { steps: 12 });
    await page.mouse.up();
}

// Whether the meetup shows in the day's column.
const isOn = async (page: Page, date: string) => {
    const [cell, event] = [await day(page, date).boundingBox(), await meetup(page).boundingBox()];
    return !!cell && !!event && event.x >= cell.x - 1 && event.x < cell.x + cell.width;
};

test.describe('an organiser', () => {
    test.use({ storageState: staff('admin') });

    test('opens the calendar from the toolbar, drags a meetup to another day and back', async ({ page }) => {
        const date = planned();
        await page.goto('/admin/forge/meetups');
        await page.getByRole('button', { name: 'Calendar', exact: true }).click();
        await expect(page).toHaveURL(/layout=calendar/);

        await page.goto(`/admin/forge/meetups?layout=calendar&date=${date}`);
        await expect(meetup(page)).toBeVisible();
        expect(await isOn(page, date)).toBe(true);

        let saved = written(page, 'starts_at');
        await drag(page, meetup(page), day(page, another(date)));
        await saved;
        await page.reload();
        await expect(meetup(page)).toBeVisible();
        expect(await isOn(page, another(date)), 'the meetup keeps its new day').toBe(true);

        saved = written(page, 'starts_at');
        await drag(page, meetup(page), day(page, date));
        await saved;
        await expect.poll(() => isOn(page, date)).toBe(true);
        await audit(page, "the meetups' calendar");
    });

    test('moves a meetup from the keyboard, where it keeps the focus', async ({ page }) => {
        const date = planned();
        await page.goto(`/admin/forge/meetups?layout=calendar&calendar=week&date=${date}`);
        await meetup(page).focus();
        await page.keyboard.press('Space');
        await page.keyboard.press('ArrowDown');
        await page.keyboard.press('Escape');
        await expect(meetup(page)).toBeFocused();

        let saved = written(page, 'ends_at');
        await page.keyboard.press('Space');
        await page.keyboard.press('Shift+ArrowDown');
        await page.keyboard.press('Space');
        expect((await saved).request().postDataJSON().value).toBe(`${date}T14:15:00.000Z`);
        await expect(meetup(page)).toBeFocused();

        saved = written(page, 'ends_at');
        await page.keyboard.press('Space');
        await page.keyboard.press('Shift+ArrowUp');
        await page.keyboard.press('Enter');
        expect((await saved).request().postDataJSON().value).toBe(`${date}T14:00:00.000Z`);
    });

    test('selects a day to plan a meetup on it', async ({ page }) => {
        const date = another(planned());
        await page.goto(`/admin/forge/meetups?layout=calendar&date=${date}`);
        await expect(meetup(page)).toBeVisible();
        const { x, y } = await middle(day(page, date));
        await page.mouse.click(x, y);
        await page.waitForURL(/\/meetups\/create\?/);
        const filled = new URL(page.url()).searchParams;
        expect(filled.get('fill[starts_at]')).toBe(`${date}T02:00:00.000Z`);
        expect(filled.get('fill[ends_at]')).toBe(`${date}T03:00:00.000Z`);
    });

    test('opens on the agenda on a phone, until the organiser chooses the month', async ({ page }) => {
        await page.setViewportSize({ width: 390, height: 844 });
        await page.goto('/admin/forge/meetups?layout=calendar');
        const views = page.getByRole('group', { name: 'View', exact: true });
        const pressed = views.getByRole('button', { pressed: true });
        await expect(pressed).toHaveText('Agenda');
        await expect(page.getByText('Select page'), 'an event takes no selection').toHaveCount(0);
        await page.getByRole('button', { name: 'Next', exact: true }).click();
        await page.waitForURL(/date=/);
        await expect(pressed, 'and stays on it from month to month').toHaveText('Agenda');
        await views.getByRole('button', { name: 'Month' }).click();
        await page.waitForURL(/calendar=month/);
        await expect(pressed).toHaveText('Month');
        await page.getByRole('button', { name: 'Next', exact: true }).click();
        await expect(page).toHaveURL(/calendar=month/);
        await expect(pressed).toHaveText('Month');
    });

    test('tells the open view apart in forced colours', async ({ page }) => {
        await page.emulateMedia({ forcedColors: 'active' });
        await page.goto('/admin/forge/meetups?layout=calendar');
        const views = page.getByRole('group', { name: 'View', exact: true });
        const outline = (view: string) =>
            views.getByRole('button', { name: view }).evaluate((button) => getComputedStyle(button).outlineStyle);
        expect(await outline('Month')).toBe('solid');
        expect(await outline('Week')).toBe('none');
    });
});

test("a filter's chips stand on the toolbar's own line where they fit, before the views and the layouts", async ({ page }) => {
    await signIn(page, 'admin');
    await page.goto('/admin/forge/meetups');
    await page.waitForLoadState('networkidle');
    const middle = async (locator: Locator) => {
        const box = (await locator.boundingBox())!;
        return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
    };
    const search = page.getByRole('textbox', { name: 'Search', exact: true });
    const reset = page.getByRole('main').getByRole('button', { name: 'Reset', exact: true });
    const views = page.getByRole('main').getByRole('button', { name: 'Views', exact: true });

    await page.setViewportSize({ width: 1440, height: 900 });
    await expect.poll(async () => Math.abs((await middle(reset)).y - (await middle(search)).y)).toBeLessThan(2);
    expect((await middle(views)).x).toBeGreaterThan((await middle(reset)).x);

    await page.setViewportSize({ width: 800, height: 900 });
    await expect.poll(async () => (await middle(reset)).y - (await middle(search)).y).toBeGreaterThan(20);
    await expect.poll(async () => Math.abs((await middle(views)).y - (await middle(search)).y)).toBeLessThan(2);
});
