// A post's review thread (P60), with the demo's server and a Reverb server on their private ports (`REVERB_PORT`): Bao,
// a contributor, opens the Discussion sheet beside his post's form, where the mention picker offers only those who may
// read the post; Minh, his editor, has the same thread open in another browser, sees Bao's message arrive without a
// reload, and hears it announced; a message's `<script>` shows as text. Minh asks the assistant, whose answer Bao reads
// too, and the seed's answer that failed is Minh's alone. The scenario writes a draft for the run and leaves the seeded
// threads as they are. Bao and Minh read the panel in Vietnamese.
import type { Browser, Page } from '@playwright/test';

import { audit, expect, staffPage, test } from './support';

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
    await bao.getByRole('textbox', { name: 'Tiêu đề', exact: true }).fill(`Review thread ${run}`);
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
    await bao.getByRole('textbox', { name: 'Tiêu đề', exact: true }).fill(`Hostile thread ${run}`);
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

test("the assistant's answer to an editor reaches the writer's open sheet", async ({ browser, run }) => {
    const bao = await staffPage(browser, 'contributor');
    await bao.goto('/admin/forge/posts/create');
    await bao.getByRole('textbox', { name: 'Tiêu đề', exact: true }).fill(`Open questions ${run}`);
    await bao.getByRole('button', { name: 'Tạo', exact: true }).click();
    await bao.waitForURL(/\/admin\/forge\/posts\/\d+\/edit(\?|$)/);
    const edit = bao.url().split('?')[0];
    const baoSheet = await openDiscussion(bao);
    await baoSheet.getByRole('textbox', { name: 'Tin nhắn' }).fill(`Who checks the numbers ${run}?`);
    await baoSheet.getByRole('button', { name: 'Gửi', exact: true }).click();
    await expect(baoSheet.getByRole('article', { name: 'Bạn' })).toBeVisible();
    await expect(
        baoSheet.getByRole('button', { name: 'Hỏi trợ lý' }),
        'a contributor may not use the assistant',
    ).toHaveCount(0);

    const minh = await staffPage(browser, 'editor');
    await minh.goto(edit);
    const minhSheet = await openDiscussion(minh);
    await minhSheet.getByRole('button', { name: 'Hỏi trợ lý' }).click();
    await expect(minhSheet.getByText('Trợ lý đọc cuộc thảo luận này')).toBeVisible();
    await minhSheet.getByRole('textbox', { name: 'Tin nhắn' }).pressSequentially('Ở đây còn gì chưa xong?');
    await audit(minh, 'a question to the assistant');
    await minhSheet.getByRole('button', { name: 'Gửi', exact: true }).click();

    await expect(minhSheet.getByRole('article', { name: 'Trợ lý, bạn hỏi' })).toContainText(
        `Who checks the numbers ${run}?`,
    );
    await expect(
        baoSheet.getByRole('article', { name: 'Trợ lý, Minh Nguyen hỏi' }),
        'the answer arrives in the other browser without a reload',
    ).toContainText(`Who checks the numbers ${run}?`);
    await audit(minh, "the assistant's answer");
});

test('an answer that failed shows to whoever asked, and to nobody else', async ({ browser }) => {
    const minh = await staffPage(browser, 'editor');
    // The seed's post whose thread has an answer that never came, #7.
    await minh.goto('/admin/forge/posts/7/edit');
    const minhSheet = await openDiscussion(minh);
    const failed = minhSheet.getByRole('article', { name: 'Trợ lý, bạn hỏi' });
    await expect(failed).toContainText('Trợ lý không trả lời được. Chỉ bạn thấy dòng này.');
    await expect(failed.getByRole('button', { name: 'Thử lại' })).toBeVisible();

    const linh = await staffPage(browser, 'admin');
    await linh.goto('/admin/forge/posts/7/edit');
    await linh.getByRole('button', { name: /^Discussion/ }).click();
    const linhSheet = linh.getByRole('region', { name: 'Discussion' });
    await expect(linhSheet.getByRole('article', { name: 'Minh Nguyen' })).toContainText('What is still open here?');
    await expect(linhSheet.getByRole('article', { name: /^Assistant/ })).toHaveCount(0);
});
