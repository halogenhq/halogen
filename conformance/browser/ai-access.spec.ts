// The staff's AI access on their profile and their Staff page. Minh Nguyen, the seeded editor, creates a read-only
// token for Claude Code narrowed to Posts and Comments for 30 days: a dialog over the modal first asks him to confirm
// it's him, and the modal then shows the token once, made as he had filled it in, with the panel's MCP URL.
// Dung Hoang, the seeded viewer, is offered Read alone. Bao Le, the seeded contributor, makes a token that Linh Tran,
// the seeded admin, revokes from his Staff page, beside the token he forgot, which the seed keeps. Each token that a
// scenario creates is named for the run and revoked before it ends, so the seed's tokens stay as they were. Minh and
// Bao read the panel in Vietnamese.
import { appCode, audit, expect, logInThroughForm, SECRETS, signIn, STAFF, test, toast } from './support';

const PROFILE = '/admin/forge/profile';

test('an editor creates a read token for Posts and Comments after confirming it is him', async ({ browser, run }) => {
    // A login of its own, which no scenario has confirmed yet.
    const context = await browser.newContext();
    const page = await context.newPage();
    await logInThroughForm(page, 'editor');
    await page.goto(PROFILE);

    const name = `Claude Code ${run}`;
    const section = page.getByRole('region', { name: 'Quyền truy cập của AI' });
    const modal = page.getByRole('dialog', { name: 'Mã mới' });
    await section.getByRole('button', { name: 'Mã mới' }).click();
    await expect(modal.getByRole('checkbox', { name: 'Xem bản ghi' })).toBeChecked();
    await expect(modal.getByRole('checkbox', { name: 'Tạo và sửa bản ghi' })).not.toBeChecked();
    await modal.getByLabel('Tên').fill(name);
    await modal.getByRole('radio', { name: 'Chỉ những mục này' }).check();
    await modal.getByRole('checkbox', { name: 'Bài viết', exact: true }).check();
    await modal.getByRole('checkbox', { name: 'Bình luận', exact: true }).check();
    await modal.getByRole('radio', { name: '30 ngày' }).check();
    await modal.getByRole('button', { name: 'Tạo mã' }).click();

    // He hasn't confirmed it's him lately: the dialog asks for his second factor, and the token is then made at once.
    const question = page.getByRole('dialog', { name: 'Xác nhận đó là bạn' });
    await question.getByLabel('Mã', { exact: true }).fill(appCode(SECRETS[STAFF.editor]));

    const created = page.getByRole('dialog', { name: 'Đã tạo mã' });
    await expect(created.getByLabel('Mã', { exact: true })).toHaveValue(/^halogen_[0-9A-Za-z]{74}$/);
    await expect(created.getByLabel('Địa chỉ cho ứng dụng AI', { exact: true })).toHaveValue(/\/admin\/forge\/mcp$/);
    await audit(page, 'the created token dialog');
    await created.getByRole('button', { name: 'Xong' }).click();

    // The list shows it without its plain text, which no later visit shows again.
    const item = section.getByRole('listitem').filter({ hasText: name });
    await expect(item).toContainText('Xem bản ghi · Bài viết, Bình luận');
    await expect(item).toContainText('Chưa từng dùng');
    await page.reload();
    await expect(page.getByText(/halogen_[0-9A-Za-z]{74}/)).toHaveCount(0);
    await expect(modal).toBeHidden();

    await item.getByRole('button', { name: `Thu hồi ${name}` }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Thu hồi' }).click();
    await toast(page, 'Đã thu hồi mã', 'Thông báo').waitFor();
    await expect(item).toHaveCount(0);
    await context.close();
});

test('a viewer is offered read tokens alone', async ({ page }) => {
    await signIn(page, 'viewer');
    await page.goto(PROFILE);
    await page.getByRole('region', { name: 'AI access' }).getByRole('button', { name: 'New token' }).click();
    const modal = page.getByRole('dialog', { name: 'New token' });
    await expect(modal.getByRole('checkbox', { name: 'View records' })).toBeChecked();
    for (const scope of ['Create and edit records', 'Delete records', 'Run actions']) {
        await expect(modal.getByRole('checkbox', { name: scope })).toHaveCount(0);
    }
});

test("an admin revokes a contributor's token from his Staff page", async ({ browser, page, run }) => {
    // Bao Le makes a token on his profile, past a confirmation with his password.
    const context = await browser.newContext();
    const bao = await context.newPage();
    await bao.goto('/admin/login');
    await bao.getByLabel('Email address').fill('contributor@example.com');
    await bao.getByLabel('Password', { exact: true }).fill('password');
    await bao.getByRole('button', { name: 'Log in', exact: true }).click();
    await bao.waitForURL('/admin/forge');
    await bao.goto(PROFILE);
    const name = `Deploy script ${run}`;
    const modal = bao.getByRole('dialog', { name: 'Mã mới' });
    await bao.getByRole('region', { name: 'Quyền truy cập của AI' }).getByRole('button', { name: 'Mã mới' }).click();
    await modal.getByLabel('Tên').fill(name);
    await modal.getByRole('button', { name: 'Tạo mã' }).click();
    const question = bao.getByRole('dialog', { name: 'Xác nhận đó là bạn' });
    const password = question.getByLabel('Mật khẩu', { exact: true });
    await password.fill('password');
    await password.press('Enter');
    await bao.getByRole('dialog', { name: 'Đã tạo mã' }).getByRole('button', { name: 'Xong' }).click();
    await context.close();

    // Linh finds it on his Staff page, beside the token he forgot, and revokes it. The seed hires its staff in order,
    // so Bao Le, the fourth, is staff member 4.
    await signIn(page, 'admin');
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
