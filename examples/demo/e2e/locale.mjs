// E2E for the panel's locale: the demo adds Vietnamese messages and picks the locale from the staff member's own
// `locale`, or else, for a guest, from the browser's `Accept-Language` (`src/admin/mod.rs`). A Vietnamese browser gets
// `<html lang="vi">` and a Vietnamese login page; Minh Nguyen, the seeded editor, works in Vietnamese, with the demo's
// `vi` override of the create toast; the admin works in English on the same browser; and a visit after the editor
// switches to English on their profile follows it.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/locale.mjs
//
// See `support.mjs` for the browser. It creates an approved comment from a reader named for the run, and switches the
// editor's language to English and back.
import { base, check, checkNoErrors, launch, run, watch } from './support.mjs';

const browser = await launch();
const errors = [];
const page = watch(await (await browser.newContext({ locale: 'vi-VN' })).newPage(), errors);

const html = (page, attribute) => page.evaluate((name) => document.documentElement.getAttribute(name), attribute);

/** Chooses the editor's language on their profile and saves it, with the Save button of the profile's language. */
async function chooseLanguage(language, save) {
    await page.goto(`${base}/admin/profile`);
    await page.getByRole('radio', { name: language }).check();
    await page.getByRole('button', { name: save, exact: true }).click();
    await page.waitForLoadState('networkidle');
}

try {
    await page.goto(`${base}/admin/login`);
    check(
        (await html(page, 'lang')) === 'vi' && (await html(page, 'dir')) === 'ltr',
        'the login page is <html lang="vi" dir="ltr">',
    );
    await page.getByText('Đăng nhập vào tài khoản của bạn').waitFor();
    await page.getByLabel('Địa chỉ email').fill('editor@example.com');
    await page.getByLabel('Mật khẩu').fill('password');
    await page.getByRole('button', { name: 'Đăng nhập' }).click();
    await page.waitForURL(`${base}/admin`);
    await page.getByRole('heading', { name: 'Bảng điều khiển' }).waitFor();
    check(true, "the editor's dashboard is in Vietnamese");

    await page.goto(`${base}/admin/comments/create`);
    await page.getByRole('combobox', { name: 'Post', exact: true }).fill('React 19 in practice');
    await page.getByRole('option', { name: 'React 19 in practice', exact: true }).click();
    await page.getByLabel('Author name', { exact: true }).fill(`Độc giả ${run}`);
    await page.getByLabel('Author email', { exact: true }).fill(`doc-gia-${run}@example.net`);
    await page.getByLabel('Body', { exact: true }).fill('Bài viết rất hay, cảm ơn tác giả.');
    await page.getByRole('combobox', { name: 'Status', exact: true }).click();
    await page.getByRole('option', { name: 'Approved', exact: true }).click();
    await page.getByRole('button', { name: 'Tạo', exact: true }).click();
    await page.getByText('Đã tạo.').waitFor();
    check(true, 'the vi override changes the create toast');

    await page.goto(`${base}/admin/comments`);
    await page.getByRole('textbox', { name: 'Tìm kiếm' }).waitFor();
    check(
        (await page.getByText(/^Hiển thị \d+ đến \d+ trong \d+ kết quả$/).count()) === 1,
        'the pagination summary takes the Vietnamese plural form',
    );

    // The admin's own language beats the browser's.
    const admin = watch(await (await browser.newContext({ locale: 'vi-VN' })).newPage(), errors);
    await admin.goto(`${base}/admin/login`);
    await admin.getByLabel('Địa chỉ email').fill('test@example.com');
    await admin.getByLabel('Mật khẩu').fill('password');
    await admin.getByRole('button', { name: 'Đăng nhập' }).click();
    await admin.getByRole('heading', { name: 'Dashboard' }).waitFor();
    check((await html(admin, 'lang')) === 'en', "the admin's English beats the Vietnamese browser");
    await admin.context().close();

    // The catalog is a once prop keyed by its locale, so a visit in another locale fetches that locale's.
    await chooseLanguage('English', 'Lưu thay đổi');
    await page.getByRole('link', { name: 'Posts' }).click();
    await page.waitForURL(`${base}/admin/posts`);
    await page.getByRole('textbox', { name: 'Search' }).waitFor();
    check((await html(page, 'lang')) === 'en', 'once the editor chooses English, a visit sets <html lang="en">');

    await chooseLanguage('Tiếng Việt', 'Save changes');
    await page.getByRole('link', { name: 'Posts' }).click();
    await page.getByRole('textbox', { name: 'Tìm kiếm' }).waitFor();
    check((await html(page, 'lang')) === 'vi', 'and back in Vietnamese once they choose it again');

    checkNoErrors(errors);
} finally {
    await browser.close();
}
