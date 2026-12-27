// The panel's words, icons and rules as a browser lines them up, which jsdom can't: a sub-navigation starts on the
// page's edge with its focus ring whole; a button without a box starts or ends its words where its card's do; a small
// icon and a table's switch stand at their text's middle; and an editor's gutter reaches its foot. It changes no data.
import type { Locator } from '@playwright/test';

import { expect, staff, test } from './support';

test.use({ storageState: staff('admin'), viewport: { width: 1440, height: 900 } });

const PADDING = 16;

// The first line of the locator's text, without the words for a screen reader alone.
function text(locator: Locator) {
    return locator.evaluate((element) => {
        const texts = document.createTreeWalker(element, NodeFilter.SHOW_TEXT, (node) =>
            node.nodeValue?.trim() && !node.parentElement?.closest('.sr-only')
                ? NodeFilter.FILTER_ACCEPT
                : NodeFilter.FILTER_SKIP,
        );
        const range = document.createRange();
        range.selectNodeContents(texts.nextNode()!);
        const { left, right, top, bottom } = range.getClientRects()[0]!;
        return { start: left, end: right, middle: (top + bottom) / 2 };
    });
}

function box(locator: Locator) {
    return locator.evaluate((element) => {
        const { left, right, top, bottom } = element.getBoundingClientRect();
        return { start: left, end: right, bottom, middle: (top + bottom) / 2 };
    });
}

const card = (locator: Locator, attribute = 'data-halogen-card') =>
    box(locator.locator(`xpath=ancestor::*[@${attribute}][1]`));

// How far apart two edges are, once the page has settled. A cell's rule may move its middle by half a pixel.
const apart = (message: string, first: () => Promise<number>, second: () => Promise<number>) =>
    expect.poll(async () => Math.abs((await first()) - (await second())), { message }).toBeLessThan(0.75);

test('a sub-navigation starts on the page’s edge and shows its first item’s whole focus ring', async ({ page }) => {
    await page.goto('/admin/forge/website/settings');
    const tab = page.locator('[data-halogen-sub-navigation]').getByRole('tab').first();
    const title = page.getByRole('heading', { level: 1 });
    await apart(
        'its icon',
        async () => (await box(tab.locator('svg').first())).start,
        async () => (await text(title)).start,
    );
    const room = await tab.evaluate((element) => {
        let scroller = element.parentElement!;
        while (getComputedStyle(scroller).overflowX === 'visible') scroller = scroller.parentElement!;
        const [inner, outer] = [element.getBoundingClientRect(), scroller.getBoundingClientRect()];
        return Math.min(inner.left - outer.left, inner.top - outer.top, outer.bottom - inner.bottom);
    });
    expect(room, 'the 3 px of the ring').toBeGreaterThanOrEqual(3);
});

test('a code editor’s gutter reaches its foot', async ({ page }) => {
    await page.goto('/admin/forge/website/settings');
    const editor = page.locator('.cm-editor').first();
    await apart(
        'its rule',
        async () => (await box(editor.locator('.cm-gutters'))).bottom,
        async () => (await box(editor)).bottom,
    );
});

test('a view page’s buttons keep to their values and their card', async ({ page }) => {
    await page.goto('/admin/forge/posts/1');
    const copy = page.getByRole('button', { name: 'Copy Slug' });
    await apart(
        'the icon beside a value',
        async () => (await box(copy.locator('svg'))).middle,
        async () => (await text(copy.locator('xpath=preceding-sibling::*[1]'))).middle,
    );
    const all = page.getByRole('link', { name: 'View in the activity log' });
    await apart(
        'a header’s link',
        async () => (await box(all.locator('svg'))).end,
        async () => (await card(all, 'data-halogen-section')).end - PADDING,
    );

    await page.goto('/admin/forge/meetups/1');
    const file = page.locator('[data-slot="item"]').filter({ hasText: 'Shipping Rust' }).first();
    await apart(
        'a file’s name',
        async () => (await text(file.locator('[data-slot="item-title"]'))).start,
        async () => (await text(file.locator('[data-slot="item-description"]'))).start,
    );
});

test('a relation manager’s tabs and switches line up with its table', async ({ page }) => {
    await page.goto('/admin/forge/meetups/1');
    const tab = page.locator('[data-halogen-tabs]').getByRole('tab', { name: /^Agenda/ });
    // The table loads once it is in view.
    await tab.evaluate((element) => element.scrollIntoView({ block: 'start' }));
    const row = page.getByRole('row', { name: /Doors open/ });
    await apart(
        'the selected tab’s bar, which spans it inside its border',
        async () => (await box(tab)).start + 1,
        async () => (await box(page.locator('[data-halogen-table]').filter({ has: row }))).start,
    );
    const toggle = row.getByRole('switch');
    await apart(
        'a switch',
        async () => (await box(toggle)).middle,
        async () => (await box(toggle.locator('xpath=ancestor::td[1]'))).middle,
    );
});

test('a form’s buttons line up with its cards and its headings', async ({ page }) => {
    await page.goto('/admin/forge/venues/1/edit');
    await apart(
        'the bar under the form',
        async () => (await box(page.getByRole('button', { name: 'Save changes' }))).start,
        async () => (await box(page.locator('form [data-slot="card"]').first())).start,
    );

    await page.goto('/admin/forge/posts/1/edit');
    await apart(
        'a section’s chevron',
        async () => (await box(page.getByRole('button', { name: 'Search engines' }).locator('svg'))).middle,
        async () => (await text(page.getByRole('heading', { name: 'Search engines' }))).middle,
    );
});

test('the filters’ sections and the widgets’ controls line up with what they stand over', async ({ page }) => {
    await page.goto('/admin/forge/subscribers');
    await apart(
        'a section that folds',
        async () => (await text(page.getByRole('button', { name: 'Segment', exact: true }))).start,
        async () => (await text(page.getByText('Subscription', { exact: true }).first())).start,
    );

    await page.goto('/admin/forge');
    const show = page.getByRole('button', { name: 'Show the data' }).first();
    await apart(
        'a chart’s control',
        async () => (await text(show)).end,
        async () => (await card(show)).end - PADDING,
    );
});
