// E2E for the panel's locale: the demo adds Vietnamese messages and picks the locale from the browser's
// `Accept-Language` (`src/admin/mod.rs`). A Vietnamese browser gets `<html lang="vi">`, the Vietnamese pages and the
// `vi` override of the create toast, and a visit after the browser switches to English follows it.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/locale.mjs
//
// playwright-core is not a dependency of the repo: install it in a scratch directory. The script
// uses the Chromium in Playwright's cache unless CHROMIUM names an executable. It creates an
// announcement.
import { readdirSync } from 'node:fs';
import { createRequire } from 'node:module';
import { homedir } from 'node:os';
import { join } from 'node:path';

const require = createRequire(import.meta.url);
const { chromium } = require(process.env.PLAYWRIGHT_CORE ?? 'playwright-core');
const base = process.env.BASE_URL ?? 'http://127.0.0.1:8001';

function chromiumPath() {
    if (process.env.CHROMIUM) return process.env.CHROMIUM;
    const cache = join(homedir(), 'Library/Caches/ms-playwright');
    const dir = readdirSync(cache).find((name) => /^chromium-\d+$/.test(name));
    if (!dir) throw new Error(`No Chromium in ${cache}; set CHROMIUM`);
    return process.platform === 'darwin'
        ? join(cache, dir, 'chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing')
        : join(cache, dir, 'chrome-linux64/chrome');
}

function check(condition, message) {
    if (!condition) throw new Error(`Failed: ${message}`);
    console.log(`ok - ${message}`);
}

const browser = await chromium.launch({ executablePath: chromiumPath() });
const context = await browser.newContext({ locale: 'vi-VN' });
const page = await context.newPage();
const errors = [];
page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
page.on('pageerror', (error) => errors.push(error.message));

const html = (attribute) => page.evaluate((name) => document.documentElement.getAttribute(name), attribute);

try {
    await page.goto(`${base}/admin/login`);
    check((await html('lang')) === 'vi' && (await html('dir')) === 'ltr', 'the login page is <html lang="vi" dir="ltr">');
    await page.getByText('Đăng nhập vào tài khoản của bạn').waitFor();
    await page.getByLabel('Địa chỉ email').fill('test@example.com');
    await page.getByLabel('Mật khẩu').fill('password');
    await page.getByRole('button', { name: 'Đăng nhập' }).click();
    await page.waitForURL(`${base}/admin`);
    await page.getByRole('heading', { name: 'Bảng điều khiển' }).waitFor();
    check(true, 'the dashboard is in Vietnamese');

    await page.goto(`${base}/admin/announcements/create`);
    await page.getByLabel('Title', { exact: true }).fill('Thông báo');
    await page.locator('form').getByRole('switch').click();
    await page.getByRole('button', { name: 'Tạo', exact: true }).click();
    await page.getByText('Đã tạo.').waitFor();
    check(true, 'the vi override changes the create toast');

    await page.goto(`${base}/admin/announcements`);
    await page.getByRole('textbox', { name: 'Tìm kiếm' }).waitFor();
    check(
        (await page.getByText(/^Hiển thị \d+ đến \d+ trong \d+ kết quả$/).count()) === 1,
        'the pagination summary takes the Vietnamese plural form',
    );

    // The catalog is a once prop keyed by its locale, so a visit in another locale fetches that locale's.
    await context.setExtraHTTPHeaders({ 'accept-language': 'en' });
    await page.getByRole('link', { name: 'Posts' }).click();
    await page.waitForURL(`${base}/admin/posts`);
    await page.getByRole('textbox', { name: 'Search' }).waitFor();
    check((await html('lang')) === 'en', 'a visit in English sets <html lang="en"> and shows English');

    check(errors.length === 0, `no console errors${errors.length ? `: ${errors.join(' | ')}` : ''}`);
} finally {
    await browser.close();
}
