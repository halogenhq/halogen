// E2E for relation managers (P9): a staff member's Posts and Reviews tabs and a post's Tags tab. Each tab's table
// loads when the tab first shows, keeps its state in the page's query string under the relation's name, creates and
// edits in a modal, and links and unlinks records.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/relation-managers.mjs
//
// See `support.mjs` for the browser. It creates a post of An Pham, the seeded author, named for the run; has Minh
// Nguyen, the seeded editor, review it and then not; attaches the "Rust" tag to it and detaches it; and deletes it.
import { base, check, checkNoErrors, launch, logIn, run, watch } from './support.mjs';

const browser = await launch();
const errors = [];
const page = watch(await browser.newPage(), errors);
const partials = [];
page.on('request', (request) => {
    const only = request.headers()['x-inertia-partial-data'];
    if (only) partials.push(only);
});

const managers = () => page.getByRole('region', { name: 'Related records' });
const tab = (name) => managers().getByRole('tab', { name });
const panel = () => managers().getByRole('tabpanel');
const rows = () => panel().locator('tr[data-record-row]');
const rowCount = (count) =>
    page.waitForFunction(
        (count) => document.querySelectorAll('[role=tabpanel] tr[data-record-row]').length === count,
        count,
    );
const toast = (text) => page.locator('[data-sonner-toast]', { hasText: text }).first().waitFor();
const title = `From the manager ${run}`;
const renamed = `From the manager, renamed ${run}`;

/** Opens the edit page of the staff member whose email is `email`, and returns their key. */
async function editStaff(email) {
    await page.goto(`${base}/admin/staff?search=${encodeURIComponent(email)}`);
    await page.locator('tr[data-record-row] a[href$="/edit"]').first().click();
    await page.waitForURL(/\/admin\/staff\/\d+\/edit/);
    // The tabs load as they scroll into view, below the form.
    await managers().scrollIntoViewIfNeeded();
    return page.url().match(/staff\/(\d+)\/edit/)[1];
}

/** Narrows the open tab's table to the records of this run. */
async function search() {
    await panel().getByRole('textbox', { name: 'Search' }).fill(run);
    await rowCount(1);
}

try {
    await logIn(page);

    // A writer's edit page: the first response lists the tabs, and the open tab's table loads as it shows.
    await editStaff('author@example.com');
    check(await tab('Posts').isVisible(), 'the edit page shows the Posts tab');
    check(await tab('Reviews').isVisible(), 'and the Reviews tab');
    await rows().first().waitFor();
    check(partials.includes('relationManager:posts'), 'the Posts table loads in a partial reload of its prop alone');
    check(
        (await rows().count()) === 10 && (await panel().getByRole('button', { name: 'Next' }).isEnabled()),
        "the table shows a page of the writer's posts, which goes by previous and next",
    );
    check(!page.url().includes('relation='), 'the page keeps its URL until a tab opens');

    // Create in a modal: the post is the writer's, and the table reloads alone.
    await panel().getByRole('button', { name: 'New' }).click();
    const create = page.getByRole('dialog');
    await create.getByLabel('Title').fill(title);
    await create.getByRole('button', { name: 'Create' }).click();
    await toast('Created.');
    await create.waitFor({ state: 'detached' });

    // The table's search lives under the relation's name in the page's query string.
    await search();
    check(/posts(%5B|\[)search(%5D|\])=/.test(page.url()), 'a search narrows the table, under `posts[search]`');
    check((await rows().first().innerText()).includes(title), 'the created post shows in the table');

    // Edit in a modal, which starts from the record's values.
    await rows().first().getByRole('button', { name: 'Edit' }).click();
    const edit = page.getByRole('dialog');
    check((await edit.getByLabel('Title').inputValue()) === title, "the edit modal holds the post's title");
    await edit.getByLabel('Title').fill(renamed);
    await edit.getByRole('button', { name: 'Save changes' }).click();
    await toast('Saved.');
    await panel().getByText(renamed).waitFor();
    check(true, 'the edit saves and the row shows it');

    // An editor's Reviews: the tab loads when it opens, and assigns and releases the writer's post.
    const editor = await editStaff('editor@example.com');
    partials.length = 0;
    await tab('Reviews').click();
    await page.waitForURL(/relation=reviewed_posts/);
    check(true, 'an opened tab names itself in the URL');
    await panel().getByRole('button', { name: 'Associate' }).waitFor();
    check(partials.includes('relationManager:reviewed_posts'), 'the Reviews table loads when its tab opens');
    await panel().getByRole('button', { name: 'Associate' }).click();
    const associate = page.getByRole('dialog');
    await associate.getByRole('combobox', { name: 'Posts' }).click();
    await page.keyboard.type(run);
    // A search keeps the option list to the run's post, and choosing it closes the list.
    await page.getByRole('option', { name: renamed }).click();
    await associate.getByRole('button', { name: 'Associate' }).click();
    await toast('Associated.');
    await search();
    check((await rows().first().innerText()).includes('An Pham'), 'an associated post shows in the Reviews table');
    await rows().first().getByRole('button', { name: 'Dissociate' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Dissociate' }).click();
    await toast('Dissociated.');
    await rowCount(0);
    check(true, 'a dissociated post leaves the table');

    // Tags: a post's tags attach and detach, and the tags themselves stay.
    await page.goto(`${base}/admin/posts?search=${run}`);
    await page.locator('tr[data-record-row] a[href$="/edit"]').first().click();
    await page.waitForURL(/\/admin\/posts\/\d+\/edit/);
    // The post's form is long, so its Tags table loads once the tab scrolls into view.
    await page.waitForTimeout(500);
    check(!partials.includes('relationManager:tags'), 'a tab below the fold waits to load');
    await managers().scrollIntoViewIfNeeded();
    await panel().getByRole('button', { name: 'Attach' }).click();
    check(partials.includes('relationManager:tags'), 'and loads once it scrolls into view');
    const attach = page.getByRole('dialog');
    await attach.getByRole('combobox', { name: 'Tags' }).click();
    await page.getByRole('option', { name: 'Rust', exact: true }).click();
    await page.keyboard.press('Escape');
    await attach.getByRole('button', { name: 'Attach' }).click();
    await toast('Attached.');
    await panel().getByText('#rust').waitFor();
    check(true, 'an attached tag shows in the Tags table');
    await rows().first().getByRole('button', { name: 'Detach' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Detach' }).click();
    await toast('Detached.');
    await rowCount(0);
    check(true, 'a detached tag leaves the table');

    // Delete asks first, then the row goes, as the table reloads alone.
    await editStaff('author@example.com');
    await search();
    partials.length = 0;
    await rows().first().getByRole('button', { name: 'Delete' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Delete' }).click();
    await toast('Deleted.');
    await rowCount(0);
    check(partials.includes('relationManager:posts'), 'a deleted post leaves the table, which reloads alone');

    // A link to the editor's Reviews tab opens it, with its table in the first response.
    partials.length = 0;
    await page.goto(`${base}/admin/staff/${editor}/edit?relation=reviewed_posts`);
    await panel().getByRole('button', { name: 'Associate' }).waitFor();
    check(!partials.includes('relationManager:reviewed_posts'), 'a link to a tab sends its table with the page');

    checkNoErrors(errors);
} finally {
    await browser.close();
}
