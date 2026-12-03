// E2E for the list's states on the Comments moderation queue: its tabs with their badges, the list query that the
// browser remembers across an edit, the Spam tab's badge, which falls as a moderator approves what it held, the post
// filter that searches the server and shows a chip, and a poll that keeps the selection.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, whose queue holds 40 pending,
// 100 approved and 10 spam comments, each post's comments in one state, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/list-states.mjs
//
// See `support.mjs` for the browser. It files two comments from readers named for the run as spam, then approves
// them, and saves a seeded comment unchanged.
import { base, check, checkNoErrors, launch, logIn, run, watch } from './support.mjs';

const browser = await launch();
const errors = [];
const page = watch(await browser.newPage(), errors);
await page.clock.install();

const sidebarLink = (name) => page.locator('[data-slot="sidebar"]').getByRole('link', { name, exact: true });
const rows = () => page.getByRole('table', { name: 'Comments' }).locator('tbody tr[data-record-row]');
const authors = () => rows().locator('td:nth-child(2)').allInnerTexts();
/** The number of records that the pagination counts. */
const total = async () => Number((await page.getByText(/^Showing 1 to \d+ of \d+ results?/).innerText()).match(/of (\d+)/)[1]);
/** The number on the Spam tab's badge. */
const spam = async () => Number((await page.getByRole('tab', { name: /^Spam \d+$/ }).innerText()).match(/\d+/)[0]);

/** Files a comment from `name` on a seeded post as spam. */
async function fileSpam(name) {
    await page.goto(`${base}/admin/comments/create`);
    await page.getByRole('combobox', { name: 'Post', exact: true }).fill('React 19 in practice');
    await page.getByRole('option', { name: 'React 19 in practice', exact: true }).click();
    await page.getByLabel('Author name', { exact: true }).fill(name);
    await page.getByLabel('Author email', { exact: true }).fill(`${name.toLowerCase().replaceAll(' ', '.')}@example.net`);
    await page.getByLabel('Body', { exact: true }).fill('Cheap followers, fast delivery.');
    await page.getByRole('combobox', { name: 'Status', exact: true }).click();
    await page.getByRole('option', { name: 'Spam', exact: true }).click();
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/comments\/\d+\/edit$/);
}

try {
    await logIn(page);

    // The tabs: the first one opens, and the queues that need a moderator count their comments.
    await sidebarLink('Comments').click();
    await page.waitForURL(`${base}/admin/comments`);
    const pendingTab = page.getByRole('tab', { name: /^Pending \d+$/, selected: true });
    await pendingTab.waitFor();
    const pending = Number((await pendingTab.innerText()).match(/\d+/)[0]);
    check(pending === (await total()), `the open Pending tab counts its ${pending} comments in its badge`);
    check(
        (await page.getByRole('tab', { name: 'Approved', exact: true }).count()) === 1 &&
            (await page.getByRole('tab', { name: /^Spam \d+$/ }).count()) === 1,
        'the Approved tab has no badge, and the Spam tab counts its comments',
    );

    // Page 2 of the approved comments, searched: an edit and a save, then back to the list by the sidebar.
    await page.getByRole('tab', { name: 'Approved', exact: true }).click();
    await page.waitForURL(/tab=approved/);
    await page.getByLabel('Search').fill('team');
    await page.waitForURL(/search=team/);
    await page.getByRole('button', { name: 'Next' }).click();
    await page.waitForURL(/page=2/);
    const listUrl = page.url();
    const before = await authors();
    await rows().first().getByRole('button', { name: 'Open actions' }).click();
    await page.getByRole('menuitem', { name: 'Edit' }).click();
    await page.waitForURL(/\/admin\/comments\/\d+\/edit$/);
    await page.getByRole('button', { name: 'Save changes' }).click();
    await page.getByText('Saved.').waitFor();
    await sidebarLink('Comments').click();
    await page.waitForURL((url) => url.search.includes('page=2'));
    const returned = new URL(page.url());
    check(
        returned.searchParams.get('tab') === 'approved' &&
            returned.searchParams.get('search') === 'team' &&
            returned.searchParams.get('page') === '2',
        `the list returns to page 2 of the approved tab, searched: ${returned.search} (was ${new URL(listUrl).search})`,
    );
    await rows().first().waitFor();
    check(JSON.stringify(await authors()) === JSON.stringify(before), 'the returned page shows the same comments');

    // An empty search: nothing matches, and Reset clears the search.
    await page.getByLabel('Search').fill('No such phrase');
    await page.getByText('No comments match').waitFor();
    await page.getByRole('button', { name: 'Reset' }).click();
    await page.waitForURL((url) => !url.search.includes('search='));
    check((await page.getByLabel('Search').inputValue()) === '', 'Reset clears the search and the input');

    // The Spam tab's badge counts what it holds, and falls as a moderator approves it.
    const seededSpam = await spam();
    await fileSpam(`Spammer one ${run}`);
    await fileSpam(`Spammer two ${run}`);
    await page.goto(`${base}/admin/comments?tab=spam&search=${run}`);
    await rows().first().waitFor();
    check((await spam()) === seededSpam + 2 && (await rows().count()) === 2, 'the Spam badge counts the new spam');
    await page.getByRole('checkbox', { name: 'Select page' }).click();
    await page.getByRole('button', { name: 'Bulk actions' }).click();
    await page.getByRole('menuitem', { name: 'Approve' }).click();
    await page.getByText('Approve: done for 2.', { exact: true }).waitFor();
    await page.getByText('No comments match').waitFor();
    check(true, 'the approved comments leave the Spam tab');
    await page.getByRole('tab', { name: `Spam ${seededSpam}`, exact: true }).waitFor();
    check(true, 'the Spam badge falls with them');

    // The post filter searches the posts on the server, and shows a chip.
    await page.getByRole('button', { name: 'Reset' }).click();
    await page.waitForURL((url) => !url.search.includes('search='));
    await page.getByRole('tab', { name: /^Pending/ }).click();
    await page.waitForURL(/tab=pending/);
    await page.getByRole('combobox', { name: 'Post' }).click();
    // The search box is in the popup, which focuses it once it opens: keys typed before then are lost.
    await page.locator('input[aria-label="Post"]:focus').waitFor();
    await page.keyboard.type('Rust 1.92 in');
    const option = page.getByRole('option', { name: 'Rust 1.92 in practice', exact: true });
    await option.waitFor();
    await option.click();
    await page.waitForURL(/filter%5Bpost%5D=\d+|filter\[post\]=\d+/);
    await page.getByText('Post: Rust 1.92 in practice').first().waitFor();
    await page.getByText(/^Showing 1 to 5 of 5 results/).waitFor();
    check(true, 'the post filter keeps the five pending comments on the post');
    const chip = page.getByRole('button', { name: 'Remove Post: Rust 1.92 in practice' });
    check((await chip.count()) === 1, 'the active filter shows a chip that removes it');
    await chip.click();
    await page.waitForURL((url) => !/filter%5Bpost%5D|filter\[post\]/.test(url.search));
    await page.getByText(`of ${pending} results`).waitFor();
    check(true, 'removing the chip shows every pending comment again');

    // A poll reloads the records and keeps the selection.
    const row = rows().first().getByRole('checkbox', { name: 'Select row' });
    await row.check();
    const polled = page.waitForRequest(
        (request) =>
            !!request.headers()['x-inertia-partial-data']?.includes('tabCounts') &&
            !request.headers()['x-inertia-partial-data'].includes('query'),
    );
    await page.clock.runFor(31_000);
    await polled;
    await page.waitForLoadState('networkidle');
    check(await row.isChecked(), 'the poll keeps the selected row selected');
    check((await page.getByText('1 selected').count()) === 1, 'the selection still counts one row');

    checkNoErrors(errors);
} finally {
    await browser.close();
}
