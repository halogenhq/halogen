// A post's article written together (P61), with the demo's server and a Reverb server on their private ports
// (`REVERB_PORT`): Bao, a contributor, and Minh, his editor, have his draft open, type into its Content at once, see
// each other's caret, and end on the same text. The post keeps its saved article until Minh saves, and that save goes
// through the version check like any other and shows in Bao's form. The scenario writes a draft for the run.
import type { Browser, Page } from '@playwright/test';

import { translated } from './forge';
import { expect, openDashboard, type Role, sessionFile, test, toast } from './support';

/** A browser of its own, with the session of the seeded staff member who has `role`. */
async function staffPage(browser: Browser, role: Role) {
    const page = await (await browser.newContext({ storageState: sessionFile(role) })).newPage();
    await openDashboard(page);
    return page;
}

// Bao and Minh read the panel in Vietnamese.
const content = (page: Page) => page.getByRole('textbox', { name: 'Nội dung' });

/** Bao's new draft, open in his browser and in Minh's, with its edit page's URL. */
async function coWritten(browser: Browser, title: string) {
    const bao = await staffPage(browser, 'contributor');
    await bao.goto('/admin/forge/posts/create');
    await bao.getByRole('textbox', { name: 'Tiêu đề', exact: true }).fill(title);
    await content(bao).click();
    await content(bao).pressSequentially('Begin small.');
    // Both read the panel in Vietnamese.
    await bao.getByRole('button', { name: 'Tạo', exact: true }).click();
    await bao.waitForURL(/\/admin\/forge\/posts\/\d+\/edit(\?|$)/);
    const edit = bao.url().split('?')[0];
    const minh = await staffPage(browser, 'editor');
    await minh.goto(edit);
    await expect(content(minh)).toContainText('Begin small.');
    return { bao, minh, edit };
}

/** The post's article as the editor-in-chief reads it on its View page, which shows the record as saved. */
async function savedArticle(browser: Browser, edit: string) {
    const linh = await staffPage(browser, 'admin');
    await linh.goto(edit.replace(/\/edit$/, ''));
    return linh.getByRole('main');
}

test('the writer and his editor type into one article and see each other', async ({ browser, run }) => {
    const { bao, minh } = await coWritten(browser, `Co-written ${run}`);

    await content(bao).click();
    await bao.keyboard.press('End');
    await bao.keyboard.type(' Measure first.');
    await expect(content(minh), "Bao's words reach Minh's editor").toContainText('Begin small. Measure first.');
    await expect(content(minh).getByText('Bao Le'), "Minh sees Bao's caret, with his name").toBeVisible();

    // Minh puts his caret at the start of the article, its one paragraph, with a click before its first word.
    await content(minh).getByRole('paragraph').click({ position: { x: 1, y: 4 } });
    await minh.keyboard.type('Rule one: ');
    // Minh's caret, with his name and his role in Bao's language, stays after his words in Bao's editor.
    await expect(content(bao), "Minh's words reach Bao's editor").toContainText(
        /Rule one: (Minh Nguyen \([^)]+\))?Begin small\. Measure first\./,
    );
    await expect(content(bao).getByText('Minh Nguyen'), "Bao sees Minh's caret").toBeVisible();
    await expect(content(minh)).toContainText('Rule one: Begin small. Measure first.');
});

test("Minh's save goes through the version check and shows in Bao's form", async ({ browser, run }) => {
    const { bao, minh, edit } = await coWritten(browser, `Co-saved ${run}`);
    await content(minh).click();
    await minh.keyboard.press('End');
    await minh.keyboard.type(' Then ship.');
    await expect(content(bao)).toContainText('Begin small. Then ship.');

    const landed = minh.waitForResponse(
        (response) => response.request().method() === 'GET' && response.url().split('?')[0] === edit,
    );
    await minh.getByRole('button', { name: 'Lưu thay đổi', exact: true }).click();
    await landed;
    await expect(toast(minh, translated('vi', 'Post saved'), 'Thông báo').first()).toBeVisible();
    await expect(bao.getByRole('button', { name: 'Xem thay đổi' }), 'the save conflicts with nothing').toHaveCount(0);
    await expect(content(bao)).toContainText('Begin small. Then ship.');
    await expect(await savedArticle(browser, edit)).toContainText('Begin small. Then ship.');

    // Bao, who can't publish, saves his own change as any update, on the version that Minh's save left.
    await content(bao).click();
    await bao.keyboard.press('End');
    await bao.keyboard.type(' Measure twice.');
    await bao.getByRole('button', { name: 'Lưu thay đổi', exact: true }).click();
    await expect(toast(bao, translated('vi', 'Post saved'), 'Thông báo').first()).toBeVisible();
    await expect(bao.getByRole('button', { name: 'Xem thay đổi' })).toHaveCount(0);
    await expect(content(minh)).toContainText('Begin small. Then ship. Measure twice.');
});

test('the post keeps its saved article while they type, until one of them saves', async ({ browser, run }) => {
    const { bao, minh, edit } = await coWritten(browser, `Co-drafted ${run}`);
    await content(bao).click();
    await bao.keyboard.press('End');
    await bao.keyboard.type(' Draft only.');
    await expect(content(minh)).toContainText('Begin small. Draft only.');

    const saved = await savedArticle(browser, edit);
    await expect(saved).toContainText('Begin small.');
    await expect(saved, 'syncing the draft saves nothing').not.toContainText('Draft only.');
});
