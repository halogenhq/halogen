// Presence on a record (D55), with the demo's server and a Reverb server on their private ports (`REVERB_PORT`): the
// editor-in-chief and a section editor have one post open, each sees the other at the top of the form, and the field
// that one is in shows the other's avatar until they leave it or the page. What goes over the socket names the field
// alone, never what is typed in it. The scenario writes a draft for the run.
import type { Browser, WebSocket } from '@playwright/test';

import { columnName } from './backend';
import { expect, openDashboard, type Role, sessionFile, test } from './support';

/** A browser of its own, with the session of the seeded staff member who has `role`. */
async function staffPage(browser: Browser, role: Role) {
    const page = await (await browser.newContext({ storageState: sessionFile(role) })).newPage();
    await openDashboard(page);
    return page;
}

test('each editor sees the other, and the field the other is in', async ({ browser, run }) => {
    const linh = await staffPage(browser, 'admin');
    await linh.goto('/admin/forge/posts/create');
    await linh.getByLabel('Title', { exact: true }).fill(`Present draft ${run}`);
    await linh.getByRole('button', { name: 'Create', exact: true }).click();
    await linh.waitForURL(/\/admin\/forge\/posts\/\d+\/edit(\?|$)/);
    const edit = linh.url().split('?')[0];

    const minh = await staffPage(browser, 'editor');
    const frames: string[] = [];
    minh.on('websocket', (socket: WebSocket) => socket.on('framesent', ({ payload }) => frames.push(String(payload))));
    await minh.goto(edit);
    await expect(linh.getByRole('group', { name: 'Also here' })).toBeVisible();
    await expect(
        minh.getByRole('group', { name: 'Cũng đang mở' }),
        'the editor reads the panel in Vietnamese',
    ).toBeVisible();

    const typed = `Secret words ${run}`;
    await minh.getByLabel(columnName('vi', 'excerpt'), { exact: true }).fill(typed);
    await expect(linh.getByRole('group', { name: 'Also in Excerpt' }), 'the field shows who is in it').toBeVisible();
    await expect(linh.getByRole('group', { name: 'Also in Title' })).toHaveCount(0);

    await minh.getByRole('textbox', { name: columnName('vi', 'title'), exact: true }).focus();
    await expect(linh.getByRole('group', { name: 'Also in Title' })).toBeVisible();
    await expect(
        linh.getByRole('group', { name: 'Also in Excerpt' }),
        'leaving a field takes the avatar off it',
    ).toHaveCount(0);

    const focus = frames.filter((frame) => frame.includes('client-focus'));
    expect(focus.length, 'the focus goes over the socket').toBeGreaterThan(0);
    expect(focus.join('\n'), 'it never carries what is typed').not.toContain(typed);

    await minh.close();
    await expect(
        linh.getByRole('group', { name: 'Also in Title' }),
        'a user who leaves the page leaves the field',
    ).toHaveCount(0);
    await expect(linh.getByRole('group', { name: 'Also here' })).toHaveCount(0);
});
