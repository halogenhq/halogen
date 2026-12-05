// Keyboard-first work: the command palette that ⌘K or Ctrl+K opens, with the pages that a moderator may list and the
// records that the staff member opened last, which their logout forgets; `Approve` on the focused row of the Comments
// queue by its `A`; and the sheet that `?` opens, which lists it and whose switch turns single-key shortcuts off. It
// files two pending comments from readers named for the run, and approves one.
import type { Page } from '@playwright/test';

import { expect, logIn, test } from './support';

const palette = (page: Page) => page.getByRole('dialog', { name: 'Command palette' });
const rows = (page: Page) => page.getByRole('table', { name: 'Comments' }).locator('tbody tr[data-record-row]');

/** Files a pending comment from `name` on a seeded post, which leads to its edit page. */
async function filePending(page: Page, name: string) {
    await page.goto('/admin/comments/create');
    await page.getByRole('combobox', { name: 'Post', exact: true }).fill('React 19 in practice');
    await page.getByRole('option', { name: 'React 19 in practice', exact: true }).click();
    await page.getByLabel('Author name', { exact: true }).fill(name);
    await page
        .getByLabel('Author email', { exact: true })
        .fill(`${name.toLowerCase().replaceAll(' ', '.')}@example.net`);
    await page.getByLabel('Body', { exact: true }).fill('Thanks for the write-up.');
    await page.getByRole('combobox', { name: 'Status', exact: true }).click();
    await page.getByRole('option', { name: 'Pending', exact: true }).click();
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/comments\/\d+\/edit$/);
}

test('the palette offers the pages a moderator may list, and the records opened until a logout', async ({
    page,
    browser,
    run,
}) => {
    const moderator = await (await browser.newContext()).newPage();
    await logIn(moderator, 'moderator@example.com');
    await moderator.keyboard.press('ControlOrMeta+k');
    await expect(palette(moderator).getByRole('option', { name: /^Comments/ })).toBeVisible();
    await expect(
        palette(moderator).getByRole('option', { name: /^Staff/ }),
        "the palette leaves out the staff list, which a moderator can't list",
    ).toHaveCount(0);
    await palette(moderator).getByRole('combobox').fill('comm');
    await moderator.keyboard.press('Enter');
    await moderator.waitForURL('/admin/comments');

    const reader = `Keyboard reader ${run}`;
    await logIn(page);
    await filePending(page, reader);
    await page.keyboard.press('ControlOrMeta+k');
    await palette(page).getByRole('option', { name: new RegExp(`^${reader}`) }).click();
    await page.waitForURL(/\/admin\/comments\/\d+\/edit$/);

    await page.getByRole('button', { name: 'Linh Tran' }).click();
    await page.getByRole('menuitem', { name: 'Log out' }).click();
    await page.waitForURL('/admin/login');
    await logIn(page, 'editor@example.com');
    await page.keyboard.press('ControlOrMeta+k');
    await expect(palette(page).getByRole('option').first()).toBeVisible();
    await expect(
        palette(page).getByRole('option', { name: new RegExp(`^${reader}`) }),
        "the next user of the browser sees none of the last one's records",
    ).toHaveCount(0);
});

test('a moderator approves the focused comment with A, until they turn single-key shortcuts off', async ({
    page,
    run,
}) => {
    await logIn(page);
    const [first, second] = [`First reader ${run}`, `Second reader ${run}`];
    await filePending(page, first);
    await filePending(page, second);

    await page.goto(`/admin/comments?search=${encodeURIComponent(run)}`);
    await expect(rows(page)).toHaveCount(2);
    const row = rows(page).filter({ hasText: first });
    await row.getByRole('checkbox').focus();
    await page.keyboard.press('a');
    await page.locator('[data-slot="toast"]').filter({ hasText: 'Comment approved.' }).waitFor();
    await expect(rows(page), 'the approved comment leaves the Pending tab').toHaveCount(1);

    await page.locator('body').click();
    await page.keyboard.press('Shift+Slash');
    const sheet = page.getByRole('dialog', { name: 'Keyboard shortcuts' });
    await expect(sheet.getByText('Approve')).toBeVisible();
    await expect(sheet.getByText('On the row that has the focus')).toBeVisible();
    await sheet.getByRole('switch', { name: 'Single-key shortcuts' }).click();
    await page.keyboard.press('Escape');
    await expect(sheet).toHaveCount(0);

    await rows(page).filter({ hasText: second }).getByRole('checkbox').focus();
    await page.keyboard.press('a');
    await page.waitForLoadState('networkidle');
    await expect(rows(page), 'a single key runs nothing once turned off').toHaveCount(1);
    await page.keyboard.press('Shift+Slash');
    await expect(page.getByRole('dialog', { name: 'Keyboard shortcuts' })).toHaveCount(0);
});
