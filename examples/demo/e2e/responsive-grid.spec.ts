// The responsive layout of the Post form: its `Grid::columns(Breakpoints { md: Some(2), .. })` lays `stage` and
// `tags` out side by side from the `md` breakpoint (48rem) up, and one under the other below it, while the form's own
// fields span all its columns. It writes nothing.
import type { Page } from '@playwright/test';

import { expect, logIn, test } from './support';

/**
 * The boxes of the grid items that hold the fields labelled `labels`, at the current width. A field of buttons, such
 * as the stage's, is named by its fieldset's legend rather than a label.
 */
function boxes(page: Page, ...labels: string[]) {
    return page.evaluate((labels) => {
        return labels.map((text) => {
            const label = [...document.querySelectorAll('form label, form legend')].find(
                (label) => label.textContent === text,
            );
            let item = label;
            while (item?.parentElement && getComputedStyle(item.parentElement).display !== 'grid') {
                item = item.parentElement;
            }
            if (!item?.parentElement) throw new Error(`No grid item holds the field ${text}`);
            const { left, top, width } = item.getBoundingClientRect();
            return { left, top, width };
        });
    }, labels);
}

test('the post form lays its grid out by the breakpoint', async ({ page }) => {
    await logIn(page);

    for (const width of [1280, 800]) {
        await page.setViewportSize({ width, height: 900 });
        await page.goto('/admin/posts/create');
        await page.getByLabel('Title', { exact: true }).waitFor();
        const [stage, tags, title] = await boxes(page, 'Stage', 'Tags', 'Title');
        expect(tags.top, `at ${width}px, stage and tags share a row`).toBe(stage.top);
        expect(tags.left, `at ${width}px, tags sit beside stage`).toBeGreaterThan(stage.left + stage.width - 1);
        expect(title.width, `at ${width}px, the form's own field spans the grid's width`).toBeGreaterThan(
            stage.width + tags.width,
        );
    }

    for (const width of [700, 375]) {
        await page.setViewportSize({ width, height: 900 });
        await page.goto('/admin/posts/create');
        await page.getByLabel('Title', { exact: true }).waitFor();
        const [stage, tags] = await boxes(page, 'Stage', 'Tags');
        expect(tags.top, `at ${width}px, below md, tags sit under stage`).toBeGreaterThan(stage.top);
        expect(tags, `at ${width}px, below md, tags and stage share one column`).toMatchObject({
            left: stage.left,
            width: stage.width,
        });
    }
});
