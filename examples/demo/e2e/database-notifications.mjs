// E2E for the database notifications (P13): the bell's unread count, which a poll raises with no visit and never
// while a write is in flight; the drawer, which marks as read and unread, marks all as read, removes and clears at
// once and keeps each change across a reload, and restores the list when a change fails; an action that marks its
// notification as read as it opens; the `Publish` action's persistent toast, which stays until it is closed; and
// axe on the page with the drawer open, in light and dark mode.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/database-notifications.mjs
//
// playwright-core is not a dependency of the repo: install it in a scratch directory. axe-core is read from
// `packages/react/node_modules` (`npm ci` there) unless AXE_CORE names `axe.min.js`. The script uses the Chromium in
// Playwright's cache unless CHROMIUM names an executable. It publishes the seeded user's three drafts, which
// `action-modals.mjs` needs, so reseed before running that one after it.
import { readdirSync } from 'node:fs';
import { createRequire } from 'node:module';
import { homedir } from 'node:os';
import { join } from 'node:path';

const require = createRequire(import.meta.url);
const { chromium } = require(process.env.PLAYWRIGHT_CORE ?? 'playwright-core');
const axePath =
    process.env.AXE_CORE ??
    createRequire(new URL('../../../packages/react/package.json', import.meta.url)).resolve('axe-core/axe.min.js');
const base = process.env.BASE_URL ?? 'http://127.0.0.1:8001';
const COUNT = 'unreadDatabaseNotificationsCount';
const FAILED = "The notifications couldn't be updated. Try again.";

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

async function until(condition, message) {
    for (let attempt = 0; attempt < 50 && !(await condition()); attempt++) await new Promise((r) => setTimeout(r, 100));
    check(await condition(), message);
}

const browser = await chromium.launch({ executablePath: chromiumPath() });
const errors = [];

/** A page whose clock the script moves on, so that a poll comes when it says rather than after 30 seconds. */
async function newPage(colorScheme) {
    const context = await browser.newContext({ colorScheme });
    await context.clock.install();
    const page = await context.newPage();
    page.on('console', (message) => message.type() === 'error' && errors.push(message.text()));
    page.on('pageerror', (error) => errors.push(error.message));
    page.on('request', (request) => /:517\d\//.test(request.url()) && errors.push(`Vite request ${request.url()}`));
    return page;
}

/** Runs axe against WCAG 2.2 A and AA, and checks that it finds nothing serious or critical. */
async function audit(page, name) {
    if (!(await page.evaluate(() => 'axe' in window))) await page.addScriptTag({ path: axePath });
    const violations = await page.evaluate(async () => {
        const tags = ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22a', 'wcag22aa'];
        const { violations } = await window.axe.run(document, { runOnly: { type: 'tag', values: tags } });
        return violations
            .filter((violation) => violation.impact === 'serious' || violation.impact === 'critical')
            .map((violation) => `${violation.id}: ${violation.nodes.map((node) => node.target.join(' ')).join(', ')}`);
    });
    check(
        violations.length === 0,
        `axe finds no serious violation on ${name}${violations.length ? `:\n  ${violations.join('\n  ')}` : ''}`,
    );
}

async function logIn(page) {
    await page.goto(`${base}/admin/login`);
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
    await page.waitForURL(`${base}/admin`);
}

/** Publishes the first draft of the posts list, whose toast says so. */
async function publishDraft(page) {
    await page.goto(`${base}/admin/posts`);
    const draft = page
        .locator('tbody tr[data-record-row]')
        .filter({ has: page.getByRole('button', { name: 'Publish' }) });
    await draft.first().getByRole('button', { name: 'Publish' }).click();
    await page.getByRole('dialog', { name: 'Publish' }).getByRole('button', { name: 'Confirm' }).click();
    const toast = page.locator('[data-sonner-toast]').filter({ hasText: 'Published.' });
    await toast.waitFor();
    return toast;
}

const bellOf = (page) => page.getByRole('button', { name: /^Notifications/ });
const drawerOf = (page) => page.getByRole('dialog', { name: 'Notifications' });
// The open drawer, a modal, hides the bell from the accessibility tree.
const label = (page) =>
    page.getByRole('button', { name: /^Notifications/, includeHidden: true }).getAttribute('aria-label');

async function openDrawer(page) {
    await bellOf(page).click();
    const drawer = drawerOf(page);
    await drawer.getByRole('listitem').first().or(drawer.getByText('No notifications')).waitFor();
    return drawer;
}

async function closeDrawer(page) {
    await page.keyboard.press('Escape');
    await drawerOf(page).waitFor({ state: 'detached' });
}

try {
    const page = await newPage('light');
    const polls = [];
    // A change asks for the count too, but with its own method.
    const isPoll = (request) => request.method() === 'GET' && request.headers()['x-inertia-partial-data'] === COUNT;
    page.on('request', (request) => isPoll(request) && polls.push(request));
    await logIn(page);
    await bellOf(page).waitFor();
    check((await label(page)) === 'Notifications', 'the bell shows no count without unread notifications');
    const empty = await openDrawer(page);
    check((await empty.getByText('No notifications').count()) === 1, 'the empty drawer says there are none');
    await closeDrawer(page);

    // Another session of the same user publishes a draft while this page sits still.
    const other = await newPage('light');
    await logIn(other);
    await publishDraft(other);
    await other.context().close();
    await page.clock.fastForward(30_000);
    await until(
        async () => (await label(page)) === 'Notifications, 1 unread',
        'a poll shows the new notification on the bell within one interval, with no visit',
    );
    check(page.url() === `${base}/admin` && polls.length > 0, 'the poll reloads the count alone');
    await until(
        async () =>
            (await page.locator('[aria-live=polite][aria-atomic=true]').textContent()) ===
            'You have 1 unread notification.',
        'the live region reads out the rise',
    );

    // The drawer lists it with its body, date and action, and passes axe.
    let drawer = await openDrawer(page);
    let item = drawer.getByRole('listitem').first();
    check(
        // The title reads with its unread label, which only screen readers see.
        (await item.getByText('Unread: Published', { exact: true }).count()) === 1 &&
            (await item.locator('time').count()) === 1 &&
            (await item.getByRole('button', { name: 'View post' }).count()) === 1,
        'the drawer shows the notification with its date and its action',
    );
    await audit(page, 'the page with the drawer open');

    // Mark as read shows at once and survives a reload.
    await item.getByRole('button', { name: 'Mark as read' }).click();
    await until(
        async () =>
            (await item.getByRole('button', { name: 'Mark as unread' }).count()) === 1 &&
            (await label(page)) === 'Notifications',
        'marking as read updates the list and the count',
    );
    await page.reload();
    drawer = await openDrawer(page);
    item = drawer.getByRole('listitem').first();
    check(
        (await item.getByRole('button', { name: 'Mark as unread' }).count()) === 1,
        'the read notification stays read',
    );

    // A failed change restores the list and the count, and says so.
    let fail;
    const failing = new Promise((resolve) => (fail = resolve));
    await page.route('**/admin/database-notifications/**', async (route) => {
        await failing;
        await route.fulfill({ status: 500, body: 'failed' });
    });
    await item.getByRole('button', { name: 'Mark as unread' }).click();
    await until(async () => (await label(page)) === 'Notifications, 1 unread', 'the change shows before it fails');
    fail();
    await page.getByText(FAILED).waitFor();
    await until(
        async () =>
            (await item.getByRole('button', { name: 'Mark as unread' }).count()) === 1 &&
            (await label(page)) === 'Notifications',
        'a failed change rolls the list and the count back',
    );
    await page.unroute('**/admin/database-notifications/**');

    // No poll starts while a change is in flight; the poll resumes once it lands.
    let release;
    const held = new Promise((resolve) => (release = resolve));
    await page.route('**/admin/database-notifications/**', async (route) => {
        await held;
        await route.continue();
    });
    const before = polls.length;
    await item.getByRole('button', { name: 'Mark as unread' }).click();
    await until(
        async () => (await label(page)) === 'Notifications, 1 unread',
        'marking as unread raises the count before the server answers',
    );
    await page.clock.fastForward(31_000);
    await page.waitForTimeout(300);
    check(polls.length === before, 'no poll starts while a change is in flight');
    release();
    await page.waitForResponse((response) => response.request().headers()['x-inertia-partial-data'] === COUNT);
    await page.unroute('**/admin/database-notifications/**');
    await page.clock.fastForward(31_000);
    await until(async () => polls.length > before, 'the poll resumes once the change lands');
    await closeDrawer(page);

    // Publish's toast stays until it is closed, with its action.
    const toast = await publishDraft(page);
    await page.clock.fastForward(20_000);
    check(
        (await toast.isVisible()) && (await toast.getByRole('button', { name: 'View post' }).count()) === 1,
        'a persistent toast with an action stays',
    );
    await toast.getByRole('button', { name: 'Close toast' }).click();
    await toast.waitFor({ state: 'detached' });
    check(true, 'closing the persistent toast dismisses it');
    await publishDraft(page);
    await page.locator('[data-sonner-toast]').getByRole('button', { name: 'Close toast' }).click();

    // Mark all as read, then remove one: each at once, and after a reload.
    await page.goto(`${base}/admin`);
    check((await label(page)) === 'Notifications, 3 unread', 'a visit carries the count');
    drawer = await openDrawer(page);
    await drawer.getByRole('button', { name: 'Mark all as read' }).click();
    await until(
        async () =>
            (await drawer.getByRole('button', { name: 'Mark as read' }).count()) === 0 &&
            (await label(page)) === 'Notifications',
        'mark all as read updates the list and the count',
    );
    await drawer.getByRole('listitem').first().getByRole('button', { name: 'Remove' }).click();
    await until(async () => (await drawer.getByRole('listitem').count()) === 2, 'removing takes the notification out');
    await page.reload();
    drawer = await openDrawer(page);
    check(
        (await drawer.getByRole('listitem').count()) === 2 &&
            (await drawer.getByRole('button', { name: 'Mark as read' }).count()) === 0,
        'both survive a reload',
    );

    // An action that marks its notification as read does so, then opens its URL.
    item = drawer.getByRole('listitem').first();
    await item.getByRole('button', { name: 'Mark as unread' }).click();
    await until(async () => (await label(page)) === 'Notifications, 1 unread', 'the notification is unread again');
    await item.getByRole('button', { name: 'View post' }).click();
    await page.waitForURL(/\/admin\/posts\/\d+$/);
    await until(
        async () => (await label(page)) === 'Notifications',
        'View post marks the notification as read as it opens',
    );

    // Clear empties the drawer, and the dark page with the drawer open passes axe.
    drawer = await openDrawer(page);
    await drawer.getByRole('button', { name: 'Clear' }).click();
    await drawer.getByText('No notifications').waitFor();
    await page.reload();
    drawer = await openDrawer(page);
    check((await drawer.getByText('No notifications').count()) === 1, 'clearing survives a reload');

    const dark = await newPage('dark');
    await logIn(dark);
    await openDrawer(dark);
    await audit(dark, 'the page with the drawer open in dark mode');

    // The failed change's 500 is the one error the script asked for.
    const unexpected = errors.filter((error) => !error.includes('status of 500'));
    check(
        unexpected.length === 0,
        `the browser logged no other error${unexpected.length ? `:\n  ${unexpected.join('\n  ')}` : ''}`,
    );
} finally {
    await browser.close();
}
