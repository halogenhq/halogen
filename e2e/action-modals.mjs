// E2E for the posts' record actions: a draft's row shows Publish as a link and a menu with Change author, Edit and
// Delete. Change author opens a modal with a relationship select, which keeps its field errors open and closes once
// the action has run; Publish opens its modal with the confirmation's description and button. Closing a modal
// returns the focus to its trigger.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/action-modals.mjs
//
// See `support.mjs` for the browser. It creates a draft named for the run, hands it over to An Pham, the seeded
// author, and publishes it.
import { base, check, checkNoErrors, launch, logIn, run, watch } from './support.mjs';

const browser = await launch();
const errors = [];
const page = watch(await browser.newPage(), errors);

const title = `Handed over ${run}`;
const row = () => page.locator('tbody tr[data-record-row]').filter({ hasText: title });
const isFocused = (locator) => locator.evaluate((element) => element === document.activeElement);

try {
    await logIn(page);

    await page.goto(`${base}/admin/posts/create`);
    await page.getByRole('combobox', { name: 'Author' }).click();
    await page.getByRole('option', { name: 'Linh Tran', exact: true }).click();
    await page.getByLabel('Title', { exact: true }).fill(title);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.getByText('Created.').waitFor();

    // A draft's row: Publish as a link, and its menu with Change author, then Edit and Delete.
    await page.goto(`${base}/admin/posts?search=${run}`);
    await row().waitFor();
    check((await row().getByRole('button', { name: 'Publish', exact: true }).count()) === 1, 'a draft offers Publish');
    const menu = row().getByRole('button', { name: 'Open actions' });
    await menu.click();
    await page.getByRole('menuitem').first().waitFor();
    const items = await page.getByRole('menuitem').allTextContents();
    check(
        JSON.stringify(items) === JSON.stringify(['Change author', 'Edit', 'Delete']),
        `the row menu holds the actions, then Edit and Delete: ${items.join(', ')}`,
    );

    // Change author: a modal with its heading and description, a relationship select and its own submit label.
    await page.getByRole('menuitem', { name: 'Change author' }).click();
    const modal = page.getByRole('dialog', { name: 'Hand the post over' });
    await modal.waitFor();
    check(
        (await modal.getByText('The new author can edit, publish and delete it.').count()) === 1,
        'the modal shows its description',
    );
    await modal.getByRole('button', { name: 'Change author' }).click();
    await page.waitForTimeout(500);
    check(await modal.isVisible(), 'the modal stays open without a new author');
    await modal.getByRole('combobox', { name: 'New author' }).click();
    await page.getByRole('option', { name: 'An Pham', exact: true }).click();
    await modal.getByRole('button', { name: 'Change author' }).click();
    await page.getByText('Author changed.').waitFor();
    await modal.waitFor({ state: 'detached' });
    check(true, 'the run closes the modal and toasts its result');
    await page.waitForFunction(
        (title) =>
            [...document.querySelectorAll('tbody tr[data-record-row]')].some(
                (row) => row.innerText.includes(title) && row.innerText.includes('An Pham'),
            ),
        title,
    );
    check(true, 'the row shows the new author');
    check(await isFocused(menu), "the focus returns to the row's menu");

    // Publish asks to confirm in its modal, which Cancel closes without running.
    const publish = row().getByRole('button', { name: 'Publish', exact: true });
    await publish.click();
    const confirmation = page.getByRole('dialog', { name: 'Publish' });
    await confirmation.waitFor();
    check(
        (await confirmation.getByText('Are you sure you would like to do this?').count()) === 1,
        "a confirmation's modal asks whether to go on",
    );
    check((await confirmation.getByLabel('Publish at').count()) === 1, 'the modal shows the fields');
    await confirmation.getByRole('button', { name: 'Cancel' }).click();
    await confirmation.waitFor({ state: 'detached' });
    check(await isFocused(publish), 'Cancel returns the focus to the trigger');
    await publish.click();
    await page.getByRole('dialog', { name: 'Publish' }).getByRole('button', { name: 'Confirm' }).click();
    await page.getByText('Published.').waitFor();
    await publish.waitFor({ state: 'detached' });
    check(true, 'Publish runs once confirmed, and a published post no longer offers it');

    checkNoErrors(errors);
} finally {
    await browser.close();
}
