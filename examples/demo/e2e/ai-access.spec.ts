// The staff's AI access on their profile and their Staff page. Minh Nguyen, the seeded editor, creates a read-only
// token for Claude Code narrowed to Posts and Comments for 30 days: New token first leads to the confirm page, which
// returns to his profile with the modal open again, and the modal then shows the token once with the panel's MCP URL.
// Dung Hoang, the seeded viewer, is offered Read alone. Bao Le, the seeded contributor, makes a token that Linh Tran,
// the seeded admin, revokes from his Staff page, beside the token he forgot, which the seed keeps. Each token that a
// scenario creates is named for the run and revoked before it ends, so the seed's tokens stay as they were.
import { SECRETS, audit, expect, freshCode, logIn, passChallenge, test, toast } from './support';

const PROFILE = '/admin/forge/profile';

test('an editor creates a read token for Posts and Comments after confirming it is him', async ({ browser, errors, run }) => {
    // New token's request answers 423 until he confirms, which the browser logs.
    errors.allow(/status of 423/);
    // A login of its own, which no scenario has confirmed yet.
    const context = await browser.newContext();
    const page = await context.newPage();
    await page.goto('/admin/login');
    await page.getByLabel('Email address').fill('editor@example.com');
    await page.getByLabel('Password', { exact: true }).fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await passChallenge(page, 'editor@example.com');
    await page.goto(PROFILE);

    const name = `Claude Code ${run}`;
    const section = page.getByRole('region', { name: 'AI access' });
    const modal = page.getByRole('dialog', { name: 'New token' });
    await section.getByRole('button', { name: 'New token' }).click();
    await modal.getByLabel('Name').fill(name);
    await modal.getByRole('button', { name: 'Create token' }).click();

    // No recent confirmation: the confirm page asks for his app's code, then New token opens again on his profile.
    await page.waitForURL((url) => url.pathname === '/admin/confirm-password');
    await page.getByLabel('Code', { exact: true }).fill(await freshCode(page, SECRETS['editor@example.com']));
    await page.waitForURL((url) => url.pathname === PROFILE);
    await expect(modal).toBeVisible();
    // The open modal drops the query that reopened it, so a reload leaves it closed.
    await expect(page).toHaveURL((url) => url.pathname === PROFILE && !url.searchParams.has('new_token'));

    await expect(modal.getByRole('checkbox', { name: 'Read' })).toBeChecked();
    await expect(modal.getByRole('checkbox', { name: 'Write' })).not.toBeChecked();
    await modal.getByLabel('Name').fill(name);
    await modal.getByRole('radio', { name: 'Chosen resources' }).check();
    await modal.getByRole('checkbox', { name: 'Posts' }).check();
    await modal.getByRole('checkbox', { name: 'Comments' }).check();
    await modal.getByRole('radio', { name: '30 days' }).check();
    await modal.getByRole('button', { name: 'Create token' }).click();

    const created = page.getByRole('dialog', { name: 'Token created' });
    await expect(created.getByLabel('Token', { exact: true })).toHaveValue(/^halogen_[0-9A-Za-z]{74}$/);
    await expect(created.getByLabel('MCP server URL', { exact: true })).toHaveValue(/\/admin\/mcp$/);
    await audit(page, 'the created token dialog');
    await created.getByRole('button', { name: 'Done' }).click();

    // The list shows it without its plain text, which no later visit shows again.
    const item = section.getByRole('listitem').filter({ hasText: name });
    await expect(item).toContainText('Read · Posts, Comments');
    await expect(item).toContainText('Never used');
    await page.reload();
    await expect(page.getByText(/halogen_[0-9A-Za-z]{74}/)).toHaveCount(0);
    await expect(modal).toBeHidden();

    // Minh works in Vietnamese, whose catalog names the toasts' region; the AI access keeps the panel's English.
    await item.getByRole('button', { name: `Revoke ${name}` }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Revoke' }).click();
    await toast(page, 'Token revoked', 'Thông báo').waitFor();
    await expect(item).toHaveCount(0);
    await context.close();
});

test('a viewer is offered read tokens alone', async ({ page }) => {
    await logIn(page, 'viewer@example.com');
    await page.goto(PROFILE);
    await page.getByRole('region', { name: 'AI access' }).getByRole('button', { name: 'New token' }).click();
    const modal = page.getByRole('dialog', { name: 'New token' });
    await expect(modal.getByRole('checkbox', { name: 'Read' })).toBeChecked();
    for (const scope of ['Write', 'Delete', 'Actions']) {
        await expect(modal.getByRole('checkbox', { name: scope })).toHaveCount(0);
    }
});

test("an admin revokes a contributor's token from his Staff page", async ({ browser, errors, page, run }) => {
    // Bao Le makes a token on his profile, past a confirmation with his password. New token's request answers 423
    // until he confirms, which the browser logs.
    errors.allow(/status of 423/);
    const context = await browser.newContext();
    const bao = await context.newPage();
    await bao.goto('/admin/login');
    await bao.getByLabel('Email address').fill('contributor@example.com');
    await bao.getByLabel('Password', { exact: true }).fill('password');
    await bao.getByRole('button', { name: 'Log in' }).click();
    await bao.waitForURL('/admin/forge');
    await bao.goto(PROFILE);
    const name = `Deploy script ${run}`;
    const modal = bao.getByRole('dialog', { name: 'New token' });
    await bao.getByRole('region', { name: 'AI access' }).getByRole('button', { name: 'New token' }).click();
    await modal.getByLabel('Name').fill(name);
    await modal.getByRole('button', { name: 'Create token' }).click();
    await bao.waitForURL((url) => url.pathname === '/admin/confirm-password');
    await bao.getByLabel('Password', { exact: true }).fill('password');
    await bao.getByRole('button', { name: 'Confirm' }).click();
    await bao.waitForURL((url) => url.pathname === PROFILE);
    await modal.getByLabel('Name').fill(name);
    await modal.getByRole('button', { name: 'Create token' }).click();
    await bao.getByRole('dialog', { name: 'Token created' }).getByRole('button', { name: 'Done' }).click();
    await context.close();

    // Linh finds it on his Staff page, beside the token he forgot, and revokes it. The seed hires its staff in order,
    // so Bao Le, the fourth, is staff member 4.
    await logIn(page);
    await page.goto('/admin/forge/staff/4');
    const section = page.getByRole('region', { name: 'AI access' });
    await expect(section.getByRole('listitem').filter({ hasText: 'Old laptop script' })).toBeVisible();
    await expect(section.getByRole('button', { name: 'New token' })).toHaveCount(0);
    const item = section.getByRole('listitem').filter({ hasText: name });
    await item.getByRole('button', { name: `Revoke ${name}` }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Revoke' }).click();
    await toast(page, 'Token revoked').waitFor();
    await expect(item).toHaveCount(0);
});
