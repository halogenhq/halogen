// The posts' board, which the toolbar offers beside the list: the desk drags a post from one stage to the next and moves
// along the cards with the arrow keys, on one tab stop, and a contributor hands their draft to review from the keyboard. A move that the board's rule refuses puts the card
// back and says why. Each scenario puts its post back in the stage that the seed gave it.
import type { Locator, Page } from '@playwright/test';
import { fill, translated, words } from './forge';
import { audit, expect, staff, test, toast } from './support';

const BOARD = '/admin/forge/posts?layout=board';
// The seed's posts of one headline, apart from the drafts that other scenarios leave above them.
const HEADLINE = 'search=The case for';
const CASES = `${BOARD}&${HEADLINE}`;

const stage = (page: Page, name: string) => page.getByRole('region', { name, exact: true });
const card = (column: Locator, title: string) => column.getByRole('row', { name: title, exact: true });
const total = (column: Locator) => column.getByRole('heading').locator('span').last();

// The page that the save's redirect leads to, which moves the card for good. A move before it takes the focus with it.
const written = (page: Page) =>
    page.waitForResponse((response) => {
        const save = response.request().redirectedFrom();
        return save?.method() === 'PATCH' && save.url().endsWith('/columns/stage');
    });

const answered = (page: Page) =>
    page.waitForResponse(
        (response) => response.request().method() === 'PATCH' && response.url().endsWith('/columns/stage'),
    );

// Up to the release, 120 px down the column that it enters.
async function carry(page: Page, from: Locator, to: Locator) {
    await to.getByRole('heading').scrollIntoViewIfNeeded();
    await from.scrollIntoViewIfNeeded();
    const [start, end] = [await from.boundingBox(), await to.boundingBox()];
    await page.mouse.move(start!.x + start!.width / 2, start!.y + start!.height / 2);
    await page.mouse.down();
    await page.mouse.move(end!.x + end!.width / 2, end!.y + 120, { steps: 12 });
}

async function drag(page: Page, from: Locator, to: Locator) {
    await carry(page, from, to);
    await page.mouse.up();
}

// Releases over the card's title in its new place, whose link a click there opens.
async function dragOntoTitle(page: Page, from: Locator, to: Locator, title: string) {
    await carry(page, from, to);
    const link = card(to, title).getByRole('link', { name: title, exact: true });
    // The card makes way for the pointer once more as it comes up to the title.
    for (let step = 0; step < 2; step++) {
        const place = (await link.boundingBox())!;
        await page.mouse.move(place.x + 20, place.y + 10, { steps: 4 });
    }
    await page.mouse.up();
}

test.describe('the desk', () => {
    test.use({ storageState: staff('admin') });

    test('opens the board from the toolbar, drags a pitch to Draft and back, and finds it there after a reload', async ({
        page,
    }) => {
        await page.goto(`/admin/forge/posts?${HEADLINE}`);
        await page.getByRole('button', { name: 'Board', exact: true }).click();
        await expect(page).toHaveURL(/layout=board/);

        const pitches = stage(page, 'Pitch');
        const drafts = stage(page, 'Draft');
        await expect(total(pitches)).toBeVisible();
        const [pitched, drafted] = [Number(await total(pitches).innerText()), Number(await total(drafts).innerText())];
        const title = 'The case for TypeScript 6';

        let saved = written(page);
        await drag(page, card(pitches, title), drafts);
        await saved;
        expect(await page.evaluate(() => getSelection()!.toString()), 'the drag selects no text').toBe('');
        await expect(card(drafts, title)).toBeVisible();
        await expect(total(drafts)).toHaveText(String(drafted + 1));
        await page.reload();
        await expect(card(drafts, title)).toBeVisible();
        await expect(total(pitches)).toHaveText(String(pitched - 1));

        saved = written(page);
        await drag(page, card(drafts, title), pitches);
        await saved;
        await expect(total(pitches)).toHaveText(String(pitched));
        // Without the toast, which would cover a card's link in part.
        await page.reload();
        await expect(card(pitches, title)).toBeVisible();
        await audit(page, "the posts' board");
    });

    test('stays on the board as a card drops with its title under the pointer', async ({ page }) => {
        await page.goto(CASES);
        const [pitches, drafts] = [stage(page, 'Pitch'), stage(page, 'Draft')];
        const title = 'The case for TypeScript 6';
        for (const [from, to] of [
            [pitches, drafts],
            [drafts, pitches],
        ]) {
            const saved = written(page);
            await dragOntoTitle(page, card(from, title), to, title);
            await saved;
            await page.waitForLoadState('networkidle');
            await expect(page).toHaveURL(/layout=board/);
            await expect(card(to, title)).toBeVisible();
        }
    });

    test("moves a card from its menu, and selects the board's cards from one of them", async ({ page }) => {
        await page.goto(CASES);
        const [pitches, drafts] = [stage(page, 'Pitch'), stage(page, 'Draft')];
        const title = 'The case for TypeScript 6';
        for (const [from, to, name] of [
            [pitches, drafts, 'Draft'],
            [drafts, pitches, 'Pitch'],
        ] as const) {
            const saved = written(page);
            await card(from, title)
                .getByRole('button', { name: `Open actions for ${title}` })
                .press('Enter');
            await page.getByRole('menuitem', { name: 'Move to' }).press('ArrowRight');
            await page.getByRole('menuitemradio', { name }).press('Enter');
            await saved;
            await expect(card(to, title).getByRole('button', { name: `Open actions for ${title}` })).toBeFocused();
        }

        // With more posts than the board's columns show, the bar offers them all.
        await page.goto(`${BOARD}&per_page=10`);
        await pitches.getByRole('row').first().getByRole('checkbox').click();
        const bar = page.getByRole('region', { name: /^Selected/ });
        await bar.getByRole('button', { name: /^Select the/ }).click();
        await expect(bar.getByRole('button', { name: /^Select all/ })).toBeVisible();
        await page.keyboard.press('Escape');
        await expect(bar).toBeHidden();
    });

    test('moves along the cards with the arrow keys, on one tab stop', async ({ page }) => {
        await page.goto(BOARD);
        const [pitches, drafts] = [stage(page, 'Pitch'), stage(page, 'Draft')];
        await expect(pitches.getByRole('row').first()).toBeVisible();
        await page.waitForLoadState('networkidle');
        const stops = await page
            .getByRole('gridcell')
            .getByRole('link')
            .or(page.getByRole('gridcell').getByRole('button'))
            .or(page.getByRole('gridcell').getByRole('checkbox'))
            .or(page.getByRole('row'))
            .evaluateAll((controls: HTMLElement[]) =>
                controls.filter(({ tabIndex }) => tabIndex >= 0).map((el) => el.closest('[role=row]')!.ariaLabel),
            );
        expect(new Set(stops).size, 'Tab reaches one card and what it holds').toBe(1);

        await pitches.getByRole('row').first().getByRole('link').first().focus();
        await page.keyboard.press('ArrowDown');
        await expect(pitches.getByRole('row').nth(1), '↓ moves on from a link in a card').toBeFocused();
        await expect(pitches.getByRole('row').nth(1), 'the focus shows').not.toHaveCSS('outline-style', 'none');
        await page.keyboard.press('Home');
        await page.keyboard.press('ArrowRight');
        await expect(drafts.getByRole('row').first()).toBeFocused();
        await page.keyboard.press('ArrowLeft');
        await expect(pitches.getByRole('row').first()).toBeFocused();
        await page.keyboard.press('x');
        await expect(pitches.getByRole('row', { selected: true })).toHaveCount(1);
        await page.keyboard.press('Space');
        await expect(pitches.getByRole('row', { selected: true })).toHaveCount(0);

        const focused = await pitches.getByRole('row').first().getAttribute('aria-label');
        await page.keyboard.press('Tab');
        await expect(pitches.getByRole('link', { name: focused!, exact: true })).toBeFocused();
        await page.keyboard.press('Shift+Tab');
        await page.keyboard.press('Shift+Slash');
        const sheet = page.getByRole('dialog', { name: 'Keyboard shortcuts' });
        await expect(sheet.getByRole('region', { name: 'Cards of the board' })).toBeVisible();
        await page.keyboard.press('Escape');
        await expect(pitches.getByRole('row').first()).toBeFocused();
        await audit(page, 'the board with a card in focus');
        await page.keyboard.press('Alt+Shift+KeyP');
        await expect(page.getByRole('dialog'), "an action's keys run on the card in focus").toBeVisible();
        await page.keyboard.press('Escape');
        await expect(pitches.getByRole('row').first()).toBeFocused();
        await page.keyboard.press('Enter');
        await expect(page.getByRole('heading', { level: 1 })).toContainText(focused!);
    });

    test('leaves out the columns that the filter of its value leaves out', async ({ page }) => {
        // Its subject's drafts, whose next one takes the moved one's place.
        const subject = `${BOARD}&search=zero-downtime`;
        await page.goto(`${subject}&filter[stage][]=draft`);
        await expect(stage(page, 'Draft')).toBeVisible();
        await expect(stage(page, 'Pitch')).toBeHidden();

        const title = 'The case for zero-downtime deploys';
        const moveTo = async (from: string, to: string) => {
            const saved = written(page);
            await card(stage(page, from), title)
                .getByRole('button', { name: `Open actions for ${title}` })
                .click();
            await page.getByRole('menuitem', { name: 'Move to' }).click();
            await page.getByRole('menuitemradio', { name: to }).click();
            await saved;
        };
        const drafts = stage(page, 'Draft').getByRole('row');
        const place = (await drafts.allInnerTexts()).findIndex((text) => text.includes(title));
        try {
            await moveTo('Draft', 'In review');
            await expect(toast(page, `${title} moved to In review`)).toBeVisible();
            await expect(card(stage(page, 'Draft'), title)).toBeHidden();
            await expect(drafts.nth(place)).toBeFocused();
        } finally {
            await page.goto(subject);
            await expect(stage(page, 'Draft')).toBeVisible();
            if (await card(stage(page, 'In review'), title).isVisible()) await moveTo('In review', 'Draft');
        }
        await expect(card(stage(page, 'Draft'), title)).toBeVisible();
    });

    test("keeps a card's date clear of its writer as it makes room for the checkbox", async ({ page }) => {
        await page.goto(CASES);
        const ready = card(stage(page, 'Ready'), 'The case for query planning');
        const day = ready.getByRole('definition').last();
        await ready.scrollIntoViewIfNeeded();
        const rest = (await day.boundingBox())!.x;
        await ready.hover();
        await expect.poll(async () => rest - (await day.boundingBox())!.x, 'the date moves').toBeGreaterThanOrEqual(24);
        const facts = await ready.getByRole('definition').all();
        const boxes = await Promise.all(facts.map(async (fact) => (await fact.boundingBox())!));
        const [writer, moved] = boxes.slice(-2);
        const overlaps =
            writer.x + writer.width > moved.x && writer.y + writer.height > moved.y && moved.y + moved.height > writer.y;
        expect(overlaps).toBe(false);
    });

    test('loads more of a column as it scrolls', async ({ page }) => {
        await page.goto(`${BOARD}&per_page=10`);
        const ready = stage(page, 'Ready');
        await expect(ready.getByRole('row')).toHaveCount(10);
        const all = await total(ready).innerText();
        await ready.getByRole('row').last().scrollIntoViewIfNeeded();
        await expect(ready.getByRole('row')).toHaveCount(20);
        await expect(total(ready)).toHaveText(all);
    });
});

test.describe('a contributor', () => {
    test.use({ storageState: staff('contributor') });

    test('moves their draft from the keyboard, and reads why it goes back from Ready', async ({ page, errors }) => {
        errors.allow(/status of 403/);
        const said = words('vi');
        await page.goto(CASES);
        const drafts = stage(page, translated('vi', 'Draft'));
        const ready = stage(page, translated('vi', 'Ready'));
        const title = 'The case for zero-downtime deploys';
        const grip = card(drafts, title).getByRole('button', {
            name: fill(said['table.board.handle'], { label: title }),
            exact: true,
        });

        await expect(total(ready)).toBeVisible();
        const waiting = await total(ready).innerText();
        await grip.focus();
        await page.keyboard.press('Space');
        await page.keyboard.press('ArrowRight');
        await page.keyboard.press('ArrowRight');
        await expect(card(ready, title)).toBeVisible();
        const refused = answered(page);
        await page.keyboard.press('Space');
        expect((await refused).status()).toBe(403);
        const region = said['notifications.heading'];
        await expect(
            toast(page, translated('vi', "The editors review a post before it's ready"), region),
        ).toBeVisible();
        await expect(card(drafts, title)).toBeVisible();
        await expect(total(ready)).toHaveText(waiting);

        const refusedDrop = answered(page);
        await dragOntoTitle(page, card(drafts, title), ready, title);
        expect((await refusedDrop).status()).toBe(403);
        await expect(card(drafts, title)).toBeVisible();
        await page.waitForLoadState('networkidle');
        await expect(page).toHaveURL(/layout=board/);
    });
});

test.describe('a phone', () => {
    test.use({ storageState: staff('admin'), hasTouch: true, viewport: { width: 390, height: 844 } });

    test('moves a card from a sheet, where the columns take the place of the actions', async ({ page }) => {
        await page.goto(CASES);
        const [pitches, drafts] = [stage(page, 'Pitch'), stage(page, 'Draft')];
        const title = 'The case for TypeScript 6';
        for (const [from, to, name] of [
            [pitches, drafts, 'Draft'],
            [drafts, pitches, 'Pitch'],
        ] as const) {
            const saved = written(page);
            await card(from, title)
                .getByRole('button', { name: `Open actions for ${title}` })
                .tap();
            await page.getByRole('menuitem', { name: 'Move to' }).tap();
            await expect(page.getByRole('menuitem', { name: 'Delete' })).toBeHidden();
            await page.getByRole('menuitemradio', { name }).tap();
            await saved;
            await expect(card(to, title)).toBeVisible();
        }
    });

    test('scrolls to the last column as a finger holds a card at the edge', async ({ page, browserName }) => {
        test.skip(browserName !== 'chromium', "Only Chromium's protocol sends a finger's drag.");
        await page.goto(CASES);
        const grip = stage(page, 'Pitch')
            .getByRole('button', { name: /^Move / })
            .first();
        await grip.scrollIntoViewIfNeeded();
        const start = (await grip.boundingBox())!;
        const session = await page.context().newCDPSession(page);
        const touch = (type: 'touchStart' | 'touchMove' | 'touchCancel', x: number) =>
            session.send('Input.dispatchTouchEvent', {
                type,
                touchPoints: type === 'touchCancel' ? [] : [{ x, y: start.y + start.height / 2 }],
            });
        await touch('touchStart', start.x + start.width / 2);
        for (let x = start.x + 20; x < 380; x += 20) await touch('touchMove', x);
        await expect(stage(page, 'Ready').getByRole('heading')).toBeInViewport({ ratio: 1 });
        await touch('touchCancel', 0);
    });
});
