// Live record forms (D55), with the demo's server and a Reverb server on their private ports (`REVERB_PORT`): the
// editor-in-chief and a section editor have one post open. A save of the section editor's reloads the post alone in the
// other form, whose untouched excerpt takes the saved value while the title being typed keeps the user's; where both
// changed the excerpt, a banner says who saved and offers the choice of the value to keep, after which the user's save
// goes through; and a delete tells the other form that the post is gone. A title typed while the response of that reload
// is held back stays too. Each scenario writes a draft for the run.
import type { Browser, Page } from '@playwright/test';

import { expect, openDashboard, type Role, sessionFile, test, toast } from './support';

/** A browser of its own, with the session of the seeded staff member who has `role`. */
async function staffPage(browser: Browser, role: Role) {
    const page = await (await browser.newContext({ storageState: sessionFile(role) })).newPage();
    await openDashboard(page);
    return page;
}

// Linh reads the panel in English, and Minh in Vietnamese, whose editor's Heading tools share the title's label.
const title = (page: Page) => page.getByRole('textbox', { name: /^(Title|Tiêu đề)$/ });
const excerpt = (page: Page) => page.getByLabel(/^(Excerpt|Đoạn trích)$/);

/**
 * Saves the page's edit form with its button, which `label` names in the user's language, and waits for the edit page
 * it lands back on.
 */
async function save(page: Page, label = 'Save changes') {
    const edit = page.url().split('?')[0];
    const landed = page.waitForResponse(
        (response) => response.request().method() === 'GET' && response.url().split('?')[0] === edit,
    );
    await page.getByRole('button', { name: label, exact: true }).click();
    await landed;
}

/** Linh and Minh, each in a browser of their own, on the edit form of a draft that Linh writes. */
async function twoEditors(browser: Browser, draft: string) {
    const linh = await staffPage(browser, 'admin');
    await linh.goto('/admin/forge/posts/create');
    await title(linh).fill(draft);
    await linh.getByRole('button', { name: 'Create', exact: true }).click();
    await linh.waitForURL(/\/admin\/forge\/posts\/\d+\/edit(\?|$)/);
    const edit = linh.url().split('?')[0];
    const minh = await staffPage(browser, 'editor');
    await minh.goto(edit);
    await expect(linh.getByRole('group', { name: 'Also here' }), 'the other editor is shown').toBeVisible();
    return { linh, minh, edit };
}

test('a title typed while the record reloads stays', async ({ browser, run }) => {
    const { linh, minh, edit } = await twoEditors(browser, `Slow reload ${run}`);
    let release!: () => void;
    const released = new Promise<void>((resolve) => (release = resolve));
    let answer!: () => void;
    const answered = new Promise<void>((resolve) => (answer = resolve));
    await linh.route(
        (url) => url.href.split('?')[0] === edit,
        async (route) => {
            const only = route.request().headers()['x-inertia-partial-data']?.split(',') ?? [];
            if (!only.includes('record')) return route.fallback();
            const response = await route.fetch();
            answer();
            await released;
            return route.fulfill({ response });
        },
    );

    await excerpt(minh).fill('A first teaser.');
    await save(minh, 'Lưu thay đổi');
    await answered;
    await title(linh).fill(`Slow reload ${run}, retitled`);
    await expect(excerpt(linh), 'the response is held back').toHaveValue('');
    release();

    await expect(excerpt(linh), 'the untouched excerpt takes the saved value').toHaveValue('A first teaser.');
    await expect(title(linh), 'the title typed meanwhile stays').toHaveValue(`Slow reload ${run}, retitled`);
    await expect(linh.getByRole('button', { name: 'Review changes' }), 'nothing conflicts').toHaveCount(0);
    await save(linh);
    await expect(toast(linh, /saved/i).first()).toBeVisible();
    await minh.reload();
    await expect(title(minh)).toHaveValue(`Slow reload ${run}, retitled`);
});

test("another editor's save goes into the fields the user left alone", async ({ browser, run }) => {
    const { linh, minh } = await twoEditors(browser, `Live draft ${run}`);

    // Linh retitles the post while Minh, who reads the panel in Vietnamese, writes its excerpt and saves.
    await title(linh).fill(`Live draft ${run}, retitled`);
    await excerpt(minh).fill('A first teaser.');
    await save(minh, 'Lưu thay đổi');
    await expect(excerpt(linh), 'the untouched excerpt takes the saved value').toHaveValue('A first teaser.');
    await expect(title(linh), "the title being typed keeps the user's value").toHaveValue(
        `Live draft ${run}, retitled`,
    );
    await expect(linh.getByRole('button', { name: 'Review changes' }), 'nothing conflicts').toHaveCount(0);

    // Both change the excerpt: Linh's form keeps hers and says who saved theirs.
    await excerpt(linh).fill('My teaser.');
    await excerpt(minh).fill('Their teaser.');
    await save(minh, 'Lưu thay đổi');
    const review = linh.getByRole('button', { name: 'Review changes' });
    await expect(review, 'the conflict shows a banner').toBeVisible();
    await expect(linh.getByText(/Minh Nguyen.* saved this/)).toBeVisible();
    await expect(excerpt(linh), "the user's value stays").toHaveValue('My teaser.');
    await review.click();
    const dialog = linh.getByRole('alertdialog');
    await expect(dialog.getByText('Their teaser.')).toBeVisible();
    await dialog.getByRole('radio', { name: 'Keep mine' }).click();
    await dialog.getByRole('button', { name: 'Use this value', exact: true }).click();
    await expect(review).toHaveCount(0);

    // The choice adopted the saved version: the save goes through without asking again.
    await save(linh);
    await expect(toast(linh, /saved/i).first()).toBeVisible();
    await expect(linh.getByRole('alertdialog')).toHaveCount(0);
    await minh.reload();
    await expect(excerpt(minh)).toHaveValue('My teaser.');
    await expect(title(minh)).toHaveValue(`Live draft ${run}, retitled`);

    // A delete, from the header's "More" menu where destructive actions go apart, tells the other form that the post is
    // gone. Minh's reloaded form first joins the post's channels and its article's document, as it does before anyone
    // works in it.
    await minh.waitForLoadState('networkidle');
    await minh.getByRole('group', { name: 'Thao tác của trang' }).getByRole('button', { name: 'Thêm' }).click();
    await minh.getByRole('menuitem', { name: 'Xóa', exact: true }).click();
    await minh.getByRole('alertdialog').getByRole('button', { name: 'Xóa bài viết', exact: true }).click();
    await expect(linh.getByText(/Minh Nguyen.* deleted this record/)).toBeVisible();
});
