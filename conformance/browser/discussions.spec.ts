// A post's review thread (P60), with the demo's server and a Reverb server on their private ports (`REVERB_PORT`): Bao,
// a contributor, opens the Discussion sheet beside his post's form, where the mention picker offers only those who may
// read the post; Minh, his editor, has the same thread open in another browser, sees Bao's message arrive without a
// reload, and hears it announced; a message's `<script>` shows as text. The scenario writes a draft for the run and
// leaves the seeded threads as they are. Bao and Minh read the panel in Vietnamese.
import type { Browser, Page } from '@playwright/test';

import { columnName } from './backend';
import { audit, expect, openDashboard, type Role, sessionFile, test } from './support';

/** A browser of its own, with the session of the seeded staff member who has `role`. */
async function staffPage(browser: Browser, role: Role) {
    const page = await (await browser.newContext({ storageState: sessionFile(role) })).newPage();
    await openDashboard(page);
    return page;
}

/** Opens the Discussion of the page's record, which docks beside the page on a desktop's screen. */
async function openDiscussion(page: Page) {
    await page.getByRole('button', { name: /^Thảo luận/ }).click();
    const sheet = page.getByRole('region', { name: 'Thảo luận' });
    await expect(sheet).toBeVisible();
    return sheet;
}

test("a writer's message reaches his editor's open sheet without a reload", async ({ browser, run }) => {
    const bao = await staffPage(browser, 'contributor');
    await bao.goto('/admin/forge/posts/create');
    await bao.getByRole('textbox', { name: columnName('vi', 'title'), exact: true }).fill(`Review thread ${run}`);
    await bao.getByRole('button', { name: 'Tạo', exact: true }).click();
    await bao.waitForURL(/\/admin\/forge\/posts\/\d+\/edit(\?|$)/);
    const edit = bao.url().split('?')[0];

    const minh = await staffPage(browser, 'editor');
    await minh.goto(edit);
    const minhSheet = await openDiscussion(minh);
    await expect(minhSheet.getByText('Chưa có tin nhắn nào')).toBeVisible();

    const baoSheet = await openDiscussion(bao);
    const composer = baoSheet.getByRole('textbox', { name: 'Tin nhắn' });
    await composer.fill('@');
    const picker = baoSheet.getByRole('listbox', { name: 'Nhắc tới ai đó' });
    await composer.pressSequentially('Minh');
    await expect(picker.getByRole('option', { name: /Minh Nguyen/ }), 'his editor reads the post').toBeVisible();
    await composer.fill('@An');
    await expect(
        picker.getByRole('option', { name: /An Pham/ }),
        'a staff writer, who reaches only her own posts, is never offered',
    ).toHaveCount(0);

    await composer.fill('@');
    await composer.pressSequentially('Minh');
    await picker.getByRole('option', { name: /Minh Nguyen/ }).click();
    await composer.pressSequentially(`can I cut the cold-start numbers? ${run}`);
    await baoSheet.getByRole('button', { name: 'Gửi', exact: true }).click();
    await expect(composer, 'the composer keeps the focus after sending').toBeFocused();
    await expect(baoSheet.getByRole('article', { name: 'Bạn' })).toContainText(`cold-start numbers? ${run}`);

    await expect(
        minhSheet.getByRole('article', { name: 'Bao Le' }),
        'the message arrives in the other browser without a reload',
    ).toContainText(`cold-start numbers? ${run}`);
    // The page's live region, which every announcement shares, reads it out.
    await expect(minh.getByRole('status').filter({ hasText: 'Tin nhắn mới từ Bao Le' })).toBeAttached();

    await audit(bao, 'the discussion sheet');
});

test("a message's script shows as text, and its javascript: link is dropped", async ({ browser, run }) => {
    const bao = await staffPage(browser, 'contributor');
    await bao.goto('/admin/forge/posts/create');
    await bao.getByRole('textbox', { name: columnName('vi', 'title'), exact: true }).fill(`Hostile thread ${run}`);
    await bao.getByRole('button', { name: 'Tạo', exact: true }).click();
    await bao.waitForURL(/\/admin\/forge\/posts\/\d+\/edit(\?|$)/);

    const sheet = await openDiscussion(bao);
    await sheet
        .getByRole('textbox', { name: 'Tin nhắn' })
        .fill(`<script>window.ran = true</script>\n\nSee [the draft ${run}](javascript:alert(1)).`);
    await sheet.getByRole('button', { name: 'Gửi', exact: true }).click();

    const message = sheet.getByRole('article', { name: 'Bạn' });
    await expect(message).toContainText('<script>window.ran = true</script>');
    await expect(message).toContainText(`the draft ${run}`);
    await expect(message.getByRole('link', { name: `the draft ${run}` })).toHaveCount(0);
    expect(await bao.evaluate(() => (window as { ran?: boolean }).ran)).toBeUndefined();
});

test('the editors plan the next issue in its thread, which the seed starts', async ({ browser }) => {
    const minh = await staffPage(browser, 'editor');
    // The seed's next issue, #5, which is scheduled.
    await minh.goto('/admin/forge/issues/5/edit');

    const sheet = await openDiscussion(minh);
    await expect(sheet.getByRole('article', { name: 'Linh Tran' })).toContainText('The Hanoi meetup is confirmed.');
    await expect(sheet.getByRole('article', { name: 'Bạn' })).toContainText("I'll move the sponsor below it");
});
