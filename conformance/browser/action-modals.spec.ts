// The posts' record actions: a draft's row shows Publish as a link and a menu with Submit for review, Change author,
// Edit and Delete.
// Change author opens a modal on the post's current author, which stays open when the run halts, asks before a
// half-filled modal closes, and closes once the action has run; Publish opens its modal with the post's description,
// and "Schedule instead" opens its own modal over it. Closing a modal returns the focus to its trigger, and in a short
// window a modal stays within it and scrolls. It creates drafts named for the run, as Linh Tran, the seeded admin,
// hands one over to An Pham, the seeded author, and publishes it.
import { expect, records, staff, test, toast } from './support';

test.use({ storageState: staff('admin') });

test("a draft's actions and their modals", async ({ page, run }) => {
    const title = `Handed over ${run}`;
    const row = records(page.getByRole('table', { name: 'Posts', exact: true })).filter({ hasText: title });

    await page.goto('/admin/forge/posts/create');
    await page.getByLabel('Title', { exact: true }).fill(title);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await toast(page, 'Post created').waitFor();

    // The posts' table shows a row's worded action where it has the room.
    await page.setViewportSize({ width: 1920, height: 900 });
    // A draft's row: Publish as a link, and its menu with Submit for review and Change author, then Edit and Delete.
    await page.goto(`/admin/forge/posts?search=${run}`);
    await expect(row.getByRole('button', { name: 'Publish', exact: true }), 'a draft offers Publish').toHaveCount(1);
    const menu = row.getByRole('button', { name: 'Open actions' });
    await menu.click();
    await expect(page.getByRole('menuitem'), 'the row menu holds the actions, then Edit and Delete').toHaveText([
        'Submit for review',
        'Change author',
        'Edit',
        'Delete',
    ]);

    // Change author: a modal with its heading and description, a relationship select that opens on the post's current
    // author, and its own submit label. Handing the post to the writer who has it halts, and the modal stays open.
    await page.getByRole('menuitem', { name: 'Change author' }).click();
    const modal = page.getByRole('dialog', { name: 'Change author' });
    await expect(
        modal.getByText('The new author can edit, publish and delete it'),
        'the modal shows its description',
    ).toHaveCount(1);
    const author = modal.getByRole('combobox', { name: 'New author' });
    await expect(author, 'the modal opens on the current author').toHaveValue('Linh Tran');
    await modal.getByRole('button', { name: 'Change author' }).click();
    await toast(page, 'Linh Tran already writes this post').waitFor();
    await expect(modal, 'the modal stays open when the run halts').toBeVisible();

    // A half-filled modal asks before it closes, and keeping on editing keeps the user's choice.
    await author.click();
    await page.getByRole('option', { name: 'An Pham', exact: true }).click();
    await page.keyboard.press('Escape');
    const discard = page.getByRole('alertdialog', { name: 'Discard your changes?' });
    await discard.getByRole('button', { name: 'Keep editing' }).click();
    await discard.waitFor({ state: 'detached' });
    await expect(author, 'the modal keeps the choice').toHaveValue('An Pham');
    await modal.getByRole('button', { name: 'Change author' }).click();
    await toast(page, 'Author changed').waitFor();
    await expect(modal, 'the run closes the modal and toasts its result').toHaveCount(0);
    await expect(row, 'the row shows the new author').toContainText('An Pham');
    await expect(menu, "the focus returns to the row's menu").toBeFocused();

    // Discarding a half-filled modal closes it without running.
    await menu.click();
    await page.getByRole('menuitem', { name: 'Change author' }).click();
    await expect(author, 'the modal opens on the new author').toHaveValue('An Pham');
    await author.click();
    await page.getByRole('option', { name: 'Linh Tran', exact: true }).click();
    await modal.getByRole('button', { name: 'Cancel' }).click();
    await discard.getByRole('button', { name: 'Discard changes' }).click();
    await expect(modal, 'Discard closes the modal').toHaveCount(0);
    await expect(row, 'and runs nothing').toContainText('An Pham');
    await expect(menu, "the focus returns to the row's menu").toBeFocused();

    // Publish asks to confirm in its modal, which Cancel closes without running. "Schedule instead" opens its own modal over it, and closing that one returns to Publish's.
    const publish = row.getByRole('button', { name: 'Publish', exact: true });
    await publish.click();
    const confirmation = page.getByRole('dialog', { name: 'Publish' });
    await expect(confirmation.getByLabel('Publish at', { exact: true }), 'the modal shows the fields').toHaveCount(1);
    const scheduleInstead = confirmation.getByRole('button', { name: 'Schedule instead' });
    await scheduleInstead.click();
    const schedule = page.getByRole('dialog', { name: 'Schedule the post' });
    await expect(schedule.getByLabel('Publish on', { exact: true }), 'the footer action opens its modal over Publish').toHaveCount(1);
    await schedule.getByRole('button', { name: 'Cancel' }).click();
    await schedule.waitFor({ state: 'detached' });
    await expect(scheduleInstead, 'the focus returns to the footer action').toBeFocused();
    await confirmation.getByRole('button', { name: 'Cancel' }).click();
    await confirmation.waitFor({ state: 'detached' });
    await expect(publish, 'Cancel returns the focus to the trigger').toBeFocused();
    await publish.click();
    // The modal names the post, and its button says what it does.
    await page
        .getByRole('dialog', { name: `Publish “${title}”` })
        .getByRole('button', { name: 'Publish', exact: true })
        .click();
    await toast(page, 'Published').waitFor();
    await expect(publish, 'Publish runs once confirmed, and a published post no longer offers it').toHaveCount(0);
});

// A modal taller than a short desktop window stays within it and scrolls, so its heading, its fields and its buttons
// all stay within reach while the page behind it is locked.
test('a modal in a short window stays within it and scrolls to its buttons', async ({ page, run }) => {
    const title = `Short window ${run}`;
    await page.goto('/admin/forge/posts/create');
    await page.getByLabel('Title', { exact: true }).fill(title);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await toast(page, 'Post created').waitFor();

    await page.setViewportSize({ width: 1280, height: 320 });
    await page.goto(`/admin/forge/posts?search=${run}`);
    const row = records(page.getByRole('table', { name: 'Posts', exact: true })).filter({ hasText: title });
    await row.getByRole('button', { name: 'Publish', exact: true }).click();
    const modal = page.getByRole('dialog', { name: `Publish “${title}”` });
    await expect(modal).toBeVisible();
    const box = (await modal.boundingBox())!;
    expect(box.y, 'the modal starts inside the window').toBeGreaterThanOrEqual(0);
    expect(box.y + box.height, 'and ends inside it').toBeLessThanOrEqual(320);
    const cancel = modal.getByRole('button', { name: 'Cancel' });
    await cancel.scrollIntoViewIfNeeded();
    await expect(cancel, 'its buttons scroll into view').toBeInViewport();
    await cancel.click();
    await expect(modal).toHaveCount(0);
});

test("a wizard's buttons are the modal's footer, and Enter in a field presses Next", async ({ page, errors }) => {
    errors.allow(/status of 422/);
    await page.goto('/admin/forge/venues/1');
    await page.getByRole('button', { name: 'Schedule a meetup' }).click();
    const modal = page.getByRole('dialog', { name: /Schedule a meetup/ });
    const footer = modal.locator('[data-slot=dialog-footer]');
    await expect(footer.getByRole('button')).toHaveText(['Cancel', 'Next']);
    await modal.getByRole('textbox').first().press('Enter');
    await expect(modal.locator('[aria-invalid=true]').first(), 'the empty step stays, on its error').toBeFocused();
});

test.describe('on a phone', () => {
    test.use({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });

    test("a select near the sheet's foot opens its list above, with room for its options", async ({ page }) => {
        await page.goto('/admin/forge/posts/1');
        await page.getByRole('group', { name: 'Page actions' }).getByRole('button', { name: 'More' }).click();
        await page.getByRole('menuitem', { name: 'Change author' }).click();
        const modal = page.getByRole('dialog', { name: 'Change author' });
        const author = modal.getByRole('combobox', { name: 'New author' });
        await author.click();
        const list = page.getByRole('listbox');
        await expect(list.getByRole('option').first()).toBeVisible();
        const trigger = (await author.boundingBox())!;
        // UI SDK draws the list below its trigger first, and flips it once it has measured the room there.
        const bottom = async () => {
            const box = (await list.boundingBox())!;
            return box.y + box.height;
        };
        await expect.poll(bottom, { message: 'the list flips above its trigger' }).toBeLessThanOrEqual(trigger.y);
        expect((await list.boundingBox())!.height, 'and shows four options or more').toBeGreaterThanOrEqual(4 * 44);
    });
});
