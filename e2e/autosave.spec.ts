// The post form's sticky actions and autosave. The bar with Save and Cancel stays in view at the top of a long form, says
// that a changed form is unsaved, and saves on ⌘S or Ctrl+S; a post's edit page saves on its own five seconds after the
// writer stops typing, quietly, and says that it saved. It creates a post named for the run.
import type { Page } from '@playwright/test';

import { expect, logIn, test } from './support';

const status = (page: Page) =>
    page.getByRole('status').filter({ hasText: /^(Unsaved changes|Saving…|Saved|Not saved)$/ });
const toast = (page: Page, text: string) => page.locator('[data-slot="toast"]').filter({ hasText: text });

test('a post saves on its own, and on mod+S, from a bar that stays in view', async ({ page, run }) => {
    await logIn(page);
    await page.goto('/admin/posts/create');
    await page.getByLabel('Title', { exact: true }).fill(`Autosave ${run}`);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/posts\/\d+\/edit$/);
    const edit = page.url();

    const save = page.getByRole('button', { name: 'Save changes', exact: true });
    await expect(save, 'the bar stays in view at the top of the long form').toBeInViewport();

    const excerpt = page.getByLabel('Excerpt', { exact: true });
    await excerpt.fill(`Written ${run}`);
    await expect(status(page), 'a changed form says that it is unsaved').toHaveText('Unsaved changes');
    await expect(status(page), 'it saves on its own once the writer stops').toHaveText('Saved', { timeout: 15_000 });
    await expect(toast(page, 'Post saved'), 'quietly').toHaveCount(0);
    await expect(page, 'on the same page').toHaveURL(edit);
    await page.reload();
    await expect(excerpt, 'the autosave wrote the post').toHaveValue(`Written ${run}`);

    await excerpt.fill(`Rewritten ${run}`);
    await excerpt.press('ControlOrMeta+s');
    await expect(toast(page, 'Post saved'), 'mod+S saves the form').toBeVisible();
    await page.reload();
    await expect(excerpt).toHaveValue(`Rewritten ${run}`);
});
