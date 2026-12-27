// The lists as a browser lays them out, which jsdom can't: sortable headers keep the header row's type and line up with
// their cells (UX-043); a cut title ends in an ellipsis (UX-015); a striped row and the row under the pointer differ
// (UX-044); the filters beside a list stay in view as it scrolls; a date filter shows its whole dates in a narrow
// column; a phone's cards keep their actions on the first line, their meta on one baseline and their targets whole
// (UX-037 to UX-040); the selected tab's bar lies on its divider, and a
// list of cards keeps its total, its menus and its details to the cards' edges and lines; a short phone's sheet of filters keeps Close and Apply in reach; and the import's selects line up
// under a formatted row limit (UX-074). It changes no data.
import type { Locator } from '@playwright/test';

import { cellsOf, expect, staff, test } from './support';

test.use({ storageState: staff('admin') });

function style(locator: Locator, property: string) {
    return locator.evaluate((element, name) => getComputedStyle(element).getPropertyValue(name), property);
}

// Where the text of `locator` starts, inside its padding.
function textStart(locator: Locator) {
    return locator.evaluate((element) => {
        const text = document.createRange();
        text.selectNodeContents(element);
        return text.getBoundingClientRect().left;
    });
}

// How far the selected tab's bar ends above the rule that its list stands on, and how far the list scrolls up and down.
function underTab(tabs: Locator) {
    return tabs.evaluate((list) => {
        const tab = list.querySelector('[role="tab"][aria-selected="true"]')!;
        const bar = getComputedStyle(tab, '::after');
        const edge = tab.getBoundingClientRect().bottom - parseFloat(getComputedStyle(tab).borderBottomWidth);
        let row = list;
        while (parseFloat(getComputedStyle(row).borderBottomWidth) === 0) row = row.parentElement!;
        const rule = row.getBoundingClientRect().bottom - parseFloat(getComputedStyle(row).borderBottomWidth);
        return {
            gap: rule - edge + parseFloat(bar.bottom),
            scroll: list.scrollHeight - list.clientHeight,
        };
    });
}

test("a list's headers and rows", async ({ page }) => {
    await page.goto('/admin/forge/categories');
    // The list settles first, so that nothing redraws a header while it is measured.
    await page.waitForLoadState('networkidle');
    const table = page.getByRole('table');
    const [sorted, plain] = [
        table.getByRole('columnheader', { name: /^Name/ }),
        table.getByRole('columnheader', { name: 'Slug' }),
    ];
    expect(await style(sorted.getByRole('button'), 'font-size'), 'a sortable header keeps the row’s type').toBe(
        await style(plain, 'font-size'),
    );
    // Where the label's text starts, inside its sort button, and where the cells' text starts, inside their padding.
    const label = await sorted.getByRole('button').evaluate((button) => {
        // A renderer may mark its places with empty texts.
        const texts = document.createTreeWalker(button, NodeFilter.SHOW_TEXT, (node) =>
            node.nodeValue?.trim() ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_SKIP,
        );
        const text = texts.nextNode()!;
        const range = document.createRange();
        range.selectNodeContents(text);
        return range.getBoundingClientRect().x;
    });
    const text = await cellsOf(table.getByRole('row').nth(1))
        .nth(1)
        .evaluate((cell) => cell.getBoundingClientRect().x + parseFloat(getComputedStyle(cell).paddingInlineStart));
    expect(Math.abs(label - text), 'the header’s label lines up with its cells').toBeLessThan(0.5);

    await page.goto('/admin/forge/subscribers');
    // The readers, the charts above them and the summaries under them arrive after the page, and the pointer's row
    // stays under the pointer once they have.
    await page.waitForLoadState('networkidle');
    const rows = page.getByRole('table').getByRole('row');
    const [odd, even] = [rows.nth(1), rows.nth(2)];
    const stripe = await style(even, 'background-color');
    expect(await style(odd, 'background-color'), 'a stripe differs from the rows between').not.toBe(stripe);
    await even.hover();
    // Once the row's colour transition ends.
    await expect
        .poll(() => style(even, 'background-color'), { message: 'the pointer’s row differs from a stripe' })
        .not.toBe(stripe);
});

test("the selected tab's bar lies on its divider", async ({ page }) => {
    await page.goto('/admin/forge/comments');
    const tabs = page.getByRole('tablist', { name: 'Comments tabs' });
    await tabs.waitFor();
    expect(await underTab(tabs)).toEqual({ gap: 0, scroll: 0 });

    await page.goto('/admin/forge/comments/1/edit');
    const write = page.getByRole('tablist').filter({ has: page.getByRole('tab', { name: 'Write' }) });
    await write.waitFor();
    expect((await underTab(write)).gap, 'the Markdown editor’s too').toBe(0);
});

test("a list of cards keeps its total, its menus and its details to the cards' edges and lines", async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto('/admin/forge/venues');
    const cards = page.getByRole('list', { name: 'Venues' }).getByRole('listitem');
    const total = page.getByRole('region', { name: 'All venues' });
    await total.waitFor();
    const box = async (locator: Locator) => (await locator.boundingBox())!;
    const middle = async (locator: Locator) => {
        const { y, height } = await box(locator);
        return y + height / 2;
    };

    const [first, third, line] = [await box(cards.first()), await box(cards.nth(2)), await box(total)];
    const frame = await box(page.locator('[data-halogen-card]').filter({ has: total }));
    expect([line.x, line.width], 'its rule crosses the list’s card').toEqual([frame.x, frame.width]);
    expect(await textStart(total.getByText('All venues')), 'its words start with the cards').toBeCloseTo(first.x, 0);
    const sum = await box(total.getByRole('definition'));
    expect(sum.x + sum.width, 'its figures end with them').toBeCloseTo(third.x + third.width, 0);

    const details = cards.first().getByRole('button', { name: 'Show details' });
    const name = cards.first().locator('[data-column="name"]');
    expect(await textStart(details), 'the label starts with the card’s text').toBeCloseTo((await box(name)).x, 0);

    // Its neighbour grows with an open card, and keeps its content at the top.
    const height = (await box(cards.nth(1))).height;
    await details.click();
    await expect.poll(async () => (await box(cards.nth(1))).height).toBeGreaterThan(height);
    for (const card of [cards.first(), cards.nth(1)]) {
        const checkbox = await middle(card.getByRole('checkbox'));
        expect(await middle(card.getByRole('button', { name: 'Open actions' })), 'the menu').toBeCloseTo(checkbox, 0);
        const image = await box(card.locator('[data-column="photos"]'));
        expect(checkbox - image.y, 'the checkbox stands beside the image’s top').toBeCloseTo(10, 0);
    }
});

test('a cut title', async ({ page }) => {
    await page.setViewportSize({ width: 768, height: 900 });
    await page.goto('/admin/forge/posts');
    const overflow = await page
        .getByRole('table')
        .getByRole('link')
        .first()
        .evaluate((link) => getComputedStyle(link.firstElementChild!).textOverflow);
    expect(overflow, 'a cut title ends in an ellipsis').toBe('ellipsis');
});

test("a grouped header's names stand in its middle, and no column shows past the pinned actions", async ({ page }) => {
    await page.setViewportSize({ width: 1024, height: 900 });
    await page.goto('/admin/forge/posts');
    await page.waitForLoadState('networkidle');
    const table = page.getByRole('table');
    const [head, title] = await Promise.all([
        table.locator('[data-halogen-table-header]').boundingBox(),
        table.getByRole('columnheader', { name: 'Title' }).getByText('Title').boundingBox(),
    ]);
    const off = title!.y + title!.height / 2 - (head!.y + head!.height / 2);
    expect(Math.abs(off), 'a name outside the group is centred in both rows').toBeLessThan(2);

    const over = await table.evaluate((element) => {
        const box = element.parentElement!;
        box.scrollTo(120, 0);
        const edge = box.getBoundingClientRect().right;
        return [...element.querySelectorAll('[data-pin-edge="end"]')].map(
            (cell) => cell.getBoundingClientRect().right - edge,
        );
    });
    expect(over.length).toBeGreaterThan(1);
    // Chromium may paint a pinned cell a pixel short.
    expect(Math.min(...over), 'the actions stand over the end of the box').toBeGreaterThanOrEqual(1);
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

    test("a phone's cards", async ({ page }) => {
        await page.goto('/admin/forge/comments');
        // The queue groups its comments by day, a list for each.
        const card = page.getByRole('tabpanel').getByRole('listitem').first();
        const cardBox = (await card.boundingBox())!;
        const widest = await card.evaluate((item) =>
            Math.max(...[...item.querySelectorAll('[data-column]')].map((part) => part.getBoundingClientRect().width)),
        );
        expect(widest, 'the lines below the actions take the card’s width').toBeGreaterThan(cardBox.width * 0.75);
        const time = card.getByRole('time').first();
        const box = (await time.boundingBox())!;
        const hit = await page.evaluate(
            // Above the line, the trigger's hit area is still the value's, inside its definition rather than the card.
            ({ x, y }) => !!document.elementFromPoint(x, y)?.closest('dd'),
            { x: box.x + box.width / 2, y: box.y - 8 },
        );
        expect(hit, 'the time’s target reaches above its line').toBe(true);

        await page.goto('/admin/forge/categories');
        const pairs = page.getByRole('list', { name: 'Categories' }).getByRole('listitem').first().getByRole('term');
        await pairs.first().waitFor();
        const bottoms = await pairs.evaluateAll((terms) =>
            terms.map((term) => Math.round(term.getBoundingClientRect().bottom)),
        );
        expect(new Set(bottoms).size, 'the meta’s pairs share a baseline').toBe(1);
    });

    test("a finger's tabs lie on their divider too", async ({ page }) => {
        await page.goto('/admin/forge/comments');
        const tabs = page.getByRole('tablist', { name: 'Comments tabs' });
        await tabs.waitFor();
        expect(await underTab(tabs)).toEqual({ gap: 0, scroll: 0 });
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

    test("a card's action stands on its first fact's line, however wide the fact is", async ({ page }) => {
        await page.goto('/admin/forge');
        const cards = page.getByRole('list', { name: 'Pending comments' }).getByRole('listitem');
        await cards.first().getByRole('button', { name: 'Approve' }).waitFor();
        const offsets = await cards.evaluateAll((items) =>
            items.map((item) => {
                const [action, fact] = ['button[aria-label="Approve"]', 'dl dd'].map((part) =>
                    item.querySelector(part)!.getBoundingClientRect(),
                );
                return Math.abs(action.top + action.height / 2 - fact.top - fact.height / 2);
            }),
        );
        expect(offsets.length, 'the queue has comments').toBeGreaterThan(0);
        expect(Math.max(...offsets), 'the action is beside each first fact').toBeLessThanOrEqual(6);
    });

    test('a card without a second line keeps its action on the title’s line, and its picture level with the title', async ({
        page,
    }) => {
        for (const width of [390, 320]) {
            await page.setViewportSize({ width, height: 844 });
            await page.goto('/admin/forge/topics');
            const card = page.getByRole('list', { name: 'Topics' }).getByRole('listitem').first();
            const menu = (await card.getByRole('button', { name: 'Open actions' }).boundingBox())!;
            const action = (await card.getByRole('button', { name: 'Rename' }).boundingBox())!;
            const middle = (box: typeof menu) => box.y + box.height / 2;
            expect(Math.abs(middle(action) - middle(menu)), `one line at ${width}`).toBeLessThanOrEqual(1);
            // A finger's target is 44 px, whatever the button's size.
            expect(menu.x + menu.width / 2 - action.x - action.width / 2).toBeGreaterThanOrEqual(44);
            const fact = (await card.getByRole('definition').first().boundingBox())!;
            const title = (await card.locator('[data-column="name"]').boundingBox())!;
            expect(fact.y - title.y - title.height, 'no empty line under the title').toBeLessThan(16);
        }

        await page.setViewportSize({ width: 390, height: 844 });
        await page.goto('/admin/forge/staff');
        const member = page.getByRole('list', { name: 'Staff' }).getByRole('listitem').first();
        const [picture, name] = ['avatar', 'name'].map((column) => member.locator(`[data-column="${column}"]`));
        expect(Math.abs((await picture.boundingBox())!.y - (await name.boundingBox())!.y)).toBeLessThanOrEqual(4);
    });

    test('a related list’s Export folds into its toolbar', async ({ page }) => {
        await page.goto('/admin/forge/staff/3');
        const search = page.getByRole('textbox', { name: 'Search', exact: true });
        await search.scrollIntoViewIfNeeded();
        const more = page.getByRole('group', { name: 'Actions', exact: true }).getByRole('button', { name: 'More' });
        const [field, menu] = [(await search.boundingBox())!, (await more.boundingBox())!];
        expect(Math.abs(field.y + field.height / 2 - menu.y - menu.height / 2), 'on the search’s row').toBeLessThan(2);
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

test("the import's selects line up", async ({ page }) => {
    await page.goto('/admin/forge/posts');
    await page.getByRole('button', { name: /^Import/ }).click();
    const dialog = page.getByRole('dialog');
    await expect(dialog.getByText(/up to 10,000 rows/), 'the row limit in the locale’s digits').toBeVisible();
    // The label names the drop zone's browse button (54f6a94fb), which opens the picker.
    const choosing = page.waitForEvent('filechooser');
    await dialog.getByLabel('File', { exact: true }).click();
    const chooser = await choosing;
    await chooser.setFiles({
        name: 'posts.csv',
        mimeType: 'text/csv',
        buffer: Buffer.from('title,slug,published_at\nHello,hello,2026-12-01\n'),
    });
    // The columns' selects show once the file is read.
    await dialog.getByRole('combobox').first().waitFor();
    const lefts = await dialog
        .getByRole('combobox')
        .evaluateAll((selects) => selects.map((select) => Math.round(select.getBoundingClientRect().left)));
    expect(new Set(lefts).size, 'the selects line up').toBe(1);
});
