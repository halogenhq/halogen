// The Post form's rich editor on its HTML `content`: formatting from the toolbar, a link, an attached image that
// uploads to the private disk before the save, and the saved image shown again through its signed URL on the edit
// page. It creates a draft named for the run. The other scenarios save nothing.
import { expect, giveImage, PNG, staff, test } from './support';

test.use({ storageState: staff('admin') });

test("a post's rich content", async ({ page, run }) => {
    const editor = page.getByRole('textbox', { name: 'Content' });
    const toolbar = page.getByRole('toolbar', { name: 'Formatting of Content' });

    await page.goto('/admin/forge/posts/create');
    await page.getByLabel('Title', { exact: true }).fill(`Rich post ${run}`);

    // The title is the page's `h1`, so the toolbar's Heading menu offers headings from the second level.
    await toolbar.getByRole('button', { name: 'Heading', exact: true }).click();
    const headings = page.getByRole('menu');
    await expect(
        headings.getByRole('menuitemcheckbox', { name: 'Heading 1', exact: true }),
        'the Heading menu leaves out Heading 1',
    ).toHaveCount(0);
    await expect(
        headings.getByRole('menuitemcheckbox', { name: 'Heading 2', exact: true }),
        'and offers Heading 2',
    ).toHaveCount(1);
    await page.keyboard.press('Escape');
    await expect(headings).toHaveCount(0);

    // The toolbar formats what the user types next, and is one tab stop that the arrow keys move along.
    await editor.click();
    await page.keyboard.type('Welcome ');
    const bold = toolbar.getByRole('button', { name: 'Bold', exact: true });
    await bold.click();
    await expect(bold, 'the bold button is pressed once bold is on').toHaveAttribute('aria-pressed', 'true');
    // The toolbar's toggle takes the focus as it is pressed, and the editor's command takes it back on the next frame.
    await expect(editor, 'the editor keeps the focus').toBeFocused();
    await page.keyboard.type('everyone');
    await expect(editor.getByRole('strong'), 'the typed text is bold').toHaveText('everyone');
    await bold.focus();
    await page.keyboard.press('ArrowRight');
    await expect(
        toolbar.getByRole('button', { name: 'Italic', exact: true }),
        'the right arrow moves to the next button',
    ).toBeFocused();
    await expect(page.getByRole('tooltip'), 'which shows its name and its shortcut').toContainText(
        /Italic.*(⌘|Ctrl\+)I/,
    );

    // A link applies to the selected word.
    await editor.click();
    await page.keyboard.press('End');
    await page.keyboard.down('Shift');
    for (let i = 0; i < 'everyone'.length; i++) await page.keyboard.press('ArrowLeft');
    await page.keyboard.up('Shift');
    await toolbar.getByRole('button', { name: 'Link', exact: true }).click();
    await page.getByLabel('Link address').fill('https://theforge.example/guides');
    await page.getByRole('button', { name: 'Apply', exact: true }).click();
    // The link's popover closes over the editor, which the next click would otherwise land on.
    await expect(page.getByRole('dialog')).toHaveCount(0);
    await expect(editor.getByRole('link'), 'the link applies to the selection').toHaveAttribute(
        'href',
        'https://theforge.example/guides',
    );

    // An attached image uploads, then shows in the content with its token.
    await editor.click();
    await page.keyboard.press('End');
    const chooser = page.waitForEvent('filechooser');
    // The toolbar's last groups fold into its overflow menu on a desk's screen.
    await toolbar.getByRole('button', { name: 'More formatting', exact: true }).click();
    await page.getByRole('menuitem', { name: 'Attach images', exact: true }).click();
    await (await chooser).setFiles({ name: 'diagram.png', mimeType: 'image/png', buffer: PNG });
    // It is decorative until its alternative text says what it shows.
    await expect(editor.getByRole('img'), 'the attached image starts as decoration').toHaveCount(0);
    await editor.locator('img[data-id]').click();
    await page.getByRole('button', { name: 'Alternative text', exact: true }).click();
    await page.getByRole('textbox', { name: 'Alternative text' }).fill('The parts of the panel');
    await page.getByRole('button', { name: 'Apply', exact: true }).click();
    await expect(editor.getByRole('img', { name: 'The parts of the panel' }), 'and then shows its name').toBeVisible();

    // Its caption goes below it. The arrow keys go back to the image and down again, and Enter goes to the next line.
    await editor.locator('img[data-id]').click();
    await page.getByRole('button', { name: 'Caption', exact: true }).click();
    await expect(editor, 'the caret goes into the caption').toBeFocused();
    await page.keyboard.type('at the desk');
    await page.keyboard.press('Home');
    await page.keyboard.press('ArrowLeft');
    await expect(editor.locator('figure'), 'the image is selected').toHaveClass(/ProseMirror-selectednode/);
    await page.keyboard.press('ArrowDown');
    await page.keyboard.type('Drawn ');
    await page.keyboard.press('End');
    await page.keyboard.press('Enter');
    await page.keyboard.type('And so it goes.');
    const figure = editor.getByRole('figure', { name: 'Drawn at the desk' });
    await expect(figure, 'the caption holds its own words alone').toHaveText('Drawn at the desk');

    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/posts\/\d+\/edit(\?|$)/);
    const image = editor.getByRole('img', { name: 'The parts of the panel' });
    await expect(image, 'the saved image is stored under the post').toHaveAttribute('data-id', /^posts\//);
    await expect(image, 'the saved image shows through a signed URL').toHaveAttribute('src', /signature=/);
    await expect(figure.getByRole('img'), 'the saved image keeps its caption').toHaveCount(1);
    const link = editor.getByRole('link', { name: 'everyone', exact: true });
    await expect(link, 'the saved content keeps its link').toHaveAttribute('href', 'https://theforge.example/guides');
    await expect(link.getByRole('strong'), 'and its formatting').toHaveText('everyone');
    await expect
        .poll(() => image.evaluate((element: HTMLImageElement) => element.complete && element.naturalWidth > 0), {
            message: 'the signed URL serves the image',
        })
        .toBe(true);
});

test('images attached together and what is typed after them all stay', async ({ page }) => {
    const editor = page.getByRole('textbox', { name: 'Content' });
    const toolbar = page.getByRole('toolbar', { name: 'Formatting of Content' });
    const images = editor.locator('img[data-id]');
    const attach = async (...names: string[]) => {
        const chooser = page.waitForEvent('filechooser');
        await toolbar.getByRole('button', { name: 'More formatting', exact: true }).click();
        await page.getByRole('menuitem', { name: 'Attach images', exact: true }).click();
        await (await chooser).setFiles(names.map((name) => ({ name, mimeType: 'image/png', buffer: PNG })));
    };
    await page.goto('/admin/forge/posts/create');
    await editor.click();
    await attach('first.png', 'second.png');
    await expect(images, 'both images show').toHaveCount(2);
    await attach('third.png');
    await expect(images, 'the next one joins them').toHaveCount(3);
    await expect(editor, 'the editor has the focus').toBeFocused();
    await page.keyboard.type('Caption');
    await expect(editor.getByText('Caption'), 'the text goes after them').toBeVisible();
    await expect(images, 'and replaces none').toHaveCount(3);
});

test('a pasted image goes at the caret, and a dropped one where the user lets it go', async ({ page }) => {
    const editor = page.getByRole('textbox', { name: 'Content' });
    const images = editor.locator('img[data-id]');
    await page.goto('/admin/forge/posts/create');
    await editor.click();
    await page.keyboard.type('Before');
    await page.keyboard.press('Enter');
    await page.keyboard.type('After');

    // The user writes on at the end while the dropped image uploads.
    let upload = () => {};
    const held = new Promise<void>((resolve) => (upload = resolve));
    await page.route('**/admin/forge/uploads*', async (route) => {
        await held;
        await route.continue();
    });
    const line = (await editor.getByText('Before', { exact: true }).boundingBox())!;
    await giveImage(editor, 'map.png', { place: { x: line.x + line.width - 2, y: line.y + line.height / 2 } });
    await editor.getByText('After', { exact: true }).click();
    await page.keyboard.press('End');
    await page.keyboard.type('wards');
    upload();
    await expect(images, 'the dropped image uploads and shows').toHaveCount(1);
    // What stands in the editor, in its order.
    const order = () =>
        editor.evaluate((element) =>
            [...element.children]
                .map((child) => (child.matches('img') || child.querySelector('img') ? 'image' : child.textContent))
                .filter(Boolean),
        );
    expect(await order(), 'between the lines that it was dropped between').toEqual(['Before', 'image', 'Afterwards']);
    await expect(page.locator('[class*="prosemirror-dropcursor"]'), 'and its line is gone').toHaveCount(0);

    await page.keyboard.type('!');
    await giveImage(editor, 'shot.png');
    await expect(images, 'the pasted image uploads and shows').toHaveCount(2);
    expect(await order(), 'after the line with the caret').toEqual(['Before', 'image', 'Afterwards!', 'image']);

    // A spreadsheet copies its cells as text, as HTML and as a picture.
    await page.keyboard.type('Figures: ');
    await giveImage(editor, 'cells.png', {
        text: { 'text/plain': 'Q1', 'text/html': '<table><tr><td>Q1</td></tr></table>' },
    });
    await expect(editor.getByRole('cell', { name: 'Q1' }), 'cells paste as a table').toBeVisible();
    await expect(images, 'without their picture').toHaveCount(2);
});

// ProseMirror scrolls the caret into view itself, so the editor keeps the line that it types on clear of the sticky
// toolbar above and the sticky action bar below, typing down past the fold and moving back up.
test('the caret stays clear of the sticky toolbar and the action bar', async ({ page }) => {
    const editor = page.getByRole('textbox', { name: 'Content' });
    await page.setViewportSize({ width: 1280, height: 720 });
    await page.goto('/admin/forge/posts/create');
    await page.getByLabel('Title', { exact: true }).fill('A long draft');
    await editor.click();

    // The caret's line, the toolbar's bottom edge and the action bar's top edge, in the viewport.
    const bounds = () =>
        page.evaluate(() => {
            const node = window.getSelection()?.focusNode;
            const line = (node instanceof Element ? node : node?.parentElement)?.closest('p, h2, h3, li');
            const toolbar = document.querySelector('[role="toolbar"][aria-label="Formatting of Content"]');
            const bar = document.querySelector('[data-sticky-action-bar]');
            return {
                top: line!.getBoundingClientRect().top,
                bottom: line!.getBoundingClientRect().bottom,
                below: toolbar!.getBoundingClientRect().bottom,
                above: bar ? bar.getBoundingClientRect().top : window.innerHeight,
            };
        });

    for (let line = 1; line <= 40; line++) {
        await page.keyboard.type(`Line ${line} of a draft that runs past the fold.`);
        await page.keyboard.press('Enter');
    }
    const typed = await bounds();
    expect(typed.bottom, 'the line being typed stays above the action bar').toBeLessThanOrEqual(typed.above);
    expect(typed.top, 'and below the toolbar').toBeGreaterThanOrEqual(typed.below);

    for (let line = 0; line < 40; line++) await page.keyboard.press('ArrowUp');
    const moved = await bounds();
    expect(moved.top, 'the line moved up to stays below the toolbar').toBeGreaterThanOrEqual(moved.below);
    expect(moved.bottom, 'and above the action bar').toBeLessThanOrEqual(moved.above);
});
