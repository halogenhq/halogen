// The Posts table on the seeded newsroom: the persistent layout, number pages and per-page switching, search, sort, the
// ternary and select filters in the filters' modal, which applies them together, the cells, row actions and selection
// gated by the policy, and bulk delete. It creates two drafts and deletes them.
import type { Locator, Page } from '@playwright/test';

import {
    cellsOf,
    columnHeaders,
    columnIndex,
    expect,
    openDashboard,
    records,
    SELECT_RECORD,
    signIn,
    test,
    toast,
} from './support';

// Apart from the header widget's table of values.
const table = (page: Page) => page.getByRole('table', { name: 'Posts', exact: true });
const rows = (page: Page) => records(table(page));

async function cell(page: Page, row: Locator, header: string) {
    return cellsOf(row).nth(await columnIndex(table(page), header));
}

async function cells(page: Page, header: string) {
    const index = await columnIndex(table(page), header);
    return (await rows(page).all()).map((row) => cellsOf(row).nth(index));
}

// Without the excerpt under each.
async function titles(page: Page) {
    const texts = await Promise.all((await cells(page, 'Title')).map((cell) => cell.innerText()));
    return texts.map((text) => text.split('\n')[0].trim());
}

// The database's own collation sorts the titles (D41), and collations differ on the spaces and punctuation between
// words: glibc's `en_US.utf8`, which Postgres uses on Linux, passes over them until the letters tie ("Accessible forms
// in practice" before "A field guide to accessible forms"), where MySQL's, MariaDB's, SQLite's and macOS's weigh a
// space before any letter. Either order is sorted.
function isAlphabetical(titles: string[]) {
    return [new Intl.Collator('en'), new Intl.Collator('en', { ignorePunctuation: true })].some((collator) =>
        titles.every((title, index) => index === 0 || collator.compare(titles[index - 1], title) <= 0),
    );
}

// In the browser's locale and the time zone of the seeded admin, who keeps the newsroom's, Hanoi's, whatever the zone
// of the machine that runs the browser.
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

// Waits for the Inertia visit that `action` makes to render.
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

const filtersModal = (page: Page) => page.getByRole('dialog', { name: 'Filters' });

// The Columns manager's Apply takes the dialog out of the page, hidden parts included, and gives the focus back to the
// Columns button, which opened it (T42.11).
async function applyColumns(page: Page, message: string) {
    await page.getByRole('dialog', { name: 'Columns' }).getByRole('button', { name: 'Apply', exact: true }).click();
    await expect(page.getByRole('dialog', { name: 'Columns', includeHidden: true }), message).toHaveCount(0);
    await expect(page.getByRole('button', { name: 'Columns' }), 'the focus goes back to its button').toBeFocused();
}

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

test('the posts table', async ({ page, browser, run }) => {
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

    // The cells: a boolean as an icon, and a timestamp in the viewer's locale and time zone.
    const publishedPost = rows(page).first();
    expect(
        await showsDateTime(await cell(page, publishedPost, 'Published at')),
        'the Published at cell shows a date and a time',
    ).toBe(true);
    await visit(page, /filter\[published\]=0/, () => filter(page, 'Published', 'No'));
    const draft = rows(page).first();
    await expect(
        (await cell(page, draft, 'Published')).getByRole('img', { name: 'No', exact: true }),
        'a draft shows a cross',
    ).toHaveCount(1);
    await expect(await cell(page, draft, 'Published at'), 'a draft shows no publication date').toHaveText('—Empty');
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
        rows(page).getByRole('checkbox', { name: SELECT_RECORD }),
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
    // Each viewer row shows its post's section, which no control there lets them change.
    for (const section of await cells(viewer, 'Category')) await expect(section).not.toBeEmpty();
    await expect(rows(viewer).getByRole('button', { name: /^Category/, disabled: false })).toHaveCount(0);
    await expect(viewer.getByRole('checkbox'), 'a viewer has no selection checkboxes').toHaveCount(0);
    await expect(viewer.getByRole('button', { name: 'Publish', exact: true }), 'and no Publish').toHaveCount(0);
    await expect(viewer.getByRole('button', { name: 'Open actions' }), 'and no row actions').toHaveCount(0);
    await viewer.context().close();

    // Bulk delete of selected rows.
    const titlesToDelete = [`Bulk draft ${run} 1`, `Bulk draft ${run} 2`];
    for (const title of titlesToDelete) await createDraft(page, title);
    await page.goto(`/admin/forge/posts?search=${run}`);
    await rows(page).nth(1).waitFor();
    for (const title of titlesToDelete) {
        await rows(page).filter({ hasText: title }).getByRole('checkbox', { name: SELECT_RECORD }).click();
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
    const stageWidth = () =>
        table(page)
            .getByRole('columnheader', { name: 'Stage', exact: true })
            .evaluate((cell) => Math.round(cell.getBoundingClientRect().width));
    const defaultStageWidth = await stageWidth();
    const manager = page.getByRole('dialog', { name: 'Columns' });

    // Show the slug, which the list hides at first, move the category ahead of the author, widen the stage and give the
    // rows room, in the manager's modal, which applies them together. The title, the row's link, stays pinned, and its
    // pin is locked.
    await page.getByRole('button', { name: 'View', exact: true }).click();
    await page.getByRole('button', { name: 'Columns' }).click();
    await manager.getByRole('checkbox', { name: 'Slug' }).click();
    await expect(manager.getByRole('button', { name: 'Pin Title' })).toBeDisabled();
    await manager.getByRole('button', { name: 'Move Category up' }).click();
    const width = manager.getByRole('spinbutton', { name: 'Width of Stage' });
    await width.fill('240');
    await width.press('Enter');
    await manager.getByRole('button', { name: 'Comfortable' }).click();
    await applyColumns(page, 'Apply closes the manager');

    const layout = async () => ({
        labels: (await headers().allTextContents()).map((text) => text.trim()),
        titlePosition: await headers()
            .first()
            .evaluate((cell) => getComputedStyle(cell).position),
        stageWidth: await stageWidth(),
        rowHeight: await rowHeight(),
    });
    await expect.poll(rowHeight, 'the rows have more room').not.toBe(defaultHeight);
    const chosen = await layout();
    expect(chosen.labels[0], 'the pinned title comes first').toBe('Title');
    expect(chosen.labels, 'the slug shows').toContain('Slug');
    expect(chosen.labels.indexOf('Category'), 'the category moved ahead of the author').toBe(
        chosen.labels.indexOf('Author') - 1,
    );
    expect(chosen.titlePosition, 'the pinned title sticks as the rest scroll').toBe('sticky');
    expect(chosen.stageWidth, 'the stage takes the width given').not.toBe(defaultStageWidth);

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
    await applyColumns(page, 'Apply closes the manager');
    await expect.poll(rowHeight, 'Reset gives the rows their room again').toBe(defaultHeight);
    // The resource's own layout pins the title, the row's link, ahead of the rest.
    const declared = await layout();
    expect(declared.labels[0], 'Reset keeps the title first, as the table pins it').toBe('Title');
    expect(declared.labels, 'Reset hides the slug again').not.toContain('Slug');
    expect(declared.labels.indexOf('Author'), 'Reset puts the author back ahead of the category').toBe(
        declared.labels.indexOf('Category') - 1,
    );
});

// T42.11: under a CPU four times slower, as in a loaded CI runner.
test('the Columns manager leaves the page once Apply closes it on a slow device', async ({ page }) => {
    await signIn(page, 'admin');
    await page.goto('/admin/forge/posts');
    await rows(page).first().waitFor();
    const cpu = await page.context().newCDPSession(page);
    await cpu.send('Emulation.setCPUThrottlingRate', { rate: 4 });
    const manager = page.getByRole('dialog', { name: 'Columns' });
    // The first Apply shows the slug and the second hides it again, leaving the layout as the other tests find it.
    for (const pass of ['shows', 'hides']) {
        await page.getByRole('button', { name: 'View', exact: true }).click();
        await page.getByRole('button', { name: 'Columns' }).click();
        await manager.getByRole('checkbox', { name: 'Slug' }).click();
        await applyColumns(page, `the Apply that ${pass} the slug closes the manager`);
        await page.keyboard.press('Escape');
    }
    await cpu.send('Emulation.setCPUThrottlingRate', { rate: 1 });
    await expect(columnHeaders(table(page)).filter({ hasText: 'Slug' }), 'the slug is hidden again').toHaveCount(0);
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
