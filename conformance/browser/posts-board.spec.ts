// The posts' board, which the View button offers beside the list: the desk drags a post from one stage to the next,
// and a contributor hands their draft to review from the keyboard. A move that the board's rule refuses puts the card
// back and says why. Each scenario puts its post back in the stage that the seed gave it.
import type { Locator, Page } from '@playwright/test';
import { fill, recordWords, words } from './forge';
import { audit, expect, staff, test, toast } from './support';

const BOARD = '/admin/forge/posts?layout=board';

const stage = (page: Page, name: string) => page.getByRole('region', { name, exact: true });
const card = (column: Locator, title: string) => column.getByRole('listitem').filter({ hasText: title });
const total = (column: Locator) => column.getByRole('heading').locator('span').last();

const written = (page: Page) =>
    page.waitForResponse(
        (response) => response.request().method() === 'PATCH' && response.url().endsWith('/columns/stage'),
    );

async function drag(page: Page, from: Locator, to: Locator) {
    await to.getByRole('listitem').first().scrollIntoViewIfNeeded();
    await from.scrollIntoViewIfNeeded();
    const [start, end] = [await from.boundingBox(), await to.boundingBox()];
    await page.mouse.move(start!.x + start!.width / 2, start!.y + start!.height / 2);
    await page.mouse.down();
    await page.mouse.move(end!.x + end!.width / 2, end!.y + 120, { steps: 12 });
    await page.mouse.up();
}

test.describe('the desk', () => {
    test.use({ storageState: staff('admin') });

    test('opens the board from View, drags a pitch to Draft and back, and finds it there after a reload', async ({
        page,
    }) => {
        await page.goto('/admin/forge/posts');
        await page.getByRole('button', { name: 'View', exact: true }).click();
        await page.getByRole('button', { name: 'Board', exact: true }).click();
        await expect(page).toHaveURL(/layout=board/);
        await page.keyboard.press('Escape');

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

    test('loads more of a column as it scrolls', async ({ page }) => {
        await page.goto(`${BOARD}&per_page=10`);
        const ready = stage(page, 'Ready');
        await expect(ready.getByRole('listitem')).toHaveCount(10);
        const all = await total(ready).innerText();
        await ready.getByRole('listitem').last().scrollIntoViewIfNeeded();
        await expect(ready.getByRole('listitem')).toHaveCount(20);
        await expect(total(ready)).toHaveText(all);
    });
});

test.describe('a contributor', () => {
    test.use({ storageState: staff('contributor') });

    test('moves their draft from the keyboard, and reads why it goes back from Ready', async ({ page, errors }) => {
        errors.allow(/status of 403/);
        const said = words('vi');
        const records = recordWords('vi');
        await page.goto(BOARD);
        const drafts = stage(page, records['posts.stages.draft']);
        const ready = stage(page, records['posts.stages.ready']);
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
        const refused = written(page);
        await page.keyboard.press('Space');
        expect((await refused).status()).toBe(403);
        const region = said['notifications.heading'];
        await expect(toast(page, records['refusals.editors_review'], region)).toBeVisible();
        await expect(card(drafts, title)).toBeVisible();
        await expect(total(ready)).toHaveText(waiting);
    });
});
