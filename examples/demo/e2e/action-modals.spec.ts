// The posts' record actions: a draft's row shows Publish as a link and a menu with Change author, Edit and Delete.
// Change author opens a modal with a relationship select, which keeps its field errors open and closes once the action
// has run; Publish opens its modal with the confirmation's description and button. Closing a modal returns the focus
// to its trigger. It creates a draft named for the run, hands it over to An Pham, the seeded author, and publishes it.
import { expect, logIn, test } from './support';

test("a draft's actions and their modals", async ({ page, run }) => {
    const title = `Handed over ${run}`;
    const row = page.locator('tbody tr[data-record-row]').filter({ hasText: title });
    await logIn(page);

    await page.goto('/admin/posts/create');
    await page.getByLabel('Title', { exact: true }).fill(title);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.getByText('Post created').waitFor();

    // A draft's row: Publish as a link, and its menu with Change author, then Edit and Delete.
    await page.goto(`/admin/posts?search=${run}`);
    await expect(row.getByRole('button', { name: 'Publish', exact: true }), 'a draft offers Publish').toHaveCount(1);
    const menu = row.getByRole('button', { name: 'Open actions' });
    await menu.click();
    await expect(page.getByRole('menuitem'), 'the row menu holds the actions, then Edit and Delete').toHaveText([
        'Change author',
        'Edit',
        'Delete',
    ]);

    // Change author: a modal with its heading and description, a relationship select and its own submit label.
    await page.getByRole('menuitem', { name: 'Change author' }).click();
    const modal = page.getByRole('dialog', { name: 'Hand the post over' });
    await expect(
        modal.getByText('The new author can edit, publish and delete it.'),
        'the modal shows its description',
    ).toHaveCount(1);
    await modal.getByRole('button', { name: 'Change author' }).click();
    await page.waitForTimeout(500);
    await expect(modal, 'the modal stays open without a new author').toBeVisible();
    await modal.getByRole('combobox', { name: 'New author' }).click();
    await page.getByRole('option', { name: 'An Pham', exact: true }).click();
    await modal.getByRole('button', { name: 'Change author' }).click();
    await page.getByText('Author changed.').waitFor();
    await expect(modal, 'the run closes the modal and toasts its result').toHaveCount(0);
    await expect(row, 'the row shows the new author').toContainText('An Pham');
    await expect(menu, "the focus returns to the row's menu").toBeFocused();

    // Publish asks to confirm in its modal, which Cancel closes without running.
    const publish = row.getByRole('button', { name: 'Publish', exact: true });
    await publish.click();
    const confirmation = page.getByRole('dialog', { name: 'Publish' });
    await expect(
        confirmation.getByText('Are you sure you would like to do this?'),
        "a confirmation's modal asks whether to go on",
    ).toHaveCount(1);
    await expect(confirmation.getByLabel('Publish at'), 'the modal shows the fields').toHaveCount(1);
    await confirmation.getByRole('button', { name: 'Cancel' }).click();
    await confirmation.waitFor({ state: 'detached' });
    await expect(publish, 'Cancel returns the focus to the trigger').toBeFocused();
    await publish.click();
    await page.getByRole('dialog', { name: 'Publish' }).getByRole('button', { name: 'Confirm' }).click();
    await page.getByText('Published.').waitFor();
    await expect(publish, 'Publish runs once confirmed, and a published post no longer offers it').toHaveCount(0);
});
