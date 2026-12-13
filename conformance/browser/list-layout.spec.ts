// The lists as a browser lays them out, which jsdom can't: sortable headers keep the header row's type and line up with
// their cells (UX-043), and number no sort level while the first has no header (UX-042); a cut title ends in an
// ellipsis (UX-015); a striped row and the row under the pointer differ (UX-044); the toolbar's controls share one
// height (UX-045); a row's joined actions round their last corner (UX-036); the column manager lists the kept title
// first, names its icons and isn't stretched by the View's row of buttons (UX-035, UX-073, UX-012); a phone's cards
// keep their actions on the first line, their meta on one baseline and their targets whole (UX-037 to UX-040); the
// query builder offers one Or block per group (UX-041); and the import's selects line up under a formatted row limit
// (UX-074). It changes no data.
import type { Locator } from '@playwright/test';

import { expect, logIn, test } from './support';

/** A computed style of `locator`'s element. */
function style(locator: Locator, property: string) {
    return locator.evaluate((element, name) => getComputedStyle(element).getPropertyValue(name), property);
}

test("a list's headers, rows and toolbar", async ({ page }) => {
    await logIn(page);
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
        const text = document.createTreeWalker(button, NodeFilter.SHOW_TEXT).nextNode()!;
        const range = document.createRange();
        range.selectNodeContents(text);
        return range.getBoundingClientRect().x;
    });
    const cell = await table.getByRole('row').nth(1).getByRole('cell').nth(1).boundingBox();
    expect(Math.abs(label - cell!.x - 8), 'the header’s label lines up with its cells').toBeLessThan(2);

    await page.goto('/admin/forge/posts?search=zzzq');
    await expect(
        table.getByRole('columnheader', { name: /Published at/ }),
        'no level 2 without a level 1',
    ).not.toContainText(/\d$/);

    await page.goto('/admin/forge/posts');
    const toolbar = page
        .getByRole('searchbox')
        .or(page.getByRole('textbox', { name: 'Search' }))
        .first();
    const height = (await toolbar.boundingBox())!.height;
    for (const name of [/^Export/, /^Filters/, /^View/]) {
        const button = page.getByRole('button', { name }).first();
        if (await button.isVisible())
            expect((await button.boundingBox())!.height, `${name} is the toolbar’s height`).toBe(height);
    }

    await page.goto('/admin/forge/subscribers');
    const rows = page.getByRole('table').getByRole('row');
    const [odd, even] = [rows.nth(1), rows.nth(2)];
    const stripe = await style(even, 'background-color');
    expect(await style(odd, 'background-color'), 'a stripe differs from the rows between').not.toBe(stripe);
    await even.hover();
    // Once the row's colour transition ends.
    await expect
        .poll(() => style(even, 'background-color'), { message: 'the pointer’s row differs from a stripe' })
        .not.toBe(stripe);

    await page.goto('/admin/forge/comments');
    // The queue groups its comments by day, so the first row with actions is a record's, below the day's.
    const group = page.getByRole('table').getByRole('row').getByRole('group').first();
    const last = group.getByRole('button').last();
    expect(await style(last, 'border-end-end-radius'), 'the joined buttons’ last corner is round').not.toBe('0px');
});

test('a cut title and the column manager', async ({ page }) => {
    await page.setViewportSize({ width: 768, height: 900 });
    await logIn(page);
    await page.goto('/admin/forge/posts');
    const overflow = await page
        .getByRole('table')
        .getByRole('link')
        .first()
        .evaluate((link) => getComputedStyle(link.firstElementChild!).textOverflow);
    expect(overflow, 'a cut title ends in an ellipsis').toBe('ellipsis');

    await page.setViewportSize({ width: 1440, height: 900 });
    await page.getByRole('button', { name: /^View/ }).click();
    await page.getByRole('button', { name: 'Columns' }).click();
    const columns = page.getByRole('list', { name: 'Columns' }).getByRole('listitem');
    await expect(columns.first(), 'the kept title shows first, as the table shows it').toHaveAttribute(
        'data-column',
        'title',
    );
    await expect(columns.first().getByRole('button', { name: 'Pin Title' })).toHaveAttribute('aria-pressed', 'true');
    const grow = await page
        .getByRole('list', { name: 'Columns' })
        .evaluate(async (list) => {
            // Once the manager's opening transitions end.
            const popover = list.closest('[popover]')!;
            await Promise.all(popover.getAnimations({ subtree: true }).map((animation) => animation.finished));
            return getComputedStyle(popover).flexGrow;
        });
    expect(grow, 'the View’s row of buttons doesn’t stretch the open manager').toBe('0');
    await page.getByRole('button', { name: 'Pin ID' }).hover();
    await expect(page.getByRole('tooltip', { name: 'Pin ID' }), 'an icon’s button shows its name').toBeVisible();
});

test.describe('on a phone', () => {
    test.use({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });

    test("a phone's cards", async ({ page }) => {
        await logIn(page);
        await page.goto('/admin/forge/comments');
        // The queue groups its comments by day, a list for each.
        const card = page.getByRole('tabpanel').getByRole('listitem').first();
        const cardBox = (await card.boundingBox())!;
        const widest = await card.evaluate((item) =>
            Math.max(...[...item.querySelectorAll('[data-column]')].map((part) => part.getBoundingClientRect().width)),
        );
        expect(widest, 'the lines below the actions take the card’s width').toBeGreaterThan(cardBox.width * 0.75);
        const time = card.getByText(/ago$/).first();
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
});

test('the query builder and the import', async ({ page }) => {
    await logIn(page);
    await page.goto('/admin/forge/subscribers');
    const segment = page.getByRole('region', { name: 'Segment' });
    await segment.getByRole('button', { name: 'Add “or” groups' }).click();
    await expect(segment.getByRole('button', { name: 'Add “or” groups' }), 'one Or block per group').toHaveCount(1);
    await expect(segment.getByRole('button', { name: 'Add another group' })).toHaveCount(1);

    await page.goto('/admin/forge/posts');
    await page.getByRole('button', { name: /^Import/ }).click();
    const dialog = page.getByRole('dialog');
    await expect(dialog.getByText(/at most 10,000 rows/), 'the row limit in the locale’s digits').toBeVisible();
    // The label names the drop zone's browse button (54f6a94fb), which opens the picker.
    const choosing = page.waitForEvent('filechooser');
    await dialog.getByLabel('File', { exact: true }).click();
    const chooser = await choosing;
    await chooser.setFiles({
        name: 'posts.csv',
        mimeType: 'text/csv',
        buffer: Buffer.from('title,slug,published_at\nHello,hello,2026-12-01\n'),
    });
    const lefts = await dialog
        .getByRole('combobox')
        .evaluateAll((selects) => selects.map((select) => Math.round(select.getBoundingClientRect().left)));
    expect(new Set(lefts).size, 'the selects line up').toBe(1);
});
