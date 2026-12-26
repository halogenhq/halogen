// Relation managers: a staff member's Posts and Reviews tabs, and a post's Tags, a page of its own behind a tab of the
// post's sub-navigation. A tab's table loads when it first shows and the Tags page's comes with the page; each keeps its
// state in the page's query string under the relation's name, creates and edits in a modal, and links and unlinks
// records. A View page's tab keeps the application's own actions alone.
// It creates a post of An Pham, the seeded author, named for the run; has Minh Nguyen, the seeded editor, review it and
// then not; attaches the "Rust" tag to it and detaches it; and deletes it.
import type { Page } from '@playwright/test';

import { expect, records, staff, test, toast } from './support';

test.use({ storageState: staff('admin') });

const managers = (page: Page) => page.getByRole('region', { name: 'Related records' });
const tab = (page: Page, name: string) => managers(page).getByRole('tab', { name });
const panel = (page: Page) => managers(page).getByRole('tabpanel');
const rows = (page: Page) => records(panel(page).getByRole('table'));

/** Opens the edit page of the staff member whose email is `email`, and returns their key. */
async function editStaff(page: Page, email: string) {
    await page.goto(`/admin/forge/staff?search=${encodeURIComponent(email)}`);
    await records(page.getByRole('table', { name: 'Staff', exact: true }))
        .first()
        .getByRole('link')
        .first()
        .click();
    await page.waitForURL(/\/admin\/forge\/staff\/\d+\/edit/);
    // The tabs load as they scroll into view, below the form.
    await managers(page).scrollIntoViewIfNeeded();
    return page.url().match(/staff\/(\d+)\/edit/)![1];
}

test('relation managers on staff and posts', async ({ page, run }) => {
    const partials: string[] = [];
    page.on('request', (request) => {
        const only = request.headers()['x-inertia-partial-data'];
        if (only) partials.push(only);
    });
    const title = `From the manager ${run}`;
    const renamed = `From the manager, renamed ${run}`;

    /** Narrows the open tab's table to the records of this run. */
    async function search() {
        await panel(page).getByRole('textbox', { name: 'Search', exact: true }).fill(run);
        await expect(rows(page)).toHaveCount(1);
    }

    // A writer's edit page: the first response lists the tabs, and the open tab's table loads as it shows.
    await editStaff(page, 'author@example.com');
    await expect(tab(page, 'Posts'), 'the edit page shows the Posts tab').toBeVisible();
    await expect(tab(page, 'Reviews'), 'and the Reviews tab').toBeVisible();
    await rows(page).first().waitFor();
    expect(partials, 'the Posts table loads in a partial reload of its prop alone').toContain('relationManager:posts');
    await expect(rows(page), "the table shows a page of the writer's posts").toHaveCount(10);
    await expect(panel(page).getByRole('button', { name: 'Next' }), 'which goes by previous and next').toBeEnabled();
    expect(page.url(), 'the page keeps its URL until a tab opens').not.toContain('relation=');

    // Create in a modal: the post is the writer's, and the table reloads alone.
    await panel(page).getByRole('button', { name: 'New' }).click();
    const create = page.getByRole('dialog');
    await create.getByLabel('Title').fill(title);
    await create.getByRole('button', { name: 'Create', exact: true }).click();
    await toast(page, 'Created').first().waitFor();
    await create.waitFor({ state: 'detached' });

    // The table's search lives under the relation's name in the page's query string.
    await search();
    expect(page.url(), 'a search narrows the table, under `posts[search]`').toMatch(/posts(%5B|\[)search(%5D|\])=/);
    await expect(rows(page).first(), 'the created post shows in the table').toContainText(title);

    // Edit in a modal, which starts from the record's values.
    await rows(page).first().getByRole('button', { name: 'Edit' }).click();
    const edit = page.getByRole('dialog');
    await expect(edit.getByLabel('Title'), "the edit modal holds the post's title").toHaveValue(title);
    await edit.getByLabel('Title').fill(renamed);
    await edit.getByRole('button', { name: 'Save changes' }).click();
    await toast(page, 'Saved').first().waitFor();
    // The cut title's tooltip, which the focus back on the row opens, repeats it.
    await expect(panel(page).getByText(renamed).first(), 'the edit saves and the row shows it').toBeVisible();

    // The writer's View page: the row keeps the application's own action, and the built-in writes stay on the edit page.
    await page.goto(`${page.url().split('/edit')[0]}?relation=posts&posts[search]=${encodeURIComponent(run)}`);
    await expect(rows(page)).toHaveCount(1);
    await expect(rows(page).first().getByRole('button', { name: 'Publish' }), 'a draft publishes here').toBeVisible();
    await expect(rows(page).first().getByRole('button', { name: 'Edit' }), 'and has no Edit').toHaveCount(0);
    await expect(panel(page).getByRole('button', { name: 'New' }), 'nor a New button above').toHaveCount(0);
    await expect(panel(page).getByRole('button', { name: 'Export' }), 'where the list exports').toBeVisible();

    // An editor's Reviews: the tab loads when it opens, and assigns and releases the writer's post.
    const editor = await editStaff(page, 'editor@example.com');
    partials.length = 0;
    await tab(page, 'Reviews').click();
    // An opened tab names itself in the URL.
    await page.waitForURL(/relation=reviewed_posts/);
    await panel(page).getByRole('button', { name: 'Add existing' }).waitFor();
    expect(partials, 'the Reviews table loads when its tab opens').toContain('relationManager:reviewed_posts');
    await panel(page).getByRole('button', { name: 'Add existing' }).click();
    const associate = page.getByRole('dialog');
    await associate.getByRole('combobox', { name: 'Posts' }).click();
    await page.keyboard.type(run);
    // A search keeps the option list to the run's post. The list of a multiple select stays open as items toggle.
    await page.getByRole('option', { name: renamed }).click();
    await page.keyboard.press('Escape');
    await associate.getByRole('button', { name: 'Add existing' }).click();
    await toast(page, 'Added').first().waitFor();
    await search();
    await expect(rows(page).first(), 'an associated post shows in the Reviews table').toContainText('An Pham');
    // A danger action waits in the row's menu, never as a link of its own.
    await rows(page).first().getByRole('button', { name: 'Open actions' }).click();
    await page.getByRole('menuitem', { name: 'Remove' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Remove' }).click();
    await toast(page, 'Removed').first().waitFor();
    await expect(rows(page), 'a dissociated post leaves the table').toHaveCount(0);

    // Tags: a post's tags attach and detach, and the tags themselves stay.
    await page.goto(`/admin/forge/posts?search=${run}`);
    await records(page.getByRole('table', { name: 'Posts', exact: true }))
        .first()
        .getByRole('link')
        .first()
        .click();
    await page.waitForURL(/\/admin\/forge\/posts\/\d+\/edit/);
    // The post's tags are a page of their own, which a tab of the post's sub-navigation leads to.
    partials.length = 0;
    await page.getByRole('navigation', { name: 'Pages' }).getByRole('tab', { name: 'Tags' }).click();
    await page.waitForURL(/\/admin\/forge\/posts\/\d+\/tags/);
    await expect(page.getByRole('heading', { level: 1, name: 'Tags' })).toBeVisible();
    const tags = page.getByRole('main');
    await tags.getByRole('button', { name: 'Add existing' }).click();
    expect(partials, 'the Tags page sends its table with the page').not.toContain('relationManager:tags');
    const attach = page.getByRole('dialog');
    await attach.getByRole('combobox', { name: 'Tags' }).click();
    await page.getByRole('option', { name: 'Rust', exact: true }).click();
    await page.keyboard.press('Escape');
    await attach.getByRole('button', { name: 'Add existing' }).click();
    await toast(page, 'Added').first().waitFor();
    await expect(tags.getByText('#rust'), 'an attached tag shows in the Tags table').toBeVisible();
    await records(tags.getByRole('table')).first().getByRole('button', { name: 'Open actions' }).click();
    await page.getByRole('menuitem', { name: 'Remove' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Remove' }).click();
    await toast(page, 'Removed').first().waitFor();
    await expect(records(tags.getByRole('table')), 'a detached tag leaves the table').toHaveCount(0);

    // Delete asks first, then the row goes, as the table reloads alone.
    await editStaff(page, 'author@example.com');
    await search();
    partials.length = 0;
    await rows(page).first().getByRole('button', { name: 'Open actions' }).click();
    await page.getByRole('menuitem', { name: 'Delete' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Delete' }).click();
    await toast(page, 'Post deleted').first().waitFor();
    await expect(rows(page), 'a deleted post leaves the table').toHaveCount(0);
    expect(partials, 'the table reloads alone').toContain('relationManager:posts');

    // A link to the editor's Reviews tab opens it, with its table in the first response.
    partials.length = 0;
    await page.goto(`/admin/forge/staff/${editor}/edit?relation=reviewed_posts`);
    await panel(page).getByRole('button', { name: 'Add existing' }).waitFor();
    expect(partials, 'a link to a tab sends its table with the page').not.toContain('relationManager:reviewed_posts');
});
