// The panel's realtime, with the demo's server and a Reverb server on their private ports (`REVERB_PORT`): two
// browsers have the comments' moderation queue open, and a comment that one approves shows the other a
// "1 updated · Refresh" pill, whose Refresh reloads the queue without the approved comment; and an admin who publishes
// the contributor's post shows the contributor, who has the panel open, the publish's toast with its link to the post,
// in the contributor's Vietnamese. Without
// Reverb the demo's lists poll, which `list-states.spec.ts` covers. The scenario files a pending comment from a reader
// named for the run, and publishes a draft that it writes for the run.
import type { Browser, Page } from '@playwright/test';

import { columnName, newsroom } from './backend';
import { expect, openDashboard, records, type Role, sessionFile, test, toast } from './support';

const rows = (page: Page) => records(page.getByRole('table', { name: 'Comments' }));

/** A browser of its own, logged in as the seeded staff member whose email is `email`. */
async function staffPage(browser: Browser, role: Role = 'admin') {
    const page = await (await browser.newContext({ storageState: sessionFile(role) })).newPage();
    await openDashboard(page);
    return page;
}

/** A broadcast reaches only browsers that have joined its channel before the write. */
async function listen(page: Page, url: string, channel: RegExp) {
    const joined = page.waitForEvent('websocket').then((socket) =>
        socket.waitForEvent('framereceived', ({ payload }) => {
            const frame = JSON.parse(String(payload));
            return frame.event === 'pusher_internal:subscription_succeeded' && channel.test(frame.channel);
        }),
    );
    await Promise.all([joined, page.goto(url)]);
}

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
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/comments\/\d+\/edit$/);
}

test('a change in one browser shows in the lists of the others', async ({ browser, run }) => {
    const reader = `Realtime reader ${run}`;
    const [first, second] = await Promise.all([staffPage(browser), staffPage(browser)]);
    await filePending(first, reader);
    const queue = `/admin/forge/comments?tab=pending&search=${encodeURIComponent(run)}`;
    await Promise.all([first.goto(queue), listen(second, queue, /^private-halogen\.admin\.[^.]+\.comments$/)]);

    await rows(first).filter({ hasText: reader }).getByRole('button', { name: 'Approve', exact: true }).click();
    await first.getByRole('dialog').getByRole('button', { name: 'Approve', exact: true }).click();

    const refresh = second.getByRole('button', { name: /1 updated · Refresh/ });
    await expect(refresh, 'the other list offers the change rather than moving its rows').toBeVisible();
    await expect(rows(second).filter({ hasText: reader })).toHaveCount(1);
    await refresh.click();
    await expect(rows(second).filter({ hasText: reader }), 'the refresh shows the queue without it').toHaveCount(0);
    await expect(refresh).toHaveCount(0);
});

test("a publish shows the post's author a toast", async ({ browser, run }) => {
    const title = `Realtime draft ${run}`;
    const contributor = await staffPage(browser, 'contributor');
    await contributor.goto('/admin/forge/posts/create');
    await contributor.getByRole('textbox', { name: columnName('vi', 'title'), exact: true }).fill(title);
    // The contributor reads the panel in Vietnamese.
    await contributor.getByRole('button', { name: 'Tạo', exact: true }).click();
    await contributor.waitForURL(/\/admin\/forge\/posts\/\d+\/edit(\?|$)/);
    await listen(contributor, '/admin/forge', /^private-halogen-user\./);

    const editor = await staffPage(browser);
    await editor.goto(`/admin/forge/posts?search=${encodeURIComponent(title)}`);
    await editor
        .getByRole('table', { name: 'Posts', exact: true })
        .getByRole('row', { name: new RegExp(title) })
        .getByRole('button', { name: 'Publish', exact: true })
        .click();
    await editor.getByRole('dialog', { name: 'Publish' }).getByRole('button', { name: 'Publish', exact: true }).click();

    // The toast says the notification's words in the contributor's Vietnamese, whoever publishes, in the region that
    // their Vietnamese names.
    const forge = newsroom('vi');
    const published = toast(contributor, forge['posts.notifications.published'], 'Thông báo');
    await expect(published, 'the author sees the publish without a visit').toBeVisible();
    await expect(published.getByRole('link', { name: forge['posts.notifications.open'] })).toBeVisible();
});
