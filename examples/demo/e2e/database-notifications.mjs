// E2E for the database notifications: a contributor writes drafts, which an editor publishes, and each publish
// notifies the contributor, who reads the panel in Vietnamese. The bell's unread count, which a poll raises with no visit and never while a write is in
// flight; the drawer, which marks as read and unread, marks all as read, removes and clears at once and keeps each
// change across a reload, and restores the list when a change fails; Open the post, which marks its notification as
// read as it opens; the `Publish` action's persistent toast, which stays until it is closed; and axe on the page with
// the drawer open, in light and dark mode.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/database-notifications.mjs
//
// See `support.mjs` for the browser and axe. The contributor's drafts carry titles unique to the run, and the
// contributor ends with no notifications, as the seed has them.
import { readFileSync } from 'node:fs';
import { audit, base, check, launch, logIn, run, watch } from './support.mjs';

const COUNT = 'unreadDatabaseNotificationsCount';
const vi = JSON.parse(readFileSync(new URL('../resources/lang/halogen/vi.json', import.meta.url), 'utf8'));

/** The contributor's Vietnamese for `key`, with `count` in it. Vietnamese has one plural form. */
const t = (key, count) => (vi[key] ?? vi[`${key}.other`]).replace(':count', count);
const BELL = t('notifications.heading');
const unread = (count) => (count === 0 ? BELL : t('notifications.open', count));
const EMPTY = t('notifications.empty.heading');
const MARK_AS_READ = t('notifications.mark_as_read');
const MARK_AS_UNREAD = t('notifications.mark_as_unread');

async function until(condition, message) {
    for (let attempt = 0; attempt < 50 && !(await condition()); attempt++) await new Promise((r) => setTimeout(r, 100));
    check(await condition(), message);
}

const browser = await launch();
const errors = [];

/** A page whose clock the script moves on, so that a poll comes when it says rather than after 30 seconds. */
async function newPage(colorScheme) {
    const context = await browser.newContext({ colorScheme });
    await context.clock.install();
    const page = await context.newPage();
    watch(page, errors);
    page.on('request', (request) => /:517\d\//.test(request.url()) && errors.push(`Vite request ${request.url()}`));
    return page;
}

const contributor = 'contributor@example.com';
const titles = [1, 2, 3].map((number) => `Notice ${number} of ${run}`);

/** Writes a draft as the contributor. */
async function writeDraft(page, title) {
    await page.goto(`${base}/admin/posts/create`);
    await page.getByRole('combobox', { name: 'Author' }).click();
    await page.getByRole('option', { name: 'Bao Le', exact: true }).click();
    await page.getByLabel('Title', { exact: true }).fill(title);
    await page.getByRole('button', { name: t('resources.form.create'), exact: true }).click();
    await page.waitForURL(/\/admin\/posts\/\d+\/edit(\?|$)/);
}

/** Publishes the draft titled `title` from the posts list, whose toast says so. */
async function publishDraft(page, title) {
    await page.goto(`${base}/admin/posts?search=${encodeURIComponent(title)}`);
    const row = page.getByRole('table', { name: 'Posts', exact: true }).getByRole('row', { name: new RegExp(title) });
    await row.getByRole('button', { name: 'Publish', exact: true }).click();
    await page.getByRole('dialog', { name: 'Publish' }).getByRole('button', { name: 'Confirm' }).click();
    const toast = page.locator('[data-sonner-toast]').filter({ hasText: 'Published.' });
    await toast.waitFor();
    return toast;
}

const bellOf = (page) => page.getByRole('button', { name: new RegExp(`^${BELL}`) });
const drawerOf = (page) => page.getByRole('dialog', { name: BELL });
// The open drawer, a modal, hides the bell from the accessibility tree.
const label = (page) =>
    page.getByRole('button', { name: new RegExp(`^${BELL}`), includeHidden: true }).getAttribute('aria-label');

async function openDrawer(page) {
    await bellOf(page).click();
    const drawer = drawerOf(page);
    await drawer.getByRole('listitem').first().or(drawer.getByText(EMPTY)).waitFor();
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
    await logIn(page, contributor);
    await bellOf(page).waitFor();
    const empty = await openDrawer(page);
    // What a run that stopped halfway left behind.
    if ((await empty.getByRole('listitem').count()) > 0) {
        await empty.getByRole('button', { name: t('notifications.clear') }).click();
        await empty.getByText(EMPTY).waitFor();
        await page.reload();
        await openDrawer(page);
    }
    check((await empty.getByText(EMPTY).count()) === 1, 'the empty drawer says there are none');
    check((await label(page)) === unread(0), 'the bell shows no count without unread notifications');
    await closeDrawer(page);

    // The contributor writes three drafts, and an editor publishes the first while the contributor's page sits still.
    const writer = await newPage('light');
    await logIn(writer, contributor);
    for (const title of titles) await writeDraft(writer, title);
    await writer.context().close();
    const editor = await newPage('light');
    await logIn(editor, 'test@example.com');
    await publishDraft(editor, titles[0]);
    await page.clock.fastForward(30_000);
    await until(
        async () => (await label(page)) === unread(1),
        'a poll shows the new notification on the bell within one interval, with no visit',
    );
    check(page.url() === `${base}/admin` && polls.length > 0, 'the poll reloads the count alone');
    await until(
        async () =>
            (await page.locator('[aria-live=polite][aria-atomic=true]').textContent()) ===
            t('notifications.unread', 1),
        'the live region reads out the rise',
    );

    // The drawer lists it with its body, date and action, and passes axe.
    let drawer = await openDrawer(page);
    let item = drawer.getByRole('listitem').first();
    check(
        // The title reads with its unread label, which only screen readers see.
        (await item.getByText(`${t('notifications.unread_label')} Published`, { exact: true }).count()) === 1 &&
            (await item.locator('time').count()) === 1 &&
            (await item.getByText(titles[0]).count()) === 1 &&
            (await item.getByRole('button', { name: 'Open the post' }).count()) === 1,
        'the drawer shows the notification with its date and its action',
    );
    await audit(page, 'the page with the drawer open');

    // Mark as read shows at once and survives a reload.
    await item.getByRole('button', { name: MARK_AS_READ }).click();
    await until(
        async () =>
            (await item.getByRole('button', { name: MARK_AS_UNREAD }).count()) === 1 &&
            (await label(page)) === unread(0),
        'marking as read updates the list and the count',
    );
    await page.reload();
    drawer = await openDrawer(page);
    item = drawer.getByRole('listitem').first();
    check(
        (await item.getByRole('button', { name: MARK_AS_UNREAD }).count()) === 1,
        'the read notification stays read',
    );

    // A failed change restores the list and the count, and says so.
    let fail;
    const failing = new Promise((resolve) => (fail = resolve));
    await page.route('**/admin/database-notifications/**', async (route) => {
        await failing;
        await route.fulfill({ status: 500, body: 'failed' });
    });
    await item.getByRole('button', { name: MARK_AS_UNREAD }).click();
    await until(async () => (await label(page)) === unread(1), 'the change shows before it fails');
    fail();
    await page.getByText(t('notifications.failed')).waitFor();
    await until(
        async () =>
            (await item.getByRole('button', { name: MARK_AS_UNREAD }).count()) === 1 &&
            (await label(page)) === unread(0),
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
    await item.getByRole('button', { name: MARK_AS_UNREAD }).click();
    await until(
        async () => (await label(page)) === unread(1),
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
    const toast = await publishDraft(editor, titles[1]);
    await editor.clock.fastForward(20_000);
    check(
        (await toast.isVisible()) && (await toast.getByRole('button', { name: 'View post' }).count()) === 1,
        'a persistent toast with an action stays',
    );
    await toast.getByRole('button', { name: 'Close toast' }).click();
    await toast.waitFor({ state: 'detached' });
    check(true, 'closing the persistent toast dismisses it');
    await publishDraft(editor, titles[2]);
    await editor.locator('[data-sonner-toast]').getByRole('button', { name: 'Close toast' }).click();

    // Mark all as read, then remove one: each at once, and after a reload.
    await page.goto(`${base}/admin`);
    check((await label(page)) === unread(3), 'a visit carries the count');
    drawer = await openDrawer(page);
    await drawer.getByRole('button', { name: t('notifications.mark_all_as_read') }).click();
    await until(
        async () =>
            (await drawer.getByRole('button', { name: MARK_AS_READ }).count()) === 0 &&
            (await label(page)) === unread(0),
        'mark all as read updates the list and the count',
    );
    await drawer.getByRole('listitem').first().getByRole('button', { name: t('notifications.remove') }).click();
    await until(async () => (await drawer.getByRole('listitem').count()) === 2, 'removing takes the notification out');
    await page.reload();
    drawer = await openDrawer(page);
    check(
        (await drawer.getByRole('listitem').count()) === 2 &&
            (await drawer.getByRole('button', { name: MARK_AS_READ }).count()) === 0,
        'both survive a reload',
    );

    // An action that marks its notification as read does so, then opens its URL.
    item = drawer.getByRole('listitem').first();
    await item.getByRole('button', { name: MARK_AS_UNREAD }).click();
    await until(async () => (await label(page)) === unread(1), 'the notification is unread again');
    await item.getByRole('button', { name: 'Open the post' }).click();
    await page.waitForURL(/\/admin\/posts\/\d+\/edit$/);
    await until(
        async () => (await label(page)) === unread(0),
        'Open the post marks the notification as read as it opens',
    );

    // Clear empties the drawer, and the dark page with the drawer open passes axe.
    drawer = await openDrawer(page);
    await drawer.getByRole('button', { name: t('notifications.clear') }).click();
    await drawer.getByText(EMPTY).waitFor();
    await page.reload();
    drawer = await openDrawer(page);
    check((await drawer.getByText(EMPTY).count()) === 1, 'clearing survives a reload');

    const dark = await newPage('dark');
    await logIn(dark, contributor);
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
