// The comment form's Markdown editor on its `body`: the toolbar and its shortcut wrap the selection, Markdown typed
// and undone on the textarea's own undo stack, a block button that prefixes the line, a preview that renders it
// sanitized, and the Markdown saved as the reader wrote it. It creates an approved comment on a seeded post, from a
// reader named for the run.
import { expect, logIn, test } from './support';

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
    await logIn(page);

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
    await select(11, 15);
    await page.keyboard.press('ControlOrMeta+B');
    await expect(body, 'the shortcut wraps the selection').toHaveValue('Thanks for **this**');

    // A block button prefixes the line, and the preview renders the Markdown without its scripts, which a reader
    // may well paste. The caret goes to the end by its offset, as `End` doesn't move it on macOS.
    await select(19, 19);
    await page.keyboard.type('\nNice<img src="data:," onerror="window.pwned=1">');
    await toolbar.getByRole('button', { name: 'Quote', exact: true }).click();
    await expect(body, 'Quote prefixes the line').toHaveValue(/\n> Nice<img/);
    await page.getByRole('tab', { name: 'Preview' }).click();
    const preview = page.getByRole('tabpanel');
    await preview.getByRole('blockquote').waitFor();
    await expect(preview.getByRole('strong'), 'the preview renders the Markdown').toHaveText('this');
    await expect(preview.getByRole('img'), 'the preview drops the event handler').not.toHaveAttribute('onerror');
    expect(await page.evaluate(() => window.pwned), 'the event handler never runs').toBeUndefined();

    await page.getByRole('tab', { name: 'Write' }).click();
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/comments\/\d+\/edit$/);
    await expect(body, 'the Markdown saves as written').toHaveValue(
        'Thanks for **this**\n> Nice<img src="data:," onerror="window.pwned=1">',
    );
});
