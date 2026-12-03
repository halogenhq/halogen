// E2E for the Post form's rich editor on its HTML `content`: formatting from the toolbar, a link, an attached image
// that uploads to the private disk before the save, and the saved image shown again through its signed URL on the
// edit page.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/rich-editor.mjs
//
// See `support.mjs` for the browser. It creates a draft named for the run.
import { base, check, checkNoErrors, launch, logIn, run, watch } from './support.mjs';

// A 1×1 PNG.
const png = Buffer.from(
    'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==',
    'base64',
);

const browser = await launch();
const errors = [];
const page = watch(await browser.newPage(), errors);

const title = `Rich post ${run}`;
const editor = () => page.getByRole('textbox', { name: 'Content' });
const toolbar = () => page.getByRole('toolbar', { name: 'Formatting of Content' });

try {
    await logIn(page);

    await page.goto(`${base}/admin/posts/create`);
    await page.getByRole('combobox', { name: 'Author' }).click();
    await page.getByRole('option', { name: 'Linh Tran', exact: true }).click();
    await page.getByLabel('Title', { exact: true }).fill(title);

    // The title is the page's `h1`, so the toolbar offers headings from the second level.
    check(
        (await toolbar().getByRole('button', { name: 'Heading 1', exact: true }).count()) === 0 &&
            (await toolbar().getByRole('button', { name: 'Heading 2', exact: true }).count()) === 1,
        'the toolbar leaves out Heading 1',
    );

    // The toolbar formats what the user types next, and is one tab stop that the arrow keys move along.
    await editor().click();
    await page.keyboard.type('Welcome ');
    const bold = toolbar().getByRole('button', { name: 'Bold', exact: true });
    await bold.click();
    check((await bold.getAttribute('aria-pressed')) === 'true', 'the bold button is pressed once bold is on');
    await page.keyboard.type('everyone');
    check((await editor().locator('strong').textContent()) === 'everyone', 'the typed text is bold');
    await bold.focus();
    await page.keyboard.press('ArrowRight');
    const focused = await page.evaluate(() => document.activeElement?.getAttribute('aria-label'));
    check(focused === 'Italic', 'the right arrow moves to the next button');

    // A link applies to the selected word.
    await editor().click();
    await page.keyboard.press('End');
    await page.keyboard.down('Shift');
    for (let i = 0; i < 'everyone'.length; i++) await page.keyboard.press('ArrowLeft');
    await page.keyboard.up('Shift');
    await toolbar().getByRole('button', { name: 'Link', exact: true }).click();
    await page.getByLabel('Link address').fill('https://theforge.example/guides');
    await page.getByRole('button', { name: 'Apply', exact: true }).click();
    check(
        (await editor().locator('a').getAttribute('href')) === 'https://theforge.example/guides',
        'the link applies to the selection',
    );

    // An attached image uploads, then shows in the content with its token.
    await editor().click();
    await page.keyboard.press('End');
    await page.locator('input[type=file][multiple]').setInputFiles({
        name: 'diagram.png',
        mimeType: 'image/png',
        buffer: png,
    });
    await editor().locator('img[data-id]').waitFor();
    check(true, 'the attached image shows in the editor');

    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/posts\/\d+\/edit$/);
    const image = editor().locator('img[data-id^="posts/"]');
    await image.waitFor();
    check((await image.getAttribute('src'))?.includes('signature='), 'the saved image shows through a signed URL');
    check(
        (await editor().locator('a[href="https://theforge.example/guides"] strong').textContent()) === 'everyone',
        'the saved content keeps its formatting and link',
    );
    check(
        await image.evaluate((element) => element.complete && element.naturalWidth > 0),
        'the signed URL serves the image',
    );

    checkNoErrors(errors);
} finally {
    await browser.close();
}
