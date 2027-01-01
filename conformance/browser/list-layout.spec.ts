// The lists as a browser lays them out, which jsdom can't: the filters beside a list stay in view as it scrolls; a date
// filter shows its whole dates in a narrow column; a phone's cards show their facts whole and keep their targets apart;
// and a short phone's sheet of filters keeps Close and Apply in reach. It changes no data.
import { expect, staff, test } from './support';

test.use({ storageState: staff('admin') });

test("no column shows past the pinned actions", async ({ page }) => {
    await page.setViewportSize({ width: 1024, height: 900 });
    await page.goto('/admin/forge/posts');
    await page.waitForLoadState('networkidle');
    const table = page.getByRole('table');
    const over = await table.evaluate((element) => {
        const box = element.parentElement!;
        box.scrollTo(120, 0);
        const edge = box.getBoundingClientRect().right;
        return [...element.querySelectorAll('[data-pin-edge="end"]')].map(
            (cell) => cell.getBoundingClientRect().right - edge,
        );
    });
    expect(over.length).toBeGreaterThan(1);
    // A browser may round a pinned cell's edge.
    expect(Math.min(...over), 'the actions reach the end of the box').toBeGreaterThanOrEqual(-1);
});

test('the filters beside a list stay in view', async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto('/admin/forge/subscribers');
    const filters = page.getByRole('main').getByRole('combobox', { name: 'Status' }).first();
    await filters.waitFor();
    await page.getByRole('table').getByRole('row').last().scrollIntoViewIfNeeded();
    await expect(filters, 'the first filter stays as the last row shows').toBeInViewport();
});

test('a date filter shows its whole dates in the modal’s columns', async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 800 });
    await page.goto('/admin/forge/posts');
    await page.getByRole('button', { name: /^Filters/ }).click();
    const submitted = page
        .getByRole('dialog', { name: 'Filters' })
        .getByRole('group', { name: 'Submitted for review' });
    for (const end of ['From', 'To']) {
        const input = submitted.getByRole('textbox', { name: end });
        // The pattern is wider than a date of digits.
        const cut = await input.evaluate((element: HTMLInputElement) => {
            element.value = element.placeholder;
            return element.scrollWidth - element.clientWidth;
        });
        expect(cut, `${end} fits its input`).toBeLessThanOrEqual(0);
    }
});

test.describe('on a phone', () => {
    test.use({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });

    test("the time on a phone's card takes a finger above its line", async ({ page }) => {
        await page.goto('/admin/forge/comments');
        // The queue groups its comments by day, a list for each.
        const card = page.getByRole('tabpanel').getByRole('listitem').first();
        const time = card.getByRole('time').first();
        const box = (await time.boundingBox())!;
        const hit = await page.evaluate(
            // Above the line, the trigger's hit area is still the value's, inside its definition rather than the card.
            ({ x, y }) => !!document.elementFromPoint(x, y)?.closest('dd'),
            { x: box.x + box.width / 2, y: box.y - 8 },
        );
        expect(hit, 'the time’s target reaches above its line').toBe(true);
    });

    test("a card's facts take the whole line under its action, and its date shows whole", async ({ page }) => {
        await page.goto('/admin/forge/meetups');
        const card = page.getByRole('list', { name: 'Meetups' }).getByRole('listitem').first();
        const action = (await card.getByRole('button', { name: 'Add speakers' }).boundingBox())!;
        const seats = (await card.locator('dd[data-column]').last().boundingBox())!;
        expect(seats.x + seats.width, 'a line under the action passes its start').toBeGreaterThan(action.x);
        const date = await card
            .locator('dd:has(time)')
            .first()
            .evaluate((fact) => [fact, fact.querySelector('time')!].map((box) => box.getBoundingClientRect().right));
        expect(date[1], 'the date ends inside its fact').toBeLessThanOrEqual(date[0] + 1);
        expect(await page.evaluate(() => document.documentElement.scrollWidth), 'nothing scrolls sideways').toBe(390);

        // On the narrowest list a value too wide for its label's line goes under the label, whole.
        await page.setViewportSize({ width: 320, height: 844 });
        await page.goto('/admin/forge/staff/lenses/top-writers');
        const fees = page.locator('dd[data-column$="sum_fee"]');
        await fees.first().waitFor();
        const cut = await fees.evaluateAll(
            (facts) =>
                facts
                    .flatMap((fact) => [...fact.querySelectorAll('.truncate')])
                    .filter((value) => value.scrollWidth > value.clientWidth + 1).length,
        );
        expect(cut, 'an amount shows whole').toBe(0);
    });

    test("a card's action and its menu are a finger's target apart", async ({ page }) => {
        for (const width of [390, 320]) {
            await page.setViewportSize({ width, height: 844 });
            await page.goto('/admin/forge/topics');
            const card = page.getByRole('list', { name: 'Topics' }).getByRole('listitem').first();
            const menu = (await card.getByRole('button', { name: 'Open actions' }).boundingBox())!;
            const action = (await card.getByRole('button', { name: 'Rename' }).boundingBox())!;
            // A finger's target is 44 px, whatever the button's size.
            expect(menu.x + menu.width / 2 - action.x - action.width / 2).toBeGreaterThanOrEqual(44);
        }
    });

    test('a related list’s Export folds into its toolbar', async ({ page }) => {
        await page.goto('/admin/forge/staff/3');
        const search = page.getByRole('textbox', { name: 'Search', exact: true });
        await search.scrollIntoViewIfNeeded();
        const more = page.getByRole('group', { name: 'Actions', exact: true }).getByRole('button', { name: 'More' });
        await more.click();
        await expect(page.getByRole('menuitem', { name: 'Export' })).toBeVisible();
    });

    test('the filters’ sheet keeps Close and Apply in reach', async ({ page }) => {
        await page.setViewportSize({ width: 390, height: 664 });
        await page.goto('/admin/forge/posts');
        const open = page.getByRole('button', { name: /^Filters/ });
        const sheet = page.getByRole('dialog', { name: 'Filters' });
        const [heading, close, apply] = [
            sheet.getByRole('heading', { name: 'Filters' }),
            sheet.getByRole('button', { name: 'Close' }),
            sheet.getByRole('button', { name: /^Apply/ }),
        ];
        await open.click();
        for (const part of [heading, close, apply]) await expect(part).toBeInViewport({ ratio: 1 });
        await sheet.getByRole('combobox', { name: 'Has comments' }).scrollIntoViewIfNeeded();
        for (const part of [heading, close, apply]) await expect(part).toBeInViewport({ ratio: 1 });
        await close.click();
        await expect(sheet).toBeHidden();

        await open.click();
        // The label takes the taps of its whole row.
        await sheet.getByText('My posts', { exact: true }).click();
        await apply.click();
        await expect(sheet).toBeHidden();
        await expect(page).toHaveURL(/mine/);
    });
});
