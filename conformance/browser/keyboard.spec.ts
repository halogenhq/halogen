// Keyboard-first work: the command palette that ⌘K or Ctrl+K opens, with the pages that a moderator may list and the
// records that the staff member opened last, which their logout forgets, and Create post from the Comments queue, which
// leads to the post form; `Approve` on the focused row of the Comments queue by its `A`, then Enter; the queue's rows,
// which the arrow keys move along and Space and `x` select; and the sheet that `?` opens, which lists them and whose
// switch turns single-key shortcuts off; and the focused row's ring, which the Categories list draws above its pinned
// cells. It files pending comments from readers named for the run, and approves one.
import type { Page } from '@playwright/test';

import { expect, logInThroughForm, openDashboard, records, signIn, test, toast } from './support';

/** The palette's name for the seeded moderator and editor, who read the panel in Vietnamese. */
const VI = 'Bảng lệnh';
/** The command palette, by its name in the language that `page`'s staff member reads, English unless given. */
const palette = (page: Page, name = 'Command palette') => page.getByRole('dialog', { name });
const rows = (page: Page) => records(page.getByRole('table', { name: 'Comments' }));

/** Files a pending comment from `name` on a seeded post, which leads to its edit page. */
async function filePending(page: Page, name: string) {
    await page.goto('/admin/forge/comments/create');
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
    await page.waitForURL(/\/admin\/forge\/comments\/\d+\/edit(\?|$)/);
}

test('the palette offers the pages a moderator may list, and the records opened until a logout', async ({
    page,
    browser,
    run,
}) => {
    const moderator = await (await browser.newContext()).newPage();
    await signIn(moderator, 'moderator');
    await openDashboard(moderator);
    await moderator.keyboard.press('ControlOrMeta+k');
    await expect(palette(moderator, VI).getByRole('option', { name: /^Bình luận/ })).toBeVisible();
    await expect(
        palette(moderator, VI).getByRole('option', { name: /^Staff/ }),
        "the palette leaves out the staff list, which a moderator can't list",
    ).toHaveCount(0);
    const input = palette(moderator, VI).getByRole('combobox');
    const comments = palette(moderator, VI).getByRole('option', { name: /^Bình luận/ });
    await input.fill('bình');
    await expect(comments).toBeVisible();
    while ((await input.getAttribute('aria-activedescendant')) !== (await comments.getAttribute('id'))) {
        await moderator.keyboard.press('ArrowDown');
    }
    await moderator.keyboard.press('Enter');
    // The queue opens on the moderator's default view.
    await moderator.waitForURL('/admin/forge/comments?group=&tab=spam');

    const reader = `Keyboard reader ${run}`;
    await logInThroughForm(page, 'admin');
    await filePending(page, reader);
    const title = `Comment by ${reader} on React 19 in practice`;
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(`Edit ${title}`);
    // From the dashboard, so that the wait below waits for the palette's visit, which starts once the palette has
    // closed: on the comment's own page it would still be on its way after the logout.
    await page.goto('/admin/forge');
    await page.getByRole('main').waitFor();
    await page.keyboard.press('ControlOrMeta+k');
    await palette(page)
        .getByRole('option', { name: new RegExp(`^${title}`) })
        .click();
    await page.waitForURL(/\/admin\/forge\/comments\/\d+\/edit(\?|$)/);

    await page.getByRole('button', { name: 'Linh Tran' }).click();
    await page.getByRole('menuitem', { name: 'Log out' }).click();
    await page.waitForURL('/admin/login');
    await logInThroughForm(page, 'editor');
    await page.keyboard.press('ControlOrMeta+k');
    await expect(palette(page, VI).getByRole('option').first()).toBeVisible();
    await expect(
        palette(page, VI).getByRole('option', { name: new RegExp(reader) }),
        "the next user of the browser sees none of the last one's records",
    ).toHaveCount(0);
});

test('the palette starts a post from the comments queue', async ({ page }) => {
    await signIn(page, 'admin');
    await page.goto('/admin/forge/comments');
    await page.getByRole('heading', { level: 1, name: 'Comments' }).waitFor();
    await page.keyboard.press('ControlOrMeta+k');
    await palette(page).getByRole('combobox').fill('create post');
    await palette(page).getByRole('option', { name: 'Create post', exact: true }).click();
    await page.waitForURL('/admin/forge/posts/create');
    await expect(page.getByRole('heading', { level: 1, name: 'Create post' })).toBeVisible();
});

test('a moderator approves the focused comment with A, until they turn single-key shortcuts off', async ({
    page,
    run,
}) => {
    await signIn(page, 'admin');
    await openDashboard(page);
    const [first, second] = [`First reader ${run}`, `Second reader ${run}`];
    await filePending(page, first);
    await filePending(page, second);

    await page.goto(`/admin/forge/comments?search=${encodeURIComponent(run)}`);
    await expect(rows(page)).toHaveCount(2);
    const row = rows(page).filter({ hasText: first });
    await row.getByRole('checkbox').focus();
    await page.keyboard.press('a');
    const approve = page.getByRole('dialog', { name: `Approve ${first}'s comment?` });
    await expect(
        approve.getByRole('button', { name: 'Approve', exact: true }),
        'the modal, which has nothing to fill, opens on its button',
    ).toBeFocused();
    await page.keyboard.press('Enter');
    await toast(page, 'Comment approved.').waitFor();
    await expect(rows(page), 'the approved comment leaves the Pending tab').toHaveCount(1);

    await rows(page).first().focus();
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

test('a moderator moves along the queue by keyboard and selects rows with Space and x', async ({ page, run }) => {
    await signIn(page, 'admin');
    await openDashboard(page);
    const [first, second] = [`Row reader ${run}`, `Next row reader ${run}`];
    await filePending(page, first);
    await filePending(page, second);

    await page.goto(`/admin/forge/comments?search=${encodeURIComponent(run)}`);
    await expect(rows(page)).toHaveCount(2);
    await rows(page).first().getByRole('checkbox').focus();
    await page.keyboard.press('ArrowDown');
    await expect(rows(page).nth(1), '↓ moves the focus to the next row').toBeFocused();
    await page.keyboard.press('Space');
    await expect(rows(page).nth(1).getByRole('checkbox'), 'Space selects the focused row').toBeChecked();
    await page.keyboard.press('ArrowUp');
    await expect(rows(page).first(), '↑ moves it back').toBeFocused();
    await page.keyboard.press('x');
    await expect(rows(page).first().getByRole('checkbox'), 'x selects the focused row').toBeChecked();
    await expect(page.getByRole('region', { name: 'Selected comments' }).getByRole('status')).toHaveText('2 selected');

    await page.keyboard.press('Shift+Slash');
    const sheet = page.getByRole('dialog', { name: 'Keyboard shortcuts' });
    await expect(sheet.getByText('Rows of the table'), 'the sheet lists the keys of the rows').toBeVisible();
    await expect(sheet.getByText('Select the row')).toBeVisible();

    await page.goto('/admin/forge/posts');
    await page.waitForLoadState('networkidle');
    await records(page.getByRole('table', { name: 'Posts' })).first().focus();
    await page.keyboard.press('Enter');
    await expect(page, 'Enter opens the focused row').toHaveURL(/\/posts\/\d+\/edit/);
});

test("the focused row's ring shows on every side, above the pinned cells", async ({ page }) => {
    await signIn(page, 'admin');
    await page.goto('/admin/forge/categories');
    // The list settles first, so that nothing redraws the row under the focus.
    await page.waitForLoadState('networkidle');
    const first = records(page.getByRole('table', { name: 'Categories' })).first();
    await first.getByRole('checkbox').focus();
    await page.keyboard.press('ArrowDown');
    await page.keyboard.press('ArrowUp');
    await expect(first, 'the row takes the focus from the keyboard').toBeFocused();
    const shadows = await first.evaluate((row) =>
        Array.from(row.children, (cell) => ({
            pinned: getComputedStyle(cell).position === 'sticky',
            shadow: getComputedStyle(cell).boxShadow,
        })),
    );
    expect(
        shadows.filter((cell) => cell.pinned).length,
        'the checkbox, the name and the actions are pinned',
    ).toBeGreaterThan(0);
    for (const [index, cell] of shadows.entries()) {
        expect(cell.shadow, `cell ${index + 1} draws its share of the ring`).toContain('inset');
    }
    expect(shadows[0].shadow, 'the first cell draws the start side').toMatch(/2px 2px 0px 0px inset/);
    expect(shadows.at(-1)!.shadow, 'the last cell draws the end side').toMatch(/-2px -2px 0px 0px inset/);
});
