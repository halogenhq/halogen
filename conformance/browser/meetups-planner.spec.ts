// The meetups' planner, which the toolbar offers beside the calendar: an organiser drags a meetup to another evening
// and another venue at once and back, does the same from the keyboard, and selects a free evening to book. The meetup
// ends each scenario where the seed put it. The scenarios that only look attach what they saw to the report.
import type { Locator, Page, TestInfo } from '@playwright/test';
import { audit, expect, gotoRightToLeft, nextMeetup, staff, test } from './support';

const TITLE = 'WebAssembly beyond the browser';
const VENUE = { name: 'The Forge Loft', id: '1' };
const OTHER = { name: 'Saigon Assembly Hall', id: '2' };

// Another day of the meetup's week, whichever day the week starts on.
function another(day: string): string {
    const at = new Date(`${day}T00:00:00Z`);
    at.setUTCDate(at.getUTCDate() + (at.getUTCDay() === 3 ? 1 : 3 - at.getUTCDay()));
    return at.toISOString().slice(0, 10);
}

const week = (date: string) => `/admin/forge/meetups?layout=planner&planner=week&date=${date}`;
const meetup = (page: Page) => page.getByRole('main').locator('[data-event]').filter({ hasText: TITLE });

// The name of the meetup's card at a venue, which says what the card shows first.
const at = ({ name }: { name: string }) => new RegExp(`^${TITLE}, 6:00\\sPM – 9:00\\sPM, ${name}, `);

const written = (page: Page) =>
    page.waitForResponse(
        (response) => response.request().method() === 'PATCH' && response.url().endsWith('/columns/starts_at'),
    );

// What of a card is in sight: its start, and the end beside it where the card is wide enough.
const startOf = (page: Page) => meetup(page).getByText('6:00 PM', { exact: true });
const endOf = (page: Page) => meetup(page).getByText('– 9:00 PM');

const attach = async (info: TestInfo, name: string, page: Page) =>
    info.attach(name, { body: await page.screenshot(), contentType: 'image/png' });

async function middle(locator: Locator) {
    const box = (await locator.boundingBox())!;
    return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
}

// Where the day of `date` crosses the row of `venue`.
async function slot(page: Page, date: string, venue: string) {
    const day = await middle(page.getByRole('main').locator(`time[datetime="${date}"]`));
    const row = await middle(page.getByRole('main').getByText(venue, { exact: true }));
    return { x: day.x, y: row.y };
}

async function drag(page: Page, date: string, venue: string) {
    await page.getByRole('main').getByText(venue, { exact: true }).scrollIntoViewIfNeeded();
    const [from, to] = [await middle(meetup(page)), await slot(page, date, venue)];
    await page.mouse.move(from.x, from.y);
    await page.mouse.down();
    await page.mouse.move(from.x + 4, from.y + 4, { steps: 3 });
    await page.mouse.move(to.x, to.y, { steps: 12 });
    await page.mouse.up();
}

test.describe('an organiser', () => {
    test.use({ storageState: staff('admin'), viewport: { width: 1600, height: 1000 } });

    test('opens the planner from the toolbar, drags a meetup to another evening and venue, and back', async ({
        page,
    }) => {
        const date = nextMeetup();
        await page.goto('/admin/forge/meetups');
        await page.getByRole('button', { name: 'Planner', exact: true }).click();
        await expect(page).toHaveURL(/layout=planner/);
        await expect(page.getByRole('main').getByText(VENUE.name, { exact: true })).toBeVisible();

        await page.goto(week(date));
        await expect(meetup(page)).toHaveAccessibleName(at(VENUE));
        await expect(endOf(page)).toBeInViewport();
        let saved = written(page);
        await drag(page, another(date), OTHER.name);
        const { value, row } = (await saved).request().postDataJSON();
        expect([value.slice(0, 10), row]).toEqual([another(date), OTHER.id]);
        await page.reload();
        await expect(meetup(page)).toHaveAccessibleName(at(OTHER));

        saved = written(page);
        await drag(page, date, VENUE.name);
        expect((await saved).request().postDataJSON()).toMatchObject({ row: VENUE.id });
        await expect(meetup(page)).toHaveAccessibleName(at(VENUE));
        await audit(page, "the meetups' planner");
    });

    test('moves a meetup to another venue from the keyboard, where it keeps the focus', async ({ page }) => {
        await page.goto(week(nextMeetup()));
        await meetup(page).focus();
        await page.keyboard.press('Space');
        await page.keyboard.press('ArrowRight');
        await page.keyboard.press('Escape');
        await expect(meetup(page)).toBeFocused();

        // Other scenarios add venues of their own between the two.
        const names = page.getByRole('main').locator('.ec-row-head');
        for (const [from, venue] of [
            [VENUE, OTHER],
            [OTHER, VENUE],
        ]) {
            const venues = (await names.allTextContents()).map((name) => name.trim());
            const steps = venues.indexOf(venue.name) - venues.indexOf(from.name);
            const saved = written(page);
            await page.keyboard.press('Space');
            for (let step = 0; step < Math.abs(steps); step++)
                await page.keyboard.press(steps < 0 ? 'ArrowUp' : 'ArrowDown');
            await expect(meetup(page)).toHaveAccessibleName(at(venue));
            await page.keyboard.press('Enter');
            expect((await saved).request().postDataJSON()).toMatchObject({ row: venue.id });
            await expect(meetup(page)).toBeFocused();
        }
    });

    for (const colorScheme of ['light', 'dark'] as const)
        test(`reads a month in ${colorScheme} mode, on a wide screen and on a phone`, async ({ page }, info) => {
            await page.emulateMedia({ colorScheme });
            for (const [width, height] of [
                [1440, 900],
                [390, 844],
            ]) {
                await page.setViewportSize({ width, height });
                await page.goto(`/admin/forge/meetups?layout=planner&planner=month&date=${nextMeetup()}`);
                await meetup(page).scrollIntoViewIfNeeded();
                await expect(page.getByRole('main').getByText(VENUE.name, { exact: true })).toBeInViewport();
                expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(width);
                await expect(meetup(page)).toHaveText(`${TITLE} 6:00 PM`);
                await expect(meetup(page)).toHaveAccessibleName(at(VENUE));
                const name = page.getByRole('main').getByText(OTHER.name, { exact: true });
                expect(await name.evaluate((box) => box.scrollHeight - box.clientHeight), 'a name cut').toBeLessThan(2);
                await audit(page, `the planner at ${width} px in ${colorScheme} mode`);
                await attach(info, `${colorScheme}-${width}`, page);
            }
        });

    test("shows a meetup's start alone in a week without the room for its end", async ({ page }) => {
        await page.setViewportSize({ width: 390, height: 844 });
        await page.goto(week(nextMeetup()));
        await meetup(page).scrollIntoViewIfNeeded();
        await expect(startOf(page)).toBeInViewport();
        await expect(endOf(page)).not.toBeInViewport();
        await expect(meetup(page)).toHaveAccessibleName(at(VENUE));
    });

    test('has the venues at the right and the end of a meetup at its left in a right-to-left language', async ({
        page,
    }, info) => {
        await gotoRightToLeft(page, week(nextMeetup()));
        const card = await middle(meetup(page));
        const venue = page.getByRole('main').getByText(VENUE.name, { exact: true });
        expect((await middle(venue)).x).toBeGreaterThan(card.x);
        expect((await middle(startOf(page))).x, 'the start reads first').toBeLessThan((await middle(endOf(page))).x);
        await expect(meetup(page).getByText(TITLE, { exact: true })).toHaveCSS('direction', 'ltr');
        const end = page.locator('.ec-event').filter({ hasText: TITLE }).locator('.ec-resizer');
        expect((await middle(end)).x, 'the handle that moves the end').toBeLessThan(card.x);
        await attach(info, 'right-to-left', page);
    });

    test('selects an evening at a venue to plan a meetup on it', async ({ page }) => {
        const date = another(nextMeetup());
        await page.goto(week(date));
        await expect(meetup(page)).toBeVisible();
        const { x, y } = await slot(page, date, 'Marina Commons');
        await page.mouse.click(x, y);
        await page.waitForURL(/\/meetups\/create\?/);
        const filled = new URL(page.url()).searchParams;
        expect(filled.get('fill[starts_at]')).toBe(`${date}T02:00:00.000Z`);
        expect(filled.get('fill[venue_id]')).toBe('4');
    });
});
