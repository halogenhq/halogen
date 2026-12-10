// The editors' suggestions and forms: the Post form's rich editor, whose `@` offers the staff from UI SDK's Trigger
// Menu at the caret, in the top layer, and whose Link opens on its labelled address; its frame's focus ring, the
// registry's; its toolbar, which sticks below the form's section links rather than on them; and the Discussion sheet's
// composer, whose mention list opens over the sheet, inside the view. It writes nothing.
import type { Locator, Page } from '@playwright/test';

import { expect, logIn, test } from './support';

const box = async (locator: Locator) => (await locator.boundingBox())!;

/** Where the popup around `list` shows: whether it is in the top layer, above every layer of the page, and its box. */
const popupOf = (list: Locator) =>
    list.evaluate((element) => {
        const popup = element.closest('[popover]')!;
        const { x, y, width, height } = popup.getBoundingClientRect();
        return { open: popup.matches(':popover-open'), x, y, width, height };
    });

function within(page: Page, { x, y, width, height }: { x: number; y: number; width: number; height: number }) {
    const view = page.viewportSize()!;
    return x >= 0 && y >= 0 && x + width <= view.width && y + height <= view.height;
}

test("the rich editor's mentions, link form, focus ring and sticky toolbar", async ({ page }) => {
    await logIn(page);
    await page.goto('/admin/forge/posts/create');
    const editor = page.getByRole('textbox', { name: 'Content' });
    const toolbar = page.getByRole('toolbar', { name: 'Formatting of Content' });

    await editor.click();
    expect(
        // Once the ring's transition ends.
        await editor.evaluate(async (element) => {
            const frame = element.closest('[class*="focus-within:ring-3"]')!;
            await Promise.all(frame.getAnimations().map((animation) => animation.finished));
            return getComputedStyle(frame).boxShadow;
        }),
        "the editor's frame draws the registry's 3 px focus ring (UX-029)",
    ).toMatch(/0px 0px 0px 3px/);

    await page.keyboard.type('Thanks @Minh');
    const suggestions = page.getByRole('listbox', { name: 'Suggestions' });
    const minh = suggestions.getByRole('option', { name: /Minh Nguyen/ });
    await expect(minh, "the server's search offers the staff").toBeVisible();
    const menuBox = await popupOf(suggestions);
    expect(menuBox.open, 'the suggestions open in the top layer').toBe(true);
    const editorBox = await box(editor);
    expect(menuBox.y, 'at the caret, below the line typed').toBeGreaterThan(editorBox.y);
    await expect(page.getByRole('status').filter({ hasText: /result/ }), 'the count is announced').toBeAttached();
    await page.keyboard.press('Enter');
    await expect(editor.getByText('@Minh Nguyen'), 'Enter inserts the mention as one token').toBeVisible();
    await expect(suggestions).toHaveCount(0);

    await page.keyboard.type(' see the guide');
    await page.keyboard.down('Shift');
    for (let i = 0; i < 'guide'.length; i++) await page.keyboard.press('ArrowLeft');
    await page.keyboard.up('Shift');
    await toolbar.getByRole('button', { name: 'Link', exact: true }).click();
    const address = page.getByLabel('Link address');
    await expect(
        address,
        "the link form opens on its address, as Popover's form pattern has it (UX-034)",
    ).toBeFocused();
    await expect(address).toHaveAttribute('placeholder', 'https://example.com');
    await page.keyboard.press('Escape');

    // The editor is tall enough to scroll under the top bar and the section links.
    await editor.click();
    for (let i = 0; i < 30; i++) await page.keyboard.press('Enter');
    await page.mouse.wheel(0, 600);
    const contents = page.getByRole('navigation', { name: 'Contents' });
    if (await contents.isVisible()) {
        const [bar, links] = await Promise.all([box(toolbar), box(contents)]);
        const overlap = Math.min(bar.y + bar.height, links.y + links.height) - Math.max(bar.y, links.y);
        const sideBySide = bar.x >= links.x + links.width || links.x >= bar.x + bar.width;
        expect(sideBySide || overlap <= 0, 'the toolbar sticks below the section links (UX-019)').toBe(true);
    }
});

test("the discussion composer's mentions open over the sheet, inside the view", async ({ page }) => {
    await logIn(page, 'editor@example.com');
    await page.goto('/admin/forge/posts/58/edit');
    // Minh reads the panel in Vietnamese.
    await page.getByRole('button', { name: /^Thảo luận/ }).click();
    const sheet = page.getByRole('dialog', { name: 'Thảo luận' });
    const composer = sheet.getByRole('textbox', { name: 'Tin nhắn' });
    await composer.click();
    await composer.pressSequentially('@');
    const list = page.getByRole('listbox', { name: 'Nhắc tới ai đó' });
    await expect(list.getByRole('option').first()).toBeVisible();
    const popup = await popupOf(list);
    expect(popup.open, 'the list opens in the top layer, above the sheet').toBe(true);
    expect(within(page, popup), 'and inside the view').toBe(true);
    await page.keyboard.press('Escape');
    await expect(list, 'Escape dismisses the match').toHaveCount(0);
    await expect(sheet, 'and leaves the sheet open').toBeVisible();
    await page.keyboard.press('Control+Space');
    await expect(list, 'Control+Space opens it again').toBeVisible();
});
