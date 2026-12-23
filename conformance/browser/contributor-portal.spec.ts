// The contributors' portal at `/write`, in Vietnamese: a writer asks for the portal, logs in on the magazine's login
// page, `/login`, and lands on their drafts under The Forge, the title they write for, where their posts list their
// own pitches and drafts alone, and the meetups that they pitch around show on their calendar; a new
// freelance writer signs up from the login page, verifies their address with the link that the portal mails, and
// reads that they wait for an editor until one adds them to a title; and a returning writer follows the sign-up's
// link back to the magazine's login. The verification link comes from the emails that the `log` mailer writes to
// the server's stderr, in SERVER_LOG; the server runs with `QUEUE_CONNECTION=sync` and `APP_URL` set to its own URL,
// for which the link is signed. The pitches and the new writer are unique to the run.
import { readFileSync } from 'node:fs';

import type { Page } from '@playwright/test';

import { words } from './forge';
import { expect, records, test } from './support';

const serverLog = process.env.SERVER_LOG!;

/** The links in the server's log that match `pattern`, oldest first. */
function links(pattern: RegExp) {
    const log = readFileSync(serverLog, 'utf8').replace(/\x1b\[[0-9;]*m/g, '');
    return [...log.matchAll(pattern)].map((match) => match[0].replaceAll('&amp;', '&'));
}

/**
 * Asks for the portal as a guest and logs in as `email` on the magazine's login page, which leads back to it, where
 * the writer starts on their drafts.
 */
async function logInToThePortal(page: Page, email: string) {
    await page.goto('/write');
    await page.waitForURL('/login');
    await page.getByLabel('Email address').fill(email);
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in', exact: true }).click();
    await page.waitForURL('/write/forge/drafts');
}

/** Pitches an idea titled `title` from the writer's posts in the portal, where a new post starts as a pitch. */
async function pitch(page: Page, title: string) {
    await page.goto('/write/forge/drafts/create');
    await page.getByRole('textbox', { name: 'Tiêu đề', exact: true }).fill(title);
    await page.getByRole('button', { name: 'Tạo', exact: true }).click();
    await page.waitForURL((url) => !url.pathname.endsWith('/create'));
}

test('a writer logs in at /login and finds their own pitches and drafts alone', async ({ browser, page, run }) => {
    // A colleague pitches an idea of their own first.
    const colleague = await browser.newPage();
    await logInToThePortal(colleague, 'author@example.com');
    await pitch(colleague, `The colleague's pitch ${run}`);

    await logInToThePortal(page, 'contributor@example.com');
    await expect(page.getByRole('document'), 'the portal is <html lang="vi">').toHaveAttribute('lang', 'vi');
    await pitch(page, `Rust in the kernel ${run}`);

    await page.getByRole('link', { name: 'Bài của tôi' }).first().click();
    await page.waitForURL('/write/forge/drafts');
    const table = page.getByRole('table');
    await expect(records(table).filter({ hasText: `Rust in the kernel ${run}` })).toHaveCount(1);
    await expect(records(table).filter({ hasText: `The colleague's pitch ${run}` })).toHaveCount(0);
});

test("a writer finds the month's meetups on the portal's calendar", async ({ page }) => {
    await logInToThePortal(page, 'contributor@example.com');

    await page.getByRole('link', { name: 'Buổi gặp mặt' }).first().click();
    await page.waitForURL('/write/forge/meetups');
    await page.getByRole('button', { name: words('vi')['table.display'], exact: true }).click();
    await page.getByRole('button', { name: words('vi')['table.list_layout.calendar'], exact: true }).click();
    await expect(page.getByRole('main').locator('[data-event]').first()).toBeVisible();
});

test('a new freelance writer signs up, verifies their address and waits for an editor', async ({
    page,
    errors,
    run,
}) => {
    // The portal answers a writer of no title with a 403, whose page says that they wait for an editor.
    errors.allow(/status of 403/);
    const email = `freelance-${run}@example.com`;
    // The application's route, at the path that each implementation's guide gives it.
    const verifyLinks = /https?:\/\/[^\s"'\\]+\/(?:verify-email|email\/verify)\/\d+\/[^\s"'<\\]+/g;

    await page.goto('/login');
    await page.getByRole('link', { name: 'Sign up to write for us' }).click();
    await page.waitForURL('/write/register');
    await expect(page.getByText('Cộng tác viết bài')).toBeVisible();
    await page.getByLabel('Họ và tên').fill(`Lan Ngo ${run}`);
    await page.getByLabel('Địa chỉ email').fill(email);
    await page.getByLabel('Mật khẩu', { exact: true }).fill('a long passphrase');
    await page.getByLabel('Xác nhận mật khẩu').fill('a long passphrase');
    const sent = links(verifyLinks).length;
    await page.getByRole('button', { name: 'Tạo tài khoản' }).click();

    // The portal holds them on its prompt until they open the link that it mails.
    await page.waitForURL('/write/verify-email');
    await expect(page.getByRole('heading', { name: 'Xác minh địa chỉ email' })).toBeVisible();
    await expect.poll(() => links(verifyLinks).length, { message: `a new link in ${serverLog}` }).toBeGreaterThan(sent);
    await page.goto(links(verifyLinks).at(-1)!);

    // No title has them yet: the portal says that they wait for an editor to add them to the ones they write for.
    await page.waitForURL('/write');
    await expect(page.getByText('Bạn chưa thuộc ấn phẩm nào.', { exact: false })).toBeVisible();
});

test("the sign-up's login link leads a returning writer to the magazine's login", async ({ page, errors }) => {
    // The link visits the portal, which sends the visit out of the panel to the magazine's login page as an Inertia
    // location visit, whose 409 the browser reports.
    errors.allow(/status of 409/);
    await page.goto('/write/register');
    await page.getByRole('link', { name: 'Đăng nhập' }).click();
    await page.waitForURL('/login');
    await expect(page.getByLabel('Email address')).toBeVisible();
});
