// The database notifications: a contributor writes drafts, which an editor publishes, and each publish notifies the
// contributor, who reads the panel in Vietnamese. The contributor's page hears no broadcast, as on a network that drops
// its realtime connection, where the bell's poll finds what reaches the contributor (the broadcast's toast is
// `realtime.spec.ts`'s). The bell's unread count, which a poll raises with no visit and never while a write is in
// flight; the drawer, which marks as read and unread, marks all as read, removes and clears at once and keeps each
// change across a reload, and restores the list when a change fails; the link to the post, which marks its notification
// as read as it opens; the `Publish` action's persistent toast, which stays until it is closed; and axe on the page
// with the drawer open, in light and dark mode. The contributor's drafts carry titles unique to the run, and the
// contributor ends with no notifications, as the seed has them.
import type { Browser, Page, Request } from '@playwright/test';

import { catalog, translated } from './forge';
import { audit, expect, openDashboard, signIn, test, toast } from './support';

const COUNT = 'unreadDatabaseNotificationsCount';
const vi = catalog('vi');
// The publish's notification, which reads in the contributor's language, whoever publishes.
const PUBLISHED = translated('vi', 'Published');
const OPEN_THE_POST = translated('vi', 'Open the post');

/** The contributor's Vietnamese for `key`, with `count` in it. Vietnamese has one plural form. */
const t = (key: string, count?: number) => (vi[key] ?? vi[`${key}.other`]).replace(':count', String(count));
const BELL = t('notifications.heading');
const unread = (count: number) => (count === 0 ? BELL : t('notifications.open', count));
const EMPTY = t('notifications.empty.heading');
const MARK_AS_READ = t('notifications.mark_as_read');
const MARK_AS_UNREAD = t('notifications.mark_as_unread');

const contributor = 'contributor@example.com';

/** A page whose clock the test moves on, so that a poll comes when it says rather than after 30 seconds. */
async function newPage(browser: Browser, colorScheme: 'light' | 'dark' = 'light') {
    const context = await browser.newContext({ colorScheme });
    await context.clock.install();
    return context.newPage();
}

/** Writes a draft as the contributor. */
async function writeDraft(page: Page, title: string) {
    await page.goto('/admin/forge/posts/create');
    await page.getByRole('textbox', { name: 'Tiêu đề', exact: true }).fill(title);
    await page.getByRole('button', { name: t('resources.form.create'), exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/posts\/\d+\/edit(\?|$)/);
}

/** Publishes the draft titled `title` from the posts list, whose toast says so. */
async function publishDraft(page: Page, title: string) {
    await page.goto(`/admin/forge/posts?search=${encodeURIComponent(title)}`);
    const row = page.getByRole('table', { name: 'Posts', exact: true }).getByRole('row', { name: new RegExp(title) });
    await row.getByRole('button', { name: 'Publish', exact: true }).click();
    await page.getByRole('dialog', { name: 'Publish' }).getByRole('button', { name: 'Publish', exact: true }).click();
    const published = toast(page, 'Published.');
    await published.waitFor();
    return published;
}

const bellOf = (page: Page) => page.getByRole('button', { name: new RegExp(`^${BELL}`) });
// Exactly, since a toast is a dialog too, named by its title, such as the one that says notifications failed to update.
const drawerOf = (page: Page) => page.getByRole('dialog', { name: BELL, exact: true });
// The open drawer, a modal, hides the bell from the accessibility tree.
const bellLabel = (page: Page) => page.getByRole('button', { name: new RegExp(`^${BELL}`), includeHidden: true });

async function openDrawer(page: Page) {
    await bellOf(page).click();
    const drawer = drawerOf(page);
    await drawer.getByRole('listitem').first().or(drawer.getByText(EMPTY)).waitFor();
    return drawer;
}

async function clearAll(page: Page) {
    await drawerOf(page)
        .getByRole('button', { name: t('actions.more') })
        .click();
    await page.getByRole('menuitem', { name: t('notifications.clear') }).click();
}

async function closeDrawer(page: Page) {
    await page.keyboard.press('Escape');
    await drawerOf(page).waitFor({ state: 'detached' });
}

test('the bell and its drawer, for a contributor whose drafts an editor publishes', async ({
    browser,
    errors,
    run,
}) => {
    // The failed change's 500 is the one error the test asks for.
    errors.allow(/status of 500/);
    const titles = [1, 2, 3].map((number) => `Notice ${number} of ${run}`);
    const page = await newPage(browser);
    // Pusher's connection to Reverb, under `/app/{key}`, which a socket that answers nothing stands in for.
    await page.routeWebSocket(
        (url) => url.pathname.startsWith('/app/'),
        () => {},
    );
    const polls: Request[] = [];
    // A change asks for the count too, but with its own method.
    const isPoll = (request: Request) =>
        request.method() === 'GET' && request.headers()['x-inertia-partial-data'] === COUNT;
    page.on('request', (request) => isPoll(request) && polls.push(request));
    const label = bellLabel(page);
    await signIn(page, 'contributor');
    await openDashboard(page);
    await bellOf(page).waitFor();
    const empty = await openDrawer(page);
    // What a run on the same server that stopped halfway left behind.
    if ((await empty.getByRole('listitem').count()) > 0) {
        await clearAll(page);
        await empty.getByText(EMPTY).waitFor();
        await page.reload();
        await openDrawer(page);
    }
    await expect(empty.getByText(EMPTY), 'the empty drawer says there are none').toHaveCount(1);
    await expect(label, 'the bell shows no count without unread notifications').toHaveAttribute(
        'aria-label',
        unread(0),
    );
    await closeDrawer(page);

    // The contributor writes three drafts, and an editor publishes the first while the contributor's page sits still.
    const writer = await newPage(browser);
    await signIn(writer, 'contributor');
    await openDashboard(writer);
    for (const title of titles) await writeDraft(writer, title);
    await writer.context().close();
    const editor = await newPage(browser);
    await signIn(editor, 'admin');
    await publishDraft(editor, titles[0]);
    await page.clock.fastForward(30_000);
    await expect(
        label,
        'a poll shows the new notification on the bell within one interval, with no visit',
    ).toHaveAttribute('aria-label', unread(1));
    await expect(page, 'the poll reloads the count alone').toHaveURL('/admin/forge');
    expect(polls.length, 'the poll reloads the count alone').toBeGreaterThan(0);
    const rise = page.getByText(t('notifications.unread', 1), { exact: true });
    await expect(rise, 'a live region reads out the rise').toHaveAttribute('aria-live', 'polite');
    await expect(rise).toHaveAttribute('aria-atomic', 'true');

    // The drawer lists it with its body and date, its title as the link to the post, and passes axe.
    let drawer = await openDrawer(page);
    let item = drawer.getByRole('listitem').first();
    await expect(
        item.getByText(t('notifications.unread_label'), { exact: true }),
        'the drawer says to a screen reader that the notification is unread',
    ).toHaveCount(1);
    await expect(item.getByRole('time'), 'with its date').toHaveCount(1);
    await expect(item.getByText(titles[0]), 'its body').toHaveCount(1);
    const link = item.getByRole('link', { name: PUBLISHED, exact: true });
    await expect(link, 'its title links to the post').toHaveAccessibleDescription(OPEN_THE_POST);
    await audit(page, 'the page with the drawer open');

    // Mark as read shows at once and survives a reload.
    await item.getByRole('button', { name: MARK_AS_READ }).click();
    await expect(item.getByRole('button', { name: MARK_AS_UNREAD }), 'marking as read updates the list').toHaveCount(1);
    await expect(label, 'and the count').toHaveAttribute('aria-label', unread(0));
    await page.reload();
    drawer = await openDrawer(page);
    item = drawer.getByRole('listitem').first();
    await expect(item.getByRole('button', { name: MARK_AS_UNREAD }), 'the read notification stays read').toHaveCount(1);

    // A failed change restores the list and the count, and says so.
    let fail!: () => void;
    const failing = new Promise<void>((resolve) => (fail = resolve));
    await page.route('**/admin/forge/database-notifications/**', async (route) => {
        await failing;
        await route.fulfill({ status: 500, body: 'failed' });
    });
    await item.getByRole('button', { name: MARK_AS_UNREAD }).click();
    await expect(label, 'the change shows before it fails').toHaveAttribute('aria-label', unread(1));
    fail();
    await toast(page, t('notifications.failed'), t('notifications.heading')).waitFor();
    await expect(item.getByRole('button', { name: MARK_AS_UNREAD }), 'a failed change rolls the list back').toHaveCount(
        1,
    );
    await expect(label, 'and the count').toHaveAttribute('aria-label', unread(0));
    await page.unroute('**/admin/forge/database-notifications/**');

    // No poll starts while a change is in flight; the poll resumes once it lands.
    let release!: () => void;
    const held = new Promise<void>((resolve) => (release = resolve));
    await page.route('**/admin/forge/database-notifications/**', async (route) => {
        await held;
        await route.continue();
    });
    const before = polls.length;
    await item.getByRole('button', { name: MARK_AS_UNREAD }).click();
    await expect(label, 'marking as unread raises the count before the server answers').toHaveAttribute(
        'aria-label',
        unread(1),
    );
    await page.clock.fastForward(31_000);
    await page.clock.runFor(300);
    expect(polls.length, 'no poll starts while a change is in flight').toBe(before);
    release();
    await page.waitForResponse((response) => response.request().headers()['x-inertia-partial-data'] === COUNT);
    await page.unroute('**/admin/forge/database-notifications/**');
    await page.clock.fastForward(31_000);
    await expect
        .poll(() => polls.length, { message: 'the poll resumes once the change lands' })
        .toBeGreaterThan(before);
    await closeDrawer(page);

    // Publish's toast stays until it is closed, with its action.
    const persistent = await publishDraft(editor, titles[1]);
    await editor.clock.fastForward(20_000);
    await expect(persistent, 'a persistent toast stays').toBeVisible();
    await expect(persistent.getByRole('link', { name: 'View post' }), 'with its action').toHaveCount(1);
    // The close button reaches the accessibility tree once the toasts expand, on hover or focus.
    await persistent.hover();
    await persistent.getByRole('button', { name: 'Close' }).click();
    await expect(persistent, 'closing the persistent toast dismisses it').toHaveCount(0);
    const next = await publishDraft(editor, titles[2]);
    await next.hover();
    await next.getByRole('button', { name: 'Close' }).click();

    // Mark all as read, then remove one: each at once, and after a reload.
    await page.goto('/admin/forge');
    await expect(label, 'a visit carries the count').toHaveAttribute('aria-label', unread(3));
    drawer = await openDrawer(page);
    await drawer.getByRole('button', { name: t('notifications.mark_all_as_read') }).click();
    await expect(drawer.getByRole('button', { name: MARK_AS_READ }), 'mark all as read updates the list').toHaveCount(
        0,
    );
    await expect(label, 'and the count').toHaveAttribute('aria-label', unread(0));
    // The list drops the notification at once, and the reload follows the server's removal, not the click: its answer
    // redirects back, as an Inertia visit's does.
    const removed = page.waitForResponse(
        (response) => response.request().method() === 'DELETE' && response.status() < 400,
    );
    await drawer
        .getByRole('listitem')
        .first()
        .getByRole('button', { name: t('notifications.remove') })
        .click();
    await expect(drawer.getByRole('listitem'), 'removing takes the notification out').toHaveCount(2);
    await removed;
    await page.reload();
    drawer = await openDrawer(page);
    await expect(drawer.getByRole('listitem'), 'both survive a reload').toHaveCount(2);
    await expect(drawer.getByRole('button', { name: MARK_AS_READ }), 'both still read').toHaveCount(0);

    // An action that marks its notification as read does so, then opens its URL.
    item = drawer.getByRole('listitem').first();
    await item.getByRole('button', { name: MARK_AS_UNREAD }).click();
    await expect(label, 'the notification is unread again').toHaveAttribute('aria-label', unread(1));
    await item.getByRole('link', { name: PUBLISHED, exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/posts\/\d+\/edit(\?|$)/);
    await expect(label, 'the link to the post marks the notification as read as it opens').toHaveAttribute(
        'aria-label',
        unread(0),
    );

    // Clear empties the drawer, and the dark page with the drawer open passes axe.
    drawer = await openDrawer(page);
    await clearAll(page);
    await drawer.getByText(EMPTY).waitFor();
    await page.reload();
    drawer = await openDrawer(page);
    await expect(drawer.getByText(EMPTY), 'clearing survives a reload').toHaveCount(1);

    const dark = await newPage(browser, 'dark');
    await signIn(dark, 'contributor');
    await openDashboard(dark);
    await openDrawer(dark);
    await audit(dark, 'the page with the drawer open in dark mode');
});
