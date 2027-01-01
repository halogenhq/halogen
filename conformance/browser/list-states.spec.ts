// The list's states on the Comments moderation queue, which scrolls infinitely: its tabs with their badges, the list
// query that the browser remembers across an edit, the Spam tab's badge, which falls as a moderator approves what it
// held, and the post filter that searches the server and shows a chip. The queue polls only where no Reverb server
// reaches the panel, and the suite runs one, so no poll shows here. The seed's queue holds pending, approved and spam
// comments, each post's comments in one state. It files two comments from
// readers named for the run as spam, then approves them, and saves a seeded comment unchanged. On a phone, the
// selection bar takes the toolbar's row above the queue's cards, ungrouped, with the bulk actions, selecting a card
// moves no card, and the bar stays in view, under the top bar, as the moderator scrolls the queue. A draft that led no
// issue lists none, without a search.
import type { Page } from '@playwright/test';

import {
    cards,
    cellsOf,
    expect,
    navigation,
    openDashboard,
    records,
    SELECT_RECORD,
    staff,
    test,
    toast,
} from './support';

test.use({ storageState: staff('admin') });

const sidebarLink = (page: Page, name: string) => navigation(page).getByRole('link', { name, exact: true });
const rows = (page: Page) => records(page.getByRole('table', { name: 'Comments' }));
/** The authors of the rows, from the column after the selection's. */
const authors = async (page: Page) =>
    Promise.all((await rows(page).all()).map((row) => cellsOf(row).nth(1).innerText()));
const number = (text: string) => Number(text.match(/\d+/)![0]);

/** The number on the sidebar's Comments badge, which counts the pending comments. */
const badge = async (page: Page) => {
    const link = page.getByRole('link', { name: 'Comments', exact: true });
    return number(await navigation(page).getByRole('listitem').filter({ has: link }).innerText());
};

/** The number on the Spam tab's badge. */
const spam = async (page: Page) => number(await page.getByRole('tab', { name: /^Spam \d+$/ }).innerText());

/** Files a comment from `name` on a seeded post as spam. */
async function fileSpam(page: Page, name: string) {
    await page.goto('/admin/forge/comments/create');
    await page.getByRole('combobox', { name: 'Post', exact: true }).fill('React 19 in practice');
    await page.getByRole('option', { name: 'React 19 in practice', exact: true }).click();
    await page.getByLabel('Author name', { exact: true }).fill(name);
    await page
        .getByLabel('Author email', { exact: true })
        .fill(`${name.toLowerCase().replaceAll(' ', '.')}@example.net`);
    await page.getByLabel('Body', { exact: true }).fill('Cheap followers, fast delivery.');
    await page.getByRole('combobox', { name: 'Status', exact: true }).click();
    await page.getByRole('option', { name: 'Spam', exact: true }).click();
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/comments\/\d+\/edit(\?|$)/);
}

test("the comments queue's tabs, remembered query and filter", async ({ page, run }) => {
    await openDashboard(page);

    // The tabs: the first one opens, and the queues that need a moderator count their comments.
    await sidebarLink(page, 'Comments').click();
    await page.waitForURL('/admin/forge/comments');
    const pendingTab = page.getByRole('tab', { name: /^Pending \d+$/, selected: true });
    const pending = number(await pendingTab.innerText());
    expect(pending, 'the open Pending tab counts its comments in its badge').toBe(await badge(page));
    await expect(page.getByRole('tab', { name: 'Approved', exact: true }), 'the Approved tab has no badge').toHaveCount(
        1,
    );
    await expect(page.getByRole('tab', { name: /^Spam \d+$/ }), 'the Spam tab counts its comments').toHaveCount(1);

    // The approved comments, searched: an edit and a save, then back to the list by the sidebar.
    await page.getByRole('tab', { name: 'Approved', exact: true }).click();
    await page.waitForURL(/tab=approved/);
    await page.getByRole('textbox', { name: 'Search', exact: true }).fill('team');
    await page.waitForURL(/search=team/);
    await rows(page).first().waitFor();
    const before = await authors(page);
    await rows(page).first().getByRole('button', { name: 'Open actions' }).click();
    await page.getByRole('menuitem', { name: 'Edit' }).click();
    await page.waitForURL(/\/admin\/forge\/comments\/\d+\/edit(\?|$)/);
    await page.getByRole('button', { name: 'Save changes' }).click();
    await toast(page, 'Comment saved').waitFor();
    await sidebarLink(page, 'Comments').click();
    await page.waitForURL((url) => url.search.includes('search=team'));
    const returned = new URL(page.url()).searchParams;
    expect(
        Object.fromEntries(['tab', 'search'].map((name) => [name, returned.get(name)])),
        'the list returns to the approved tab, searched',
    ).toEqual({ tab: 'approved', search: 'team' });
    await rows(page).first().waitFor();
    expect(await authors(page), 'the returned page shows the same comments').toEqual(before);

    // An empty search: nothing matches, and the empty state's button clears the search.
    await page.getByRole('textbox', { name: 'Search', exact: true }).fill('No such phrase');
    await page.getByText('No comments match').waitFor();
    await page.getByRole('button', { name: 'Clear search and filters' }).click();
    await page.waitForURL((url) => !url.search.includes('search='));
    await expect(page.getByRole('textbox', { name: 'Search', exact: true }), 'the button clears the search and the input').toHaveValue('');

    // The Spam tab's badge counts what it holds, and falls as a moderator approves it.
    const seededSpam = await spam(page);
    await fileSpam(page, `Spammer one ${run}`);
    await fileSpam(page, `Spammer two ${run}`);
    await page.goto(`/admin/forge/comments?tab=spam&search=${run}`);
    await expect(rows(page), 'the Spam tab holds the new spam').toHaveCount(2);
    expect(await spam(page), 'the Spam badge counts the new spam').toBe(seededSpam + 2);
    await page.getByRole('checkbox', { name: 'Select page' }).click();
    await page.getByRole('region', { name: 'Selected comments' }).getByRole('button', { name: 'Approve' }).click();
    const approved = toast(page, 'Approve: done for 2');
    await approved.waitFor();
    // Its Undo keeps it open, over the corner where the filters' Apply shows below.
    await approved.getByRole('button', { name: 'Close' }).click();
    await expect(page.getByText('No comments match'), 'the approved comments leave the Spam tab').toBeVisible();
    await expect(
        page.getByRole('tab', { name: `Spam ${seededSpam}`, exact: true }),
        'the Spam badge falls with them',
    ).toBeVisible();

    // The post filter, in the Filters popover, searches the posts on the server, applies with the popover's Apply and
    // shows a chip under the toolbar.
    await page.getByRole('button', { name: 'Clear search and filters' }).click();
    await page.waitForURL((url) => !url.search.includes('search='));
    await page.getByRole('tab', { name: /^Pending/ }).click();
    await page.waitForURL(/tab=pending/);
    await page.getByRole('button', { name: /^Filters/ }).click();
    const filters = page.getByRole('dialog', { name: 'Filters' });
    await filters.getByRole('button', { name: 'Post All', exact: true }).click();
    // The search box is in the popup, which focuses it once it opens: keys typed before then are lost.
    await expect(page.getByRole('combobox', { name: 'Search Post', exact: true })).toBeFocused();
    await page.keyboard.type('Rust 1.92 in');
    await page.getByRole('option', { name: 'Rust 1.92 in practice', exact: true }).click();
    // The popover waits for Apply, and closes once it applies the filters.
    await filters.getByRole('button', { name: /^Apply/ }).click();
    await page.waitForURL(/filter%5Bpost%5D=\d+|filter\[post\]=\d+/);
    await filters.waitFor({ state: 'detached' });
    await page.getByText('Post: Rust 1.92 in practice').first().waitFor();
    await expect(rows(page), 'the post filter keeps the five pending comments on the post').toHaveCount(5);
    const chip = page.getByRole('button', { name: 'Remove Post: Rust 1.92 in practice' });
    await expect(chip, 'the active filter shows a chip that removes it').toHaveCount(1);
    await chip.click();
    await page.waitForURL((url) => !/filter%5Bpost%5D|filter\[post\]/.test(url.search));
    await expect
        .poll(() => rows(page).count(), 'removing the chip shows the other pending comments again')
        .toBeGreaterThan(5);
});

test("on a phone, the selection bar shows in the row above the cards, and selecting moves no card", async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto('/admin/forge/comments?group=');
    // A phone shows the queue as cards.
    const queue = cards(page, 'Comments');
    await queue.nth(2).waitFor();
    // Measured once the cards have their fonts and their controls' chunks, which change their height as they load.
    await page.waitForLoadState('networkidle');
    await page.evaluate(() => document.fonts.ready);
    const before = (await queue.nth(2).boundingBox())!.y;
    await queue.first().getByRole('checkbox', { name: SELECT_RECORD }).check();
    const bar = page.getByRole('region', { name: 'Selected comments' });
    await expect(bar.getByRole('status')).toHaveText('1 selected');
    expect((await queue.nth(2).boundingBox())!.y, 'selecting a card moves no card').toBeCloseTo(before, 0);
    await expect(bar.getByRole('button', { name: 'Approve' }), 'the bar shows the bulk actions').toBeVisible();
    const box = (await bar.boundingBox())!;
    const first = (await queue.first().boundingBox())!;
    expect(box.y + box.height, 'the bar sits above the cards').toBeLessThanOrEqual(first.y);
});

test('on a phone, the selection bar stays in view as the queue scrolls', async ({ page }) => {
    await page.setViewportSize({ width: 390, height: 844 });
    await page.goto('/admin/forge/comments?tab=approved&group=');
    const queue = cards(page, 'Comments');
    await queue.first().getByRole('checkbox', { name: SELECT_RECORD }).check();
    const bar = page.getByRole('region', { name: 'Selected comments' });
    await expect(bar.getByRole('status')).toHaveText('1 selected');

    await queue.last().scrollIntoViewIfNeeded();
    await expect(queue.first(), 'the selected card scrolls away').not.toBeInViewport();
    await expect(bar, 'the bar stays').toBeInViewport({ ratio: 1 });
    // A trial click fails where the top bar or a card covers the button.
    await bar.getByRole('button', { name: 'Approve' }).click({ trial: true });
});

test('a list without records shows its empty state alone', async ({ page }) => {
    await page.goto('/admin/forge/posts/7');
    // The list takes the place of its skeleton inside the region.
    const issues = page.getByRole('region', { name: 'Issues that led with it', exact: true });
    await issues.scrollIntoViewIfNeeded();
    await expect(issues.getByText('No issues', { exact: true })).toBeVisible();
    await expect(issues.getByRole('textbox'), 'nothing to search').toHaveCount(0);
    await expect(issues.getByRole('button', { name: 'Display' }), 'nothing to lay out').toHaveCount(0);
});
