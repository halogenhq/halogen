// Optimistic approval: a moderator's Approve shows the comment approved on its row at once, before the server answers,
// and puts the row back with the refusal as a toast when the policy denies the run, here because an admin moved the
// moderator to the authors' desk while their queue was open. It files a pending comment from a reader named for the
// run, and gives the seeded moderator their role back as it ends. The moderator works in Vietnamese, so the panel's own
// words are the demo's `vi` catalog's.
import type { Browser, Page } from '@playwright/test';

import { catalog } from './backend';
import { SECRETS, expect, freshCode, logIn, records, test, toast } from './support';

const rows = (page: Page) => records(page.getByRole('table', { name: 'Comments' }));

/** Files a pending comment from `name` on a seeded post. */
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
    await page.getByRole('button', { name: 'Tạo', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/comments\/\d+\/edit$/);
    await expect(page.getByLabel('Author name', { exact: true })).toHaveValue(name);
    await page.waitForLoadState('networkidle');
}

/**
 * Gives the seeded moderator `role`, as an admin does with Change role on the Staff list. The first change in a while
 * asks the admin to confirm it's them with their app's code, then opens the modal again for the change.
 */
async function assignModeratorRole(browser: Browser, role: string) {
    const admin = await browser.newPage();
    await logIn(admin);
    await admin.goto(`/admin/forge/staff?search=${encodeURIComponent('moderator@example.com')}`);
    const modal = admin.getByRole('dialog', { name: 'Change their role' });
    const change = async () => {
        await modal.getByRole('combobox', { name: 'Role' }).click();
        await admin.getByRole('option', { name: role, exact: true }).click();
        await modal.getByRole('button', { name: 'Change role' }).click();
    };
    await records(admin.getByRole('table', { name: 'Staff', exact: true }))
        .first()
        .getByRole('button', { name: 'Open actions' })
        .click();
    await admin.getByRole('menuitem', { name: 'Change role' }).click();
    await change();
    const changed = toast(admin, 'Role changed.');
    const confirm = admin.getByRole('heading', { name: "Confirm it's you" });
    await changed.or(confirm).first().waitFor();
    if (await confirm.isVisible()) {
        await admin.getByLabel('Code', { exact: true }).fill(await freshCode(admin, SECRETS['test@example.com']));
        await admin.waitForURL((url) => url.pathname === '/admin/forge/staff');
        await change();
    }
    await changed.waitFor();
    await admin.close();
}

test("a moderator's approval shows at once, and rolls back with a toast when the policy denies it", async ({
    page,
    browser,
    errors,
    run,
}) => {
    // The browser reports the run's 403, which the scenario causes.
    errors.allow(/403/);
    const reader = `Optimistic reader ${run}`;
    await logIn(page, 'moderator@example.com');
    await filePending(page, reader);
    await page.goto(`/admin/forge/comments?tab=pending&search=${encodeURIComponent(run)}`);
    const row = rows(page).filter({ hasText: reader });
    await expect(row, 'the Pending tab holds the comment').toContainText('Pending');

    // The modal reads the comment as the moderator opens it, before the admin moves them.
    await row.getByRole('button', { name: 'Approve', exact: true }).click();
    const approve = page.getByRole('dialog', { name: `Approve ${reader}'s comment?` });
    await expect(approve.getByRole('button', { name: 'Approve', exact: true })).toBeFocused();

    try {
        await assignModeratorRole(browser, 'Author');

        // The run waits at the network until the row showed it, so that the row's first answer is the page's own.
        let release = () => {};
        const held = new Promise<void>((resolve) => (release = resolve));
        await page.route('**/admin/forge/comments/*/actions/approve**', async (route) => {
            await held;
            await route.continue();
        });
        await approve.getByRole('button', { name: 'Approve', exact: true }).click();
        await expect(approve, 'the modal closes as the run starts').toHaveCount(0);
        await expect(row, 'the row shows the comment approved at once').toContainText('Approved');
        release();

        const title = catalog('vi')['errors.forbidden'];
        await expect(toast(page, title, 'Thông báo').getByText(title, { exact: true })).toBeVisible();
        await expect(row, 'the row rolls back to the comment as the server kept it').toContainText('Pending');
        await expect(page, 'the page stays on the queue rather than the error page').toHaveURL(/\/admin\/forge\/comments\?/);
    } finally {
        await assignModeratorRole(browser, 'Moderator');
    }
});
