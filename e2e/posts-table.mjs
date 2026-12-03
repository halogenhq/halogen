// E2E for the Posts table on the seeded newsroom: the first load's JavaScript budget, the persistent layout, number
// pages and per-page switching, search, sort, the ternary and select filters, the cells, row actions and selection
// gated by the policy, and bulk delete.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/posts-table.mjs
//
// See `support.mjs` for the browser. It creates two drafts and deletes them.
import { gzipSync } from 'node:zlib';

import { base, check, checkNoErrors, launch, logIn, run, watch } from './support.mjs';

const browser = await launch();
const page = await browser.newPage();
const errors = [];
const viteRequests = [];
const scripts = new Set();
watch(page, errors);
page.on('request', (request) => {
    if (/:517\d\//.test(request.url())) viteRequests.push(request.url());
    if (request.resourceType() === 'script') scripts.add(request.url());
});

/** The posts table, apart from the header widget's table of values. */
const table = () => page.getByRole('table', { name: 'Posts', exact: true });
const rows = () => table().locator('tbody tr');
/** The `nth-child` of the column headed `header`, since the selection column comes and goes. */
async function column(header) {
    const headers = await table().locator('thead th').allInnerTexts();
    return headers.findIndex((text) => text.trim() === header) + 1;
}

/** The titles of the rows, from the column headed Title, without the excerpt under each. */
async function titles() {
    const cells = await table().locator(`tbody tr td:nth-child(${await column('Title')})`).allInnerTexts();
    return cells.map((text) => text.split('\n')[0].trim());
}

/** The cell of `row` in the column headed `header`. */
async function cell(row, header) {
    return row.locator(`td:nth-child(${await column(header)})`);
}

/** Whether the cell shows its timestamp as a date and time in the viewer's locale and time zone. */
async function showsDateTime(cell) {
    return cell
        .locator('time')
        .evaluate(
            (time) =>
                time.textContent ===
                new Date(time.dateTime).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' }),
        );
}

/** Runs `action` and waits for the Inertia visit whose URL matches `pattern` to render. */
async function visit(pattern, action) {
    const response = page.waitForResponse(
        (response) => pattern.test(decodeURIComponent(response.url())) && !!response.request().headers()['x-inertia'],
    );
    await action();
    await response;
    await page.waitForTimeout(150);
}

async function choose(label, option) {
    await page.getByRole('combobox', { name: label }).click();
    await page.getByRole('option', { name: option, exact: true }).click();
}

async function createDraft(title) {
    await page.goto(`${base}/admin/posts/create`);
    await choose('Author', 'Linh Tran');
    await page.getByLabel('Title', { exact: true }).fill(title);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.getByText('Created.').waitFor();
}

try {
    // The login page is the first load: measure the JavaScript it needs, the demo's asset module included.
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').waitFor();
    let initial = 0;
    for (const url of scripts) initial += gzipSync(Buffer.from(await (await fetch(url)).arrayBuffer())).length;
    console.log(`# the login page loads ${(initial / 1024).toFixed(1)} KB of gzipped JavaScript in ${scripts.size} files`);
    check(
        [...scripts].some((url) => url.endsWith('/build/halogen-extensions.js')),
        "the first load includes the demo's asset module",
    );
    check(initial < 150 * 1024, 'the first load needs under 150 KB of gzipped JavaScript');
    await logIn(page);

    // The sidebar stays mounted across visits.
    await page.evaluate(() => (document.querySelector('[data-slot="sidebar"]').dataset.e2e = 'kept'));
    await visit(/\/admin\/posts$/, () => page.getByRole('link', { name: 'Posts' }).first().click());
    const kept = await page.evaluate(() => document.querySelector('[data-slot="sidebar"]').dataset.e2e);
    check(kept === 'kept', 'the persistent layout keeps the sidebar mounted');

    // Number pages.
    check((await rows().count()) === 10, 'a page holds 10 posts by default');
    const previous = page.getByRole('button', { name: 'Previous' });
    check(await previous.isDisabled(), 'the first page has no previous page');
    const firstPage = await titles();
    await visit(/page=2/, () => page.getByRole('button', { name: 'Page 2' }).click());
    const secondPage = await titles();
    check(
        secondPage.length === 10 && secondPage.every((title) => !firstPage.includes(title)),
        'the second page holds other posts',
    );
    check(
        (await page.getByRole('button', { name: 'Page 2' }).getAttribute('aria-current')) === 'page',
        'the second page is the current one',
    );
    await visit(/\/admin\/posts(\?|$)/, () => previous.click());
    check(JSON.stringify(await titles()) === JSON.stringify(firstPage), 'the previous page is the first page again');

    // Per-page switching.
    await visit(/per_page=25/, () => choose('Rows per page', '25'));
    check((await rows().count()) === 25, 'switching to 25 rows per page shows 25 posts');

    // Search: five headlines frame each of the twelve subjects.
    await visit(/search=query planning/, () => page.getByLabel('Search').fill('query planning'));
    const found = await titles();
    check(
        found.length === 5 && found.every((title) => /query planning/i.test(title)),
        `searching finds the posts on the subject: ${found}`,
    );
    await visit(/\/admin\/posts\?per_page=25$/, () => page.getByLabel('Search').fill(''));

    // Sort.
    await visit(/sort=title/, () => page.getByRole('button', { name: 'Title' }).click());
    const ascending = await titles();
    await visit(/sort=-title/, () => page.getByRole('button', { name: 'Title' }).click());
    const descending = await titles();
    const sorted = (list) => [...list].sort((a, b) => a.localeCompare(b));
    check(
        JSON.stringify(ascending) === JSON.stringify(sorted(ascending)) && descending[0] > ascending[0],
        'sorting by title in both directions reorders the posts',
    );

    // The ternary filter.
    await visit(/filter\[published\]=1/, () => choose('Published', 'Yes'));
    const publishedRows = rows();
    const icons = await table().locator(`tbody td:nth-child(${await column('Published')}) svg[role="img"]`).evaluateAll(
        (svgs) => svgs.map((svg) => svg.getAttribute('aria-label')),
    );
    check(icons.length === 25 && icons.every((label) => label === 'Yes'), 'the ternary filter keeps only published posts');

    // The cells: a boolean as an icon, and timestamps in the viewer's locale and time zone.
    const publishedPost = publishedRows.first();
    check(
        (await showsDateTime(await cell(publishedPost, 'Published at'))) &&
            (await showsDateTime(await cell(publishedPost, 'Created'))),
        'the Published at and Created cells show a date and a time',
    );
    await visit(/filter\[published\]=0/, () => choose('Published', 'No'));
    const draft = rows().first();
    check(
        (await (await cell(draft, 'Published')).locator('svg[role="img"][aria-label="No"]').count()) === 1 &&
            (await (await cell(draft, 'Published at')).innerText()) === '—',
        'a draft shows a cross and no publication date',
    );
    await visit(/\/admin\/posts\?(?!.*filter\[published\])/, () => choose('Published', 'All'));

    // The select filter, with the staff as options.
    await page.getByRole('combobox', { name: 'Author' }).click();
    await page.getByRole('option', { name: 'An Pham', exact: true }).waitFor();
    const authors = await page.getByRole('option').allInnerTexts();
    check(
        ['An Pham', 'Bao Le', 'Minh Nguyen', 'Linh Tran'].every((name) => authors.includes(name)),
        `the author filter offers the staff: ${authors}`,
    );
    await visit(/filter\[user\]=\d+/, () => page.getByRole('option', { name: 'An Pham', exact: true }).click());
    const authorCells = await table().locator(`tbody td:nth-child(${await column('Author')})`).allInnerTexts();
    check(
        authorCells.length >= 15 && authorCells.every((name) => name.trim() === 'An Pham'),
        "the select filter keeps An Pham's posts, fifteen of them seeded",
    );

    // A published post may be edited but not deleted, so its row has no checkbox and no Delete item.
    const published = rows().filter({ has: page.locator('svg[aria-label="Yes"]') });
    const drafts = rows().filter({ has: page.locator('svg[aria-label="No"]') });
    check(
        (await published.getByRole('checkbox', { name: 'Select row' }).count()) === 0 &&
            (await drafts.getByRole('checkbox', { name: 'Select row' }).count()) === (await drafts.count()),
        'only the rows of unpublished posts, which the policy lets the admin delete, have a checkbox',
    );
    await published.first().getByRole('button', { name: 'Open actions' }).click();
    await page.getByRole('menuitem', { name: 'Edit' }).waitFor();
    check(
        (await page.getByRole('menuitem', { name: 'Delete' }).count()) === 0,
        'a row whose delete the policy denies has an Edit item and no Delete item',
    );
    await page.keyboard.press('Escape');

    // Selecting the page selects only the rows the user may delete.
    await page.getByRole('checkbox', { name: 'Select page' }).click();
    const selected = page.getByText(`${await drafts.count()} selected`);
    await selected.waitFor();
    check(await selected.isVisible(), 'selecting the page leaves out the published posts');
    await page.getByRole('button', { name: 'Clear', exact: true }).click();

    // A viewer reads the posts but may neither edit, delete nor publish one: the rows offer only the link to where
    // a syndicated post first ran.
    const viewer = watch(await browser.newPage(), errors);
    await logIn(viewer, 'viewer@example.com');
    await viewer.goto(`${base}/admin/posts`);
    await viewer.getByRole('table', { name: 'Posts', exact: true }).locator('tbody tr').first().waitFor();
    check(
        (await viewer.getByRole('checkbox').count()) === 0 &&
            (await viewer.getByRole('button', { name: 'Publish', exact: true }).count()) === 0,
        "a viewer's rows have no checkbox and no Publish",
    );
    await viewer.getByRole('button', { name: 'Open actions' }).first().click();
    await viewer.getByRole('menuitem', { name: 'Open original' }).waitFor();
    check(
        (await viewer.getByRole('menuitem').allInnerTexts()).join() === 'Open original',
        "a syndicated post's menu offers a viewer only its original",
    );
    await viewer.close();

    // Bulk delete of selected rows.
    const titlesToDelete = [`Bulk draft ${run} 1`, `Bulk draft ${run} 2`];
    for (const title of titlesToDelete) await createDraft(title);
    await page.goto(`${base}/admin/posts?search=${run}`);
    await rows().nth(1).waitFor();
    for (const title of titlesToDelete) {
        await rows().filter({ hasText: title }).getByRole('checkbox', { name: 'Select row' }).click();
    }
    await page.getByText('2 selected').waitFor();
    await page.getByRole('button', { name: 'Delete selected' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Delete' }).click();
    await page.getByText('Deleted 2.').waitFor();
    await page.getByText('No posts match').waitFor();
    check(true, 'bulk delete removes the selected drafts');

    check(viteRequests.length === 0, 'no requests go to a Vite dev server');
    checkNoErrors(errors);
} finally {
    await browser.close();
}
