// E2E for the comment form's Markdown editor on its `body`: the toolbar and its shortcut wrap the selection, Markdown
// typed and undone on the textarea's own undo stack, a block button that prefixes the line, a preview that renders it
// sanitized, and the Markdown saved as the reader wrote it.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/markdown-editor.mjs
//
// See `support.mjs` for the browser. It creates an approved comment on a seeded post, from a reader named for the run.
import { base, check, checkNoErrors, launch, logIn, run, watch } from './support.mjs';

const browser = await launch();
const errors = [];
const page = watch(await browser.newPage(), errors);

const body = () => page.getByLabel('Body', { exact: true });
const select = (start, end) => body().evaluate((element, [start, end]) => element.setSelectionRange(start, end), [start, end]);

try {
    await logIn(page);

    await page.goto(`${base}/admin/comments/create`);
    await page.getByRole('combobox', { name: 'Post', exact: true }).fill('Rust 1.92 in practice');
    await page.getByRole('option', { name: 'Rust 1.92 in practice', exact: true }).click();
    await page.getByLabel('Author name', { exact: true }).fill(`Reader ${run}`);
    await page.getByLabel('Author email', { exact: true }).fill(`reader-${run}@example.net`);
    await page.getByRole('combobox', { name: 'Status', exact: true }).click();
    await page.getByRole('option', { name: 'Approved', exact: true }).click();

    // The toolbar wraps the selection, and the textarea's own undo takes it back.
    await body().click();
    await page.keyboard.type('Thanks for this');
    await select(11, 15);
    const toolbar = page.getByRole('toolbar', { name: 'Formatting of Body' });
    await toolbar.getByRole('button', { name: 'Bold', exact: true }).click();
    check((await body().inputValue()) === 'Thanks for **this**', 'bold wraps the selection');
    await toolbar.getByRole('button', { name: 'Undo', exact: true }).click();
    check((await body().inputValue()) === 'Thanks for this', 'undo takes the bold back');
    await select(11, 15);
    await page.keyboard.press('ControlOrMeta+B');
    check((await body().inputValue()) === 'Thanks for **this**', 'the shortcut wraps the selection');

    // A block button prefixes the line, and the preview renders the Markdown without its scripts, which a reader
    // may well paste. The caret goes to the end by its offset, as `End` doesn't move it on macOS.
    await select(19, 19);
    await page.keyboard.type('\nNice<img src="data:," onerror="window.pwned=1">');
    await toolbar.getByRole('button', { name: 'Quote', exact: true }).click();
    check((await body().inputValue()).includes('\n> Nice<img'), 'Quote prefixes the line');
    await page.getByRole('tab', { name: 'Preview' }).click();
    const preview = page.getByRole('tabpanel');
    await preview.locator('blockquote').waitFor();
    check((await preview.locator('strong').textContent()) === 'this', 'the preview renders the Markdown');
    check(
        (await preview.locator('img').getAttribute('onerror')) === null && !(await page.evaluate(() => window.pwned)),
        'the preview drops the event handler',
    );

    await page.getByRole('tab', { name: 'Write' }).click();
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/comments\/\d+\/edit$/);
    check(
        (await body().inputValue()) === 'Thanks for **this**\n> Nice<img src="data:," onerror="window.pwned=1">',
        'the Markdown saves as written',
    );

    checkNoErrors(errors);
} finally {
    await browser.close();
}
