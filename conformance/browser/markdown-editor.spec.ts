// The comment form's Markdown editor on its `body`, where jsdom has no undo stack: the toolbar's change undone on the
// textarea's own, a preview that renders the Markdown sanitized, and the Markdown saved as the reader wrote it. It
// creates an approved comment on a seeded post, from a reader named for the run.
import { expect, giveImage, staff, test } from './support';

test.use({ storageState: staff('admin') });

declare global {
    interface Window {
        pwned?: number;
    }
}

test("a comment's Markdown body", async ({ page, run }) => {
    const body = page.getByLabel('Body', { exact: true });
    const select = (start: number, end: number) =>
        body.evaluate(
            (element: HTMLTextAreaElement, [start, end]) => element.setSelectionRange(start, end),
            [start, end],
        );

    await page.goto('/admin/forge/comments/create');
    await page.getByRole('combobox', { name: 'Post', exact: true }).fill('Rust 1.92 in practice');
    await page.getByRole('option', { name: 'Rust 1.92 in practice', exact: true }).click();
    await page.getByLabel('Author name', { exact: true }).fill(`Reader ${run}`);
    await page.getByLabel('Author email', { exact: true }).fill(`reader-${run}@example.net`);
    await page.getByRole('combobox', { name: 'Status', exact: true }).click();
    await page.getByRole('option', { name: 'Approved', exact: true }).click();

    // The toolbar wraps the selection, and the textarea's own undo takes it back.
    await body.click();
    await page.keyboard.type('Thanks for this');
    await select(11, 15);
    const toolbar = page.getByRole('toolbar', { name: 'Formatting of Body' });
    await toolbar.getByRole('button', { name: 'Bold', exact: true }).click();
    await expect(body, 'bold wraps the selection').toHaveValue('Thanks for **this**');
    await toolbar.getByRole('button', { name: 'Undo', exact: true }).click();
    await expect(body, 'undo takes the bold back').toHaveValue('Thanks for this');

    // The preview renders the Markdown without its scripts, which a reader may well paste.
    await body.fill('Thanks for **this**\n> Nice<img src="data:," onerror="window.pwned=1">');
    await page.getByRole('tab', { name: 'Preview' }).click();
    const preview = page.getByRole('tabpanel');
    await preview.getByRole('blockquote').waitFor();
    await expect(preview.getByRole('strong'), 'the preview renders the Markdown').toHaveText('this');
    await expect(preview.getByRole('img'), 'the preview drops the event handler').not.toHaveAttribute('onerror');
    expect(await page.evaluate(() => window.pwned), 'the event handler never runs').toBeUndefined();

    await page.getByRole('tab', { name: 'Write' }).click();
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/comments\/\d+\/edit(\?|$)/);
    await expect(body, 'the Markdown saves as written').toHaveValue(
        'Thanks for **this**\n> Nice<img src="data:," onerror="window.pwned=1">',
    );
});

test('an image pasted or dropped into the Markdown, which saves nothing', async ({ page }) => {
    const body = page.getByLabel('Body', { exact: true });
    await page.goto('/admin/forge/comments/create');
    await body.click();
    await page.keyboard.type('See');
    await giveImage(body, 'shot.png');
    await expect(body, 'the pasted image goes after the caret').toHaveValue(/^See\n!\[shot\.png\]\([^)]+\)\n$/);
    const text = (await body.boundingBox())!;
    await giveImage(body, 'map.png', { place: { x: text.x + text.width / 2, y: text.y + text.height - 4 } });
    await expect(body, 'and the dropped one below it').toHaveValue(/shot\.png.*\n!\[map\.png\]\([^)]+\)\n$/);
});
