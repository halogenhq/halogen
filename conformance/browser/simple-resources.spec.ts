// A simple resource: the Tags list creates and edits its tags in a modal, whose URL a reload or a shared link opens
// again, and a save from the modal that another save overtook asks which value to keep, as an edit page does. It
// creates a tag named for the run.
import type { Browser, Page } from '@playwright/test';

import { expect, openDashboard, records, sessionFile, test, toast } from './support';

/** A logged-in session of its own, with its own cookies. */
async function session(browser: Browser) {
    const page = await browser.newPage({ storageState: sessionFile('admin') });
    await openDashboard(page);
    return page;
}

const modal = (page: Page, name: string | RegExp) => page.getByRole('dialog', { name });
const tags = (page: Page) => page.getByRole('table', { name: 'Tags', exact: true });

/** Opens the edit modal of the tag whose handle is `handle` from its row, and returns its URL. */
async function openTag(page: Page, handle: string) {
    await page.goto(`/admin/forge/tags?search=${handle}`);
    await records(tags(page)).first().getByRole('link').first().click();
    await page.waitForURL(/\/admin\/forge\/tags\?.*edit=\d+/);
    await expect(modal(page, /^Edit /)).toBeVisible();
    return page.url();
}

test("the list's modal creates and edits a tag, and a stale save asks", async ({ browser, run }) => {
    const mine = await session(browser);
    const theirs = await session(browser);
    const handle = `simple${run}`;

    // The New button opens the create modal on the list, at a URL of its own.
    await mine.goto('/admin/forge/tags');
    await mine.getByRole('link', { name: 'New tag' }).click();
    await mine.waitForURL('/admin/forge/tags?create=1');
    const create = modal(mine, 'Create tag');
    await create.getByLabel('Name', { exact: true }).fill(`Simple${run}`);
    await expect(create.getByLabel('Handle', { exact: true }), 'the handle follows the name').toHaveValue(handle);
    await create.getByRole('button', { name: 'Create', exact: true }).click();
    await toast(mine, 'Tag created').waitFor();
    await expect(create, 'a save closes the modal').toBeHidden();
    await expect(mine, "and drops it from the list's URL").toHaveURL('/admin/forge/tags');
    await expect(mine.getByRole('heading', { level: 1 }), 'the list stays where it was').toHaveText('Tags');

    // A reload of the edit modal's URL opens it again, on the record.
    const edit = await openTag(mine, handle);
    await mine.reload();
    await expect(modal(mine, `Edit Simple${run}`).getByLabel('Name', { exact: true })).toHaveValue(`Simple${run}`);
    await theirs.goto(edit);

    // They rename the tag first: this session's rename asks which name to keep, and keeps its own.
    const theirModal = modal(theirs, /^Edit /);
    await theirModal.getByLabel('Name', { exact: true }).fill(`Their${run}`);
    await theirModal.getByRole('button', { name: 'Save changes', exact: true }).click();
    await toast(theirs, 'Tag saved').waitFor();
    const myModal = modal(mine, /^Edit /);
    await myModal.getByLabel('Name', { exact: true }).fill(`Mine${run}`);
    await myModal.getByRole('button', { name: 'Save changes', exact: true }).click();
    const dialog = mine.getByRole('alertdialog');
    await expect(dialog.getByText('Someone else saved changes first'), 'the version check catches it').toBeVisible();
    // The name and the handle that follows it both changed on each side.
    for (const keep of await dialog.getByRole('radio', { name: 'Keep mine' }).all()) await keep.click();
    await dialog.getByRole('button', { name: 'Save', exact: true }).click();
    await toast(mine, 'Tag saved').waitFor();
    // The list keeps its search for the old handle, which the kept one no longer matches.
    await mine.goto(`/admin/forge/tags?search=mine${run}`);
    await expect(records(tags(mine)).filter({ hasText: `Mine${run}` }), 'the list shows the kept name').toHaveCount(1);
});
