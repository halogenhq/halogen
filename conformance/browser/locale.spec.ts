// The panel's locale: the demo adds Vietnamese messages and picks the locale from the staff member's own `locale`, or
// else, for a guest, from the browser's `Accept-Language` (`src/admin/mod.rs`). A Vietnamese browser gets
// `<html lang="vi">` and a Vietnamese login page; Minh Nguyen, the seeded editor, works in Vietnamese, with the demo's
// `vi` override of the create toast; the admin works in English on the same browser; and a visit after the editor
// switches to English on their profile follows it. It creates an approved comment from a reader named for the run,
// and switches the editor's language to English and back. The editor and the admin answer their second factor's
// challenge with their authenticator app.
import type { Page } from '@playwright/test';

import { expect, passChallenge, test, toast } from './support';

test.use({ locale: 'vi-VN' });

/**
 * Chooses the editor's language on their profile and saves it with the Save button of the profile's language, `save`,
 * then waits for the profile to come back in the chosen one, whose Save button reads `saved`: a visit that started
 * before the save had answered would cancel it.
 */
async function chooseLanguage(page: Page, language: string, save: string, saved: string) {
    await page.goto('/admin/forge/profile');
    await page.getByRole('radio', { name: language }).check();
    await page.getByRole('button', { name: save, exact: true }).click();
    await page.getByRole('button', { name: saved, exact: true }).waitFor();
}

test("a Vietnamese browser and the editor's language", async ({ page, browser, run }) => {
    const html = page.getByRole('document');
    await page.goto('/admin/login');
    await expect(html, 'the login page is <html lang="vi">').toHaveAttribute('lang', 'vi');
    await expect(html, 'and dir="ltr"').toHaveAttribute('dir', 'ltr');
    await page.getByText('Đăng nhập vào tài khoản của bạn').waitFor();
    await page.getByLabel('Địa chỉ email').fill('editor@example.com');
    await page.getByLabel('Mật khẩu', { exact: true }).fill('password');
    await page.getByRole('button', { name: 'Đăng nhập' }).click();
    await passChallenge(page, 'editor@example.com', 'Mã');
    await page.waitForURL('/admin/forge');
    await expect(
        page.getByRole('heading', { name: 'Bảng điều khiển' }),
        "the editor's dashboard is in Vietnamese",
    ).toBeVisible();

    await page.goto('/admin/forge/comments/create');
    await page.getByRole('combobox', { name: 'Bài viết', exact: true }).fill('React 19 in practice');
    await page.getByRole('option', { name: 'React 19 in practice', exact: true }).click();
    await page.getByLabel('Tên người bình luận', { exact: true }).fill(`Độc giả ${run}`);
    await page.getByLabel('Email người bình luận', { exact: true }).fill(`doc-gia-${run}@example.net`);
    await page.getByLabel('Nội dung', { exact: true }).fill('Bài viết rất hay, cảm ơn tác giả.');
    await page.getByRole('combobox', { name: 'Trạng thái', exact: true }).click();
    await page.getByRole('option', { name: 'Đã duyệt', exact: true }).click();
    await page.getByRole('button', { name: 'Tạo', exact: true }).click();
    await expect(toast(page, /Đã tạo bình luận/i, 'Thông báo'), 'the vi override changes the create toast').toBeVisible();

    await page.goto('/admin/forge/posts');
    await page.getByRole('textbox', { name: 'Tìm kiếm' }).waitFor();
    await expect(
        page.getByText(/^\d+ đến \d+ trong \d+$/),
        'the pagination summary takes the Vietnamese plural form',
    ).toHaveCount(1);

    // The admin's own language beats the browser's.
    const admin = await browser.newPage();
    await admin.goto('/admin/login');
    await admin.getByLabel('Địa chỉ email').fill('test@example.com');
    await admin.getByLabel('Mật khẩu', { exact: true }).fill('password');
    await admin.getByRole('button', { name: 'Đăng nhập' }).click();
    await passChallenge(admin, 'test@example.com', 'Mã');
    await admin.getByRole('heading', { name: 'Dashboard' }).waitFor();
    await expect(admin.getByRole('document'), "the admin's English beats the Vietnamese browser").toHaveAttribute(
        'lang',
        'en',
    );
    await admin.context().close();

    // Each locale's messages are a module of their own, which the visit loads before its page shows.
    const english = page.waitForResponse((response) => new URL(response.url()).pathname === '/admin/lang/en.js');
    await chooseLanguage(page, 'English', 'Lưu thay đổi', 'Save changes');
    expect((await english).ok(), "the visit loads English's messages").toBe(true);
    await page.getByRole('link', { name: 'Posts', exact: true }).click();
    await page.waitForURL('/admin/forge/posts');
    await page.getByRole('textbox', { name: 'Search' }).waitFor();
    await expect(html, 'once the editor chooses English, a visit sets <html lang="en">').toHaveAttribute('lang', 'en');

    await chooseLanguage(page, 'Tiếng Việt', 'Save changes', 'Lưu thay đổi');
    await page.getByRole('link', { name: 'Bài viết', exact: true }).click();
    await page.getByRole('textbox', { name: 'Tìm kiếm' }).waitFor();
    await expect(html, 'and back in Vietnamese once they choose it again').toHaveAttribute('lang', 'vi');
});
