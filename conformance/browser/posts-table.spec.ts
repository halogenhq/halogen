// The Posts table on the seeded newsroom: the first loads' JavaScript budgets, the login page's and the posts list's,
// the persistent layout, number pages and per-page switching, search, sort, the ternary and select filters in the
// filters' modal, which applies them together, the cells, row actions and selection gated by the policy, and bulk
// delete. It creates two drafts and deletes them.
import { gzipSync } from 'node:zlib';

import type { Locator, Page } from '@playwright/test';

import { columnHeaders, columnIndex, expect, openDashboard, records, signIn, sessionFile, test, toast } from './support';

/** The posts table, apart from the header widget's table of values. */
const table = (page: Page) => page.getByRole('table', { name: 'Posts', exact: true });
const rows = (page: Page) => records(table(page));

async function cell(page: Page, row: Locator, header: string) {
    return row.getByRole('cell').nth(await columnIndex(table(page), header));
}

async function cells(page: Page, header: string) {
    const index = await columnIndex(table(page), header);
    return (await rows(page).all()).map((row) => row.getByRole('cell').nth(index));
}

/** The titles of the rows, from the column headed Title, without the excerpt under each. */
async function titles(page: Page) {
    const texts = await Promise.all((await cells(page, 'Title')).map((cell) => cell.innerText()));
    return texts.map((text) => text.split('\n')[0].trim());
}

/**
 * Whether `titles` are in a language's alphabetical order, as the database's own collation sorts them (D41). Collations
 * differ on the spaces and punctuation between words: glibc's `en_US.utf8`, which Postgres uses on Linux, passes over
 * them until the letters tie ("Accessible forms in practice" before "A field guide to accessible forms"), where MySQL's,
 * MariaDB's, SQLite's and macOS's weigh a space before any letter. Either order is sorted.
 */
function isAlphabetical(titles: string[]) {
    return [new Intl.Collator('en'), new Intl.Collator('en', { ignorePunctuation: true })].some((collator) =>
        titles.every((title, index) => index === 0 || collator.compare(titles[index - 1], title) <= 0),
    );
}

/**
 * Whether the cell shows its timestamp as a date and time in the browser's locale and in the time zone of the seeded
 * admin, who keeps the newsroom's, Hanoi's, whatever the zone of the machine that runs the browser.
 */
function showsDateTime(cell: Locator) {
    return cell.getByRole('time').evaluate(
        (time: HTMLTimeElement) =>
            time.textContent ===
            new Date(time.dateTime).toLocaleString(undefined, {
                dateStyle: 'medium',
                timeStyle: 'short',
                timeZone: 'Asia/Ho_Chi_Minh',
            }),
    );
}

/** Runs `action` and waits for the Inertia visit whose URL matches `pattern` to render. */
async function visit(page: Page, pattern: RegExp, action: () => Promise<unknown>) {
    const response = page.waitForResponse(
        (response) => pattern.test(decodeURIComponent(response.url())) && !!response.request().headers()['x-inertia'],
    );
    await action();
    await response;
    await page.waitForURL((url) => pattern.test(decodeURIComponent(url.href)));
}

async function choose(page: Page, label: string, option: string) {
    await page.getByRole('combobox', { name: label }).click();
    await page.getByRole('option', { name: option, exact: true }).click();
}

/** The posts' filters, in the modal that the Filters button opens. */
const filtersModal = (page: Page) => page.getByRole('dialog', { name: 'Filters' });

/** Opens the filters' modal, sets the filter labelled `label` to `option`, and applies the filters. */
async function filter(page: Page, label: string, option: string) {
    await page.getByRole('button', { name: /^Filters/ }).click();
    await filtersModal(page).getByRole('combobox', { name: label }).click();
    await page.getByRole('option', { name: option, exact: true }).click();
    await filtersModal(page).getByRole('button', { name: 'Apply' }).click();
}

async function createDraft(page: Page, title: string) {
    await page.goto('/admin/forge/posts/create');
    await page.getByLabel('Title', { exact: true }).fill(title);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await toast(page, 'Post created').waitFor();
}

/** The gzipped size, in bytes, of every script at `urls`, as the browser downloads them on a first load. */
async function gzippedSize(urls: Iterable<string>) {
    let size = 0;
    for (const url of urls) size += gzipSync(Buffer.from(await (await fetch(url)).arrayBuffer())).length;
    return size;
}

// The posts list's whole first load in a browser with an empty cache: the shell, the layout, the list's page and table,
// the chunks and icons that they import and the demo's asset module, as the network delivers them rather than as a
// list of the build's file names. The first runs' annotations settle the budget.
test("the posts list's whole first load", async ({ browser }) => {
    const page = await (await browser.newContext({ storageState: sessionFile('admin') })).newPage();
    const scripts = new Set<string>();
    page.on('request', (request) => request.resourceType() === 'script' && scripts.add(request.url()));
    await page.goto('/admin/forge/posts');
    await rows(page).first().waitFor();
    await page.waitForLoadState('networkidle');
    const load = await gzippedSize(scripts);
    test.info().annotations.push({
        type: "the posts list's first load",
        description: `${(load / 1024).toFixed(1)} KB of gzipped JavaScript in ${scripts.size} files`,
    });
    expect(load, "the posts list's first load needs under 450 KB of gzipped JavaScript").toBeLessThan(450 * 1024);
});

test('the posts table', async ({ page, browser, run }) => {
    const scripts = new Set<string>();
    page.on('request', (request) => request.resourceType() === 'script' && scripts.add(request.url()));

    // The login page is the first load: measure the JavaScript it needs, the demo's asset module included. The budget
    // follows the measured load, which grew with UI SDK's kernel, which the login form's input and checkbox read (P58
    // T58.4: 149.8 KB before the switch, 162.7 KB after), and with the renderer contract's entries of core and of
    // Inertia's core, which load with the shell (P63 T63.4: 167.9 KB), and with the login form, which the page builds
    // from its typed schema and draws through the form renderer and its fields (P14 T14.7: 297.3 KB). The form renderer
    // loads each control and layout beyond the basic ones from a chunk of its own, so the login form loads its text
    // inputs and checkbox alone (P6, P28, P29, P48: about 372 KB with the wave's controls in the first load, 225.8 KB
    // after the split). The UI and UX polish grew it with UI SDK's password input, the field and form store's fixes and
    // the popups' placement (P68: 238.6 KB before, 247.0 KB after), with the merge that knows the type roles, cn's
    // configured engine, which every page's first load reads (P64 T64.12: 10.4 KB), and with the detail polish, whose
    // fields draw their own states and whose form store derives a draft's followers (P72: 260.7 KB), and with P73's
    // regrouped modules, which put a shared chunk of 2.4 KB on the login form's first load (P73: 263.5 KB).
    await page.goto('/admin/login');
    await page.getByLabel('Email address').waitFor();
    const initial = await gzippedSize(scripts);
    test.info().annotations.push({
        type: 'first load',
        description: `${(initial / 1024).toFixed(1)} KB of gzipped JavaScript in ${scripts.size} files`,
    });
    expect(
        [...scripts].some((url) => new URL(url).pathname === '/build/halogen-extensions/extensions.js'),
        "the first load includes the demo's asset module",
    ).toBe(true);
    expect(initial, 'the first load needs under 264.5 KB of gzipped JavaScript').toBeLessThan(264.5 * 1024);
    await signIn(page, 'admin');
    await openDashboard(page);

    // The sidebar stays mounted across visits.
    const sidebar = page.getByRole('complementary', { name: 'Sidebar' });
    await sidebar.evaluate((element) => (element.dataset.e2e = 'kept'));
    await visit(page, /\/admin\/forge\/posts$/, () => sidebar.getByRole('link', { name: 'Posts', exact: true }).click());
    await expect(sidebar, 'the persistent layout keeps the sidebar mounted').toHaveAttribute('data-e2e', 'kept');

    // Number pages, which a wide window has room for.
    await page.setViewportSize({ width: 1920, height: 1080 });
    await expect(rows(page), 'a page holds 10 posts by default').toHaveCount(10);
    const previous = page.getByRole('button', { name: 'Previous' });
    await expect(previous, 'the first page has no previous page').toBeDisabled();
    const firstPage = await titles(page);
    await visit(page, /page=2/, () => page.getByRole('button', { name: 'Page 2' }).click());
    const secondPage = await titles(page);
    expect(secondPage, 'the second page holds 10 posts').toHaveLength(10);
    expect(
        secondPage.filter((title) => firstPage.includes(title)),
        'the second page holds other posts',
    ).toEqual([]);
    await expect(page.getByRole('button', { name: 'Page 2' }), 'the second page is the current one').toHaveAttribute(
        'aria-current',
        'page',
    );
    await visit(page, /\/admin\/forge\/posts(\?|$)/, () => previous.click());
    expect(await titles(page), 'the previous page is the first page again').toEqual(firstPage);

    // Per-page switching.
    await visit(page, /per_page=25/, () => choose(page, 'Rows per page', '25'));
    await expect(rows(page), 'switching to 25 rows per page shows 25 posts').toHaveCount(25);

    // Search: five headlines frame each of the twelve subjects.
    await visit(page, /search=query planning/, () => page.getByLabel('Search').fill('query planning'));
    const found = await titles(page);
    expect(found, 'searching finds the five posts on the subject').toHaveLength(5);
    for (const title of found) expect(title, 'a found post is on the subject').toMatch(/query planning/i);
    await visit(page, /\/admin\/forge\/posts\?(?!.*search=).*per_page=25/, () => page.getByLabel('Search').fill(''));

    // Sort.
    await visit(page, /sort=title/, () => page.getByRole('button', { name: 'Title' }).click());
    const ascending = await titles(page);
    await visit(page, /sort=-title/, () => page.getByRole('button', { name: 'Title' }).click());
    const descending = await titles(page);
    expect(isAlphabetical(ascending), `sorting by title sorts the posts: ${ascending.join(', ')}`).toBe(true);
    expect(descending[0] > ascending[0], 'sorting by title again reverses them').toBe(true);

    // The ternary filter.
    await visit(page, /filter\[published\]=1/, () => filter(page, 'Published', 'Yes'));
    const icons = await Promise.all(
        (await cells(page, 'Published')).map((cell) => cell.getByRole('img').getAttribute('aria-label')),
    );
    expect(icons, 'the ternary filter keeps only published posts').toEqual(Array(25).fill('Yes'));

    // The cells: a boolean as an icon, and timestamps in the viewer's locale and time zone.
    const publishedPost = rows(page).first();
    expect(
        (await showsDateTime(await cell(page, publishedPost, 'Published at'))) &&
            (await showsDateTime(await cell(page, publishedPost, 'Created'))),
        'the Published at and Created cells show a date and a time',
    ).toBe(true);
    await visit(page, /filter\[published\]=0/, () => filter(page, 'Published', 'No'));
    const draft = rows(page).first();
    await expect(
        (await cell(page, draft, 'Published')).getByRole('img', { name: 'No', exact: true }),
        'a draft shows a cross',
    ).toHaveCount(1);
    await expect(await cell(page, draft, 'Published at'), 'a draft shows no publication date').toHaveText('—');
    await visit(page, /\/admin\/forge\/posts\?(?!.*filter\[published\])/, () => filter(page, 'Published', 'All'));

    // The select filter, with the writers as options, the freelancers marked.
    // The page carries the writers while they are few, and else the filter searches them as the user types.
    await page.getByRole('button', { name: /^Filters/ }).click();
    await filtersModal(page).getByLabel(/^Author/).click();
    await page.getByRole('option', { name: 'An Pham', exact: true }).waitFor();
    const authors = await page.getByRole('option').allInnerTexts();
    expect(authors, 'the author filter offers the writers').toEqual(
        expect.arrayContaining(['An Pham', 'Bao Le (freelance)']),
    );
    expect(authors, 'the author filter leaves out the editors').not.toEqual(
        expect.arrayContaining(['Minh Nguyen']),
    );
    await page.getByRole('option', { name: 'An Pham', exact: true }).click();
    await visit(page, /filter\[user\]=\d+/, () => filtersModal(page).getByRole('button', { name: 'Apply' }).click());
    const authorCells = await Promise.all((await cells(page, 'Author')).map((cell) => cell.innerText()));
    expect(
        authorCells.length,
        "the select filter keeps An Pham's posts, fifteen of them seeded",
    ).toBeGreaterThanOrEqual(15);
    for (const name of authorCells) expect(name.trim(), 'a kept post is by An Pham').toBe('An Pham');

    // A published post may be edited but not deleted, so its menu has no Delete item. Its row still has a checkbox,
    // since "Copy category to selected" files any post that the editor may edit.
    const published = rows(page).filter({ has: page.getByRole('img', { name: 'Yes', exact: true }) });
    await expect(
        rows(page).getByRole('checkbox', { name: 'Select row' }),
        'every row has a checkbox, for the actions that read the selection',
    ).toHaveCount(await rows(page).count());
    await published.first().getByRole('button', { name: 'Open actions' }).click();
    await page.getByRole('menuitem', { name: 'Edit' }).waitFor();
    await expect(
        page.getByRole('menuitem', { name: 'Delete' }),
        'a row whose delete the policy denies has an Edit item and no Delete item',
    ).toHaveCount(0);
    await page.keyboard.press('Escape');

    // A viewer reads the posts, and the table is read-only for them (`read_only_for(PostPolicy::read_only)`): no
    // selection, no row actions and no column actions.
    const viewer = await browser.newPage();
    await signIn(viewer, 'viewer');
    await viewer.goto('/admin/forge/posts');
    await rows(viewer).first().waitFor();
    const count = await rows(viewer).count();
    await expect(
        rows(viewer).getByRole('checkbox', { name: 'Comments open', exact: true, disabled: true }),
        'each viewer row shows whether comments are open without allowing a change',
    ).toHaveCount(count);
    await expect(viewer.getByRole('checkbox'), 'a viewer has no selection checkboxes').toHaveCount(count);
    await expect(viewer.getByRole('button', { name: 'Publish', exact: true }), 'and no Publish').toHaveCount(0);
    await expect(viewer.getByRole('button', { name: 'Open actions' }), 'and no row actions').toHaveCount(0);
    await viewer.context().close();

    // Bulk delete of selected rows.
    const titlesToDelete = [`Bulk draft ${run} 1`, `Bulk draft ${run} 2`];
    for (const title of titlesToDelete) await createDraft(page, title);
    await page.goto(`/admin/forge/posts?search=${run}`);
    await rows(page).nth(1).waitFor();
    for (const title of titlesToDelete) {
        await rows(page).filter({ hasText: title }).getByRole('checkbox', { name: 'Select row' }).click();
    }
    await page.getByText('2 selected').waitFor();
    await page.getByRole('button', { name: 'Delete selected' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Delete' }).click();
    await toast(page, 'Deleted 2.').waitFor();
    await expect(page.getByText('No posts match'), 'bulk delete removes the selected drafts').toBeVisible();
});

test("the posts table keeps the viewer's column layout", async ({ page }) => {
    await signIn(page, 'admin');
    await page.goto('/admin/forge/posts');
    await rows(page).first().waitFor();
    // The columns' headers, apart from the selection's.
    const headers = () =>
        columnHeaders(table(page))
            .filter({ hasNot: page.getByRole('checkbox') });
    // The height that the density gives a row, which a title and its excerpt can outgrow.
    const rowHeight = () =>
        rows(page)
            .first()
            .getByRole('cell')
            .first()
            .evaluate((cell) => getComputedStyle(cell).getPropertyValue('--row-h'));
    // The height is read once the rows that the first render draws have settled.
    await expect.poll(rowHeight, 'the density gives the rows their height').not.toBe('');
    const defaultHeight = await rowHeight();
    const manager = page.getByRole('dialog', { name: 'Columns' });

    // Hide the slug, move the category ahead of the author, widen the stage and give the rows room, in the manager's
    // modal, which applies them together. The title, the row's link, stays pinned, and its pin is locked.
    await page.getByRole('button', { name: 'View', exact: true }).click();
    await page.getByRole('button', { name: 'Columns' }).click();
    await manager.getByRole('checkbox', { name: 'Slug' }).click();
    await expect(manager.getByRole('button', { name: 'Pin Title' })).toBeDisabled();
    await manager.getByRole('button', { name: 'Move Category up' }).click();
    const width = manager.getByRole('spinbutton', { name: 'Width of Stage' });
    await width.fill('240');
    await width.press('Enter');
    await manager.getByRole('button', { name: 'Comfortable' }).click();
    await manager.getByRole('button', { name: 'Apply', exact: true }).click();
    await expect(manager, 'Apply closes the manager').toHaveCount(0);

    const layout = async () => ({
        labels: (await headers().allTextContents()).map((text) => text.trim()),
        titlePosition: await headers()
            .first()
            .evaluate((cell) => getComputedStyle(cell).position),
        stageWidth: await table(page)
            .getByRole('columnheader', { name: 'Stage', exact: true })
            .evaluate((cell) => Math.round(cell.getBoundingClientRect().width)),
        rowHeight: await rowHeight(),
    });
    await expect.poll(rowHeight, 'the rows have more room').not.toBe(defaultHeight);
    const chosen = await layout();
    expect(chosen.labels.slice(0, 2), 'the pinned title comes first').toEqual(['Title', 'ID']);
    expect(chosen.labels, 'the slug is hidden').not.toContain('Slug');
    expect(chosen.labels.indexOf('Category'), 'the category moved ahead of the author').toBe(
        chosen.labels.indexOf('Author') - 1,
    );
    expect(chosen.titlePosition, 'the pinned title sticks as the rest scroll').toBe('sticky');
    expect(chosen.stageWidth, 'the stage has its width').toBe(240);

    await page.reload();
    await rows(page).first().waitFor();
    expect(await layout(), 'the layout survives a reload').toEqual(chosen);

    // A column that the resource no longer has, as after a deploy that removes one, drops out of the layout.
    await page.evaluate(() => {
        const key = Object.keys(localStorage).find((name) => name.startsWith('halogen:layout:'))!;
        const stored = JSON.parse(localStorage.getItem(key)!);
        stored.columnOrder.unshift('removed');
        stored.pinned.unshift('removed');
        stored.columnSizing.removed = 300;
        stored.columnVisibility.removed = false;
        localStorage.setItem(key, JSON.stringify(stored));
    });
    await page.reload();
    await rows(page).first().waitFor();
    expect(await layout(), 'a removed column leaves the rest of the layout as it was').toEqual(chosen);

    await page.getByRole('button', { name: 'View', exact: true }).click();
    await page.getByRole('button', { name: 'Columns' }).click();
    await manager.getByRole('button', { name: 'Reset layout' }).click();
    await manager.getByRole('button', { name: 'Apply', exact: true }).click();
    await expect(manager, 'Apply closes the manager').toHaveCount(0);
    await expect.poll(rowHeight, 'Reset gives the rows their room again').toBe(defaultHeight);
    // The resource's own layout pins the title, the row's link, ahead of the rest.
    const declared = await layout();
    expect(declared.labels.slice(0, 2), 'Reset keeps the title first, as the table pins it').toEqual(['Title', 'ID']);
    expect(declared.labels, 'Reset shows the slug again').toContain('Slug');
    expect(declared.labels.indexOf('Author'), 'Reset puts the author back ahead of the category').toBe(
        declared.labels.indexOf('Category') - 1,
    );
});

// T42.11: under a CPU four times slower, as in a loaded CI runner, Apply's close leaves the page before the table
// renders its new layout.
test('the Columns manager leaves the page once Apply closes it on a slow device', async ({ page }) => {
    await signIn(page, 'admin');
    await page.goto('/admin/forge/posts');
    await rows(page).first().waitFor();
    const cpu = await page.context().newCDPSession(page);
    await cpu.send('Emulation.setCPUThrottlingRate', { rate: 4 });
    const manager = page.getByRole('dialog', { name: 'Columns' });
    // The first Apply hides the slug and the second shows it again, leaving the layout as the other tests find it.
    for (const pass of ['hides', 'shows']) {
        await page.getByRole('button', { name: 'View', exact: true }).click();
        await page.getByRole('button', { name: 'Columns' }).click();
        await manager.getByRole('checkbox', { name: 'Slug' }).click();
        await manager.getByRole('button', { name: 'Apply', exact: true }).click();
        await expect(manager, `the Apply that ${pass} the slug closes the manager`).toHaveCount(0);
        await page.keyboard.press('Escape');
    }
    await cpu.send('Emulation.setCPUThrottlingRate', { rate: 1 });
    await expect(columnHeaders(table(page)).filter({ hasText: 'Slug' }), 'the slug shows again').toHaveCount(1);
});

test('the posts toolbar keeps one row, and its filters open in a wide modal of three columns', async ({ page }) => {
    await page.setViewportSize({ width: 1280, height: 800 });
    await signIn(page, 'admin');
    await page.goto('/admin/forge/posts');
    const trigger = page.getByRole('button', { name: /^Filters/ });
    // The toolbar measures its controls before it shows those that fit, and the Filters button comes with the
    // filters' chunk after it, so the row is read once both show.
    await expect(async () => {
        const search = await page.getByRole('textbox', { name: 'Search' }).boundingBox();
        const button = await trigger.boundingBox();
        expect(Math.abs(search!.y - button!.y), 'the search and the Filters button share the first row').toBeLessThan(
            search!.height,
        );
    }).toPass();
    await expect(rows(page).first(), 'the list starts above the fold, with no filters above it').toBeInViewport();

    await page.goto(
        '/admin/forge/posts?filter[published]=1&filter[cover]=1&filter[stage][]=pitch&filter[stage][]=ready' +
            '&filter[category]=__empty&filter[mine]=1',
    );
    await trigger.click();
    const filters = filtersModal(page);
    await expect(filters.getByRole('combobox', { name: 'Stage' }), 'the stage filter counts its two stages').toHaveText(
        /2 selected/,
    );
    // Measured once the modal has grown to its size.
    await expect.poll(async () => (await filters.boundingBox())!.width, 'the modal is 4xl, 56 rem wide').toBe(896);
    // Its first grid lays its filters out three to a row: Published, Cover and Stage, then Author under them.
    // The author's select searches the staff as it is typed into, so its field is found by its label.
    const top = async (field: Locator) => (await field.boundingBox())!.y;
    // The modal recentres as its fields load, so compare the positions once they share a layout.
    await expect(async () => {
        const [published, cover, stage, author] = await Promise.all(
            [
                filters.getByRole('combobox', { name: 'Published' }),
                filters.getByRole('combobox', { name: 'Cover' }),
                filters.getByRole('combobox', { name: 'Stage' }),
                filters.getByLabel(/^Author/),
            ].map(top),
        );
        expect([cover, stage], 'the first three filters share a row').toEqual([published, published]);
        expect(author, 'the fourth starts the next').toBeGreaterThan(published);
    }).toPass();
});
