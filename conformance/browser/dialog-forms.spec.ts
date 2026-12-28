// The dialogs that hold a form of their own over the page's form: a relationship select's option form and a rich
// editor's custom block. UI SDK renders a dialog where it's put, so each one renders its form outside the page's, which
// would otherwise submit it natively as a GET of the page and drop what the user typed. A tag that the Tags field
// doesn't find is created from the field itself: Enter on what the user typed opens the Create tag dialog with the
// name filled in (P72, audit 11), and saving it keeps the post's title, chooses the tag and gives the focus back to
// the field, as cancelling does; a meetup card's block applies into the editor without leaving the page. No page with
// such a dialog open holds a form inside another. A comment's post is chosen from the posts' own table too, which
// searches in its dialog without a visit. The modal of an action and that of a relation manager stay open under the
// option form of their selects, and choose what it saves.
import type { Page } from '@playwright/test';
import { expect, records, SELECT_RECORD, staff, test, toast } from './support';

test.use({ storageState: staff('admin') });

/** The forms that sit inside another form in the document, which the browser would submit natively. */
const nestedForms = (page: Page) => page.evaluate(() => document.querySelectorAll('form form').length);

const tags = (page: Page) => page.getByRole('combobox', { name: 'Tags', exact: true });

// The Tags field offers to create a tag that it doesn't find as its last option, highlighted, which Enter opens.
async function createFromTags(page: Page, name: string) {
    await tags(page).fill(name);
    await expect(page.getByRole('option', { name: `Create “${name}”` })).toBeVisible();
    await tags(page).press('Enter');
    const dialog = page.getByRole('dialog', { name: 'Create tag' });
    await dialog.waitFor();
    return dialog;
}

test('a tag created from the post form keeps what the post holds', async ({ page, run }) => {
    const title = `Tagged ${run}`;
    await page.goto('/admin/forge/posts/create');
    await page.getByLabel('Title', { exact: true }).fill(title);

    const dialog = await createFromTags(page, `Dialog${run}`);
    await expect(dialog.getByLabel('Name', { exact: true }), 'the dialog takes the name typed').toHaveValue(
        `Dialog${run}`,
    );
    expect(await nestedForms(page), 'the option form sits outside the page form').toBe(0);
    await dialog.getByRole('button', { name: 'Create', exact: true }).click();

    await expect(dialog, 'the save closes the dialog').toHaveCount(0);
    await expect(tags(page), 'the focus returns to the field').toBeFocused();
    await expect(page, 'the page stays where it was, with no query of the dialog').toHaveURL(
        '/admin/forge/posts/create',
    );
    await expect(page.getByLabel('Title', { exact: true }), 'the post keeps its title').toHaveValue(title);
    await expect(page.getByRole('button', { name: `Remove Dialog${run}` }), 'the new tag is chosen').toHaveCount(1);

    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await toast(page, 'Post created').waitFor();
});

test("an option form's errors show in its dialog, and the page keeps its values", async ({ page, run }) => {
    const title = `Untagged ${run}`;
    await page.goto('/admin/forge/posts/create');
    await page.getByLabel('Title', { exact: true }).fill(title);

    const dialog = await createFromTags(page, `Untagged${run}`);
    await dialog.getByLabel('Name', { exact: true }).clear();
    await dialog.getByLabel('Name', { exact: true }).press('Enter');
    await expect(dialog.getByText(/field is required/).first(), 'the errors show in the dialog').toBeVisible();
    await expect(page, 'nothing reloads the page').toHaveURL('/admin/forge/posts/create');
    await expect(page.getByLabel('Title', { exact: true })).toHaveValue(title);
    await dialog.getByRole('button', { name: 'Cancel' }).click();
    await expect(dialog, 'Cancel closes the dialog').toHaveCount(0);
    await expect(tags(page), 'the focus returns to the field').toBeFocused();
});

test("a custom block's dialog applies into the editor without leaving the page", async ({ page, run }) => {
    const title = `Blocked ${run}`;
    await page.goto('/admin/forge/posts/create');
    await page.getByLabel('Title', { exact: true }).fill(title);

    // A toolbar narrower than its tools holds the block menu in its overflow menu.
    const toolbar = page.getByRole('toolbar', { name: 'Formatting of Content' });
    const insert = toolbar.getByRole('button', { name: 'Insert a block' });
    const more = toolbar.getByRole('button', { name: 'More formatting' });
    await expect(insert.or(more).first()).toBeVisible();
    await ((await insert.isVisible()) ? insert : more).click();
    await page.getByRole('menuitem', { name: 'Meetup card' }).click();
    const dialog = page.getByRole('dialog', { name: 'Meetup card' });
    await expect(dialog.getByRole('button', { name: 'Apply' })).toBeVisible();
    expect(await nestedForms(page), 'the block form sits outside the page form').toBe(0);
    await dialog.getByRole('combobox', { name: 'Meetup' }).click();
    await page.getByRole('option').first().click();
    await dialog.getByRole('button', { name: 'Apply' }).click();

    await expect(dialog, 'applying closes the dialog').toHaveCount(0);
    await expect(
        page.getByRole('textbox', { name: 'Content' }).getByRole('button', { name: 'Edit the Meetup card' }),
        'the card is in the editor',
    ).toBeVisible();
    await expect(page, 'applying never submits the page form').toHaveURL('/admin/forge/posts/create');
    await expect(page.getByLabel('Title', { exact: true })).toHaveValue(title);
});

test("a comment's post chosen from the posts' table fills the field", async ({ page }) => {
    await page.goto('/admin/forge/comments/create');
    await page.getByLabel('Author name', { exact: true }).fill('Ada');
    await page.getByRole('button', { name: 'Choose Post from a table', exact: true }).click();
    const dialog = page.getByRole('dialog', { name: 'Choose Post from a table' });
    await dialog.getByRole('textbox', { name: 'Search', exact: true }).fill('React practice');
    const rows = records(dialog.getByRole('table'));
    await expect(rows, 'the search runs in the dialog').toHaveCount(1);
    await expect(rows.first()).toContainText('React 19 in practice');
    expect(await nestedForms(page), 'the dialog sits outside the page form').toBe(0);
    await rows.first().getByRole('checkbox', { name: SELECT_RECORD }).check();
    await dialog.getByRole('button', { name: 'Choose', exact: true }).click();

    await expect(dialog, 'the choice closes the dialog').toHaveCount(0);
    await expect(page.getByRole('combobox', { name: 'Post', exact: true })).toHaveValue('React 19 in practice');
    await expect(page, 'the search stays out of the URL').toHaveURL('/admin/forge/comments/create');
    await expect(page.getByLabel('Author name', { exact: true }), 'the form keeps its values').toHaveValue('Ada');
});

test("a staff member invited from an action's modal is the author it chooses", async ({ page, run }) => {
    const name = `Successor ${run}`;
    await page.goto('/admin/forge/posts?search=React+19');
    const menu = records(page.getByRole('table', { name: 'Posts', exact: true }))
        .first()
        .getByRole('button', { name: 'Open actions' });
    await menu.click();
    await page.getByRole('menuitem', { name: 'Change author' }).click();
    const modal = page.getByRole('dialog', { name: 'Change author' });
    const author = modal.getByRole('combobox', { name: 'New author' });
    await author.fill(name);
    await expect(page.getByRole('option', { name: `Create “${name}”` })).toBeVisible();
    await author.press('Enter');
    const invite = page.getByRole('dialog', { name: 'Create staff member' });
    await expect(invite.getByLabel('Name', { exact: true }), 'the option form takes the name typed').toHaveValue(name);
    expect(await nestedForms(page), "the option form sits outside the modal's").toBe(0);

    await invite.getByRole('button', { name: 'Create', exact: true }).click();
    await expect(invite.getByText(/field is required/).first(), 'the errors show in the option form').toBeVisible();
    await invite.getByLabel('Email', { exact: true }).fill(`successor-${run}@example.com`);
    await invite.getByRole('button', { name: 'Create', exact: true }).click();

    await expect(invite, 'the save closes the option form').toHaveCount(0);
    await expect(modal, "and the action's modal stays open").toBeVisible();
    await expect(author, 'with the new author chosen').toHaveValue(name);
});

test("a tag created from a relation manager's form is one that the post takes", async ({ page, run }) => {
    const tag = `Pitched${run}`;
    await page.goto('/admin/forge/staff?search=author%40example.com');
    await records(page.getByRole('table', { name: 'Staff', exact: true }))
        .first()
        .getByRole('link')
        .first()
        .click();
    await page.waitForURL(/\/admin\/forge\/staff\/\d+\/edit/);
    const managers = page.getByRole('region', { name: 'Related records' });
    await managers.scrollIntoViewIfNeeded();
    await managers.getByRole('tabpanel').getByRole('button', { name: 'New' }).click();
    const pitch = page.getByRole('dialog').filter({ has: page.getByLabel('Title', { exact: true }) });
    await pitch.getByLabel('Title', { exact: true }).fill(`Pitched ${run}`);

    const dialog = await createFromTags(page, tag);
    await dialog.getByRole('button', { name: 'Create', exact: true }).click();
    await expect(dialog, 'the save closes the option form').toHaveCount(0);
    await expect(pitch.getByLabel('Title', { exact: true }), 'the post keeps its title').toHaveValue(`Pitched ${run}`);
    await expect(pitch.getByRole('button', { name: `Remove ${tag}` }), 'the new tag is chosen').toHaveCount(1);
    await pitch.getByRole('button', { name: 'Create', exact: true }).click();
    await toast(page, 'Created').first().waitFor();
});
