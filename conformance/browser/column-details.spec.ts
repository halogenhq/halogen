// The details of a list's columns: each post row's one link, which the accessibility tree names by the post's title
// and a click on another cell of the row follows; the posts' Published, centred under its heading; the meetups' Agenda, a
// check or a cross; and the Staff list's Fees tooltip, which a tap opens on a touch screen. It changes nothing.
import type { Locator } from '@playwright/test';

import { cellsOf, columnIndex, expect, records, staff, test } from './support';

test.use({ storageState: staff('admin') });

async function cells(table: Locator, header: string) {
    const index = await columnIndex(table, header);
    expect(index, `the table has a column headed ${header}`).toBeGreaterThanOrEqual(0);
    return (await records(table).all()).map((row) => cellsOf(row).nth(index));
}

/** The first line of a cell's text, such as a post's title without the excerpt under it. */
const firstLine = async (cell: Locator) => (await cell.innerText()).split('\n')[0].trim();

test("a screen reader hears each post row's link by the post's title", async ({ page }) => {
    await page.goto('/admin/forge/posts');
    const posts = page.getByRole('table', { name: 'Posts', exact: true });
    await records(posts).first().waitFor();
    const [titles, stages] = [await cells(posts, 'Title'), await cells(posts, 'Stage')];

    for (const [index, title] of titles.slice(0, 5).entries()) {
        const headline = await firstLine(title);
        // The row's one link is in its title cell, named by the title alone, without the excerpt under it.
        await expect(
            records(posts).nth(index).getByRole('link', { name: headline, exact: true }),
            `the row of "${headline}" links by its title`,
        ).toHaveCount(1);
        await expect(title.getByRole('link'), 'which is the title cell').toHaveCount(1);
        await expect(stages[index].getByRole('link'), 'and the stage is no link').toHaveCount(0);
    }

    // A click on another cell of the row follows the row's link, as Enter on the row does.
    const headline = await firstLine(titles[0]);
    await stages[0].click();
    await page.waitForURL(/\/admin\/forge\/posts\/\d+\/edit(\?|$)/);
    await expect(page.getByLabel('Title', { exact: true }), 'the clicked row opens its post').toHaveValue(headline);
});

// A cell's text alignment doesn't move an icon, which is a block.
test("the posts' Published centres its icon under its heading, in either direction", async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto('/admin/forge/posts');
    const posts = page.getByRole('table', { name: 'Posts', exact: true });
    await records(posts).first().waitFor();
    const [published] = await cells(posts, 'Published');
    const icon = published.getByRole('img', { name: /^(Yes|No)$/ });
    const middle = async (part: Locator) => {
        const { x, width } = (await part.boundingBox())!;
        return x + width / 2;
    };
    // Of the heading's words, whose cell has a padding of its own on either side.
    const headingMiddle = () =>
        posts.getByRole('columnheader', { name: 'Published', exact: true }).evaluate((cell) => {
            const words = document.createRange();
            words.selectNodeContents(cell);
            const { x, width } = words.getBoundingClientRect();
            return x + width / 2;
        });
    for (const direction of ['ltr', 'rtl']) {
        await page.evaluate((dir) => (document.documentElement.dir = dir), direction);
        await expect(async () => {
            expect(Math.abs((await middle(icon)) - (await headingMiddle())), direction).toBeLessThan(1);
        }).toPass();
    }
});

test("the meetups' Agenda shows a check or a cross", async ({ page }) => {
    await page.goto('/admin/forge/meetups');
    const meetups = page.getByRole('table', { name: 'Meetups', exact: true });
    await records(meetups).first().waitFor();
    const agenda = await cells(meetups, 'Agenda');
    expect(agenda.length, 'the list has upcoming meetups').toBeGreaterThan(0);
    for (const cell of agenda) {
        await expect(
            cell.getByRole('img', { name: /^(Yes|No)$/ }),
            'each meetup says whether it has an agenda',
        ).toHaveCount(1);
    }
});

test("a tap opens the Staff list's Fees tooltip on a touch screen", async ({ browser }) => {
    // A tablet, wide enough for the list's table, whose headers hold the help buttons that a phone's cards leave out.
    const context = await browser.newContext({ hasTouch: true, isMobile: true, viewport: { width: 834, height: 1112 } });
    const page = await context.newPage();
    await page.goto('/admin/forge/staff');
    const tip = 'What the magazine paid for their posts';
    const help = page.getByRole('columnheader').getByRole('button', { name: tip, exact: true });
    await help.tap();
    await expect(page.getByRole('tooltip', { name: tip }), 'a tap opens the explanation').toBeVisible();
    await help.tap();
    await expect(page.getByRole('tooltip', { name: tip }), 'and a second tap closes it').toBeHidden();
    await context.close();
});
