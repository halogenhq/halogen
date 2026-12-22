// Layout by the room a region has, not the window's (P64): a form's `Grid::new()` lays its fields side by side once its
// own box is 28 rem (448 px) wide, so the Post form's stage and tags share a row on a wide window and stack on a phone
// or beside a docked sidebar that leaves the form narrow; a meetup speaker's `columns(2)` puts name and topic side by
// side on the meetup's page and one under the other in the Add speakers slide-over, which is 448 px wide, with no code
// of its own; and the speakers' table on a phone keeps each word of a cell whole, scrolling sideways when it must. It
// writes nothing.
import type { Locator, Page } from '@playwright/test';

import { expect, records, runFoldedAction, signIn, test } from './support';

/** The width at which a region's two columns start, Tailwind's `@md` container size. */
const TWO_COLUMNS = 448;

/**
 * The boxes of the grid items in `root` that hold the fields labelled `labels`, and of the grid that holds the first.
 * A field of buttons, such as the stage's, is named by its fieldset's legend rather than a label.
 */
function boxes(root: Locator, ...labels: string[]) {
    return root.evaluate((root, labels) => {
        const items = labels.map((text) => {
            const label = [...root.querySelectorAll('label, legend')].find((label) => label.textContent === text);
            let item = label;
            while (item?.parentElement && getComputedStyle(item.parentElement).display !== 'grid') {
                item = item.parentElement;
            }
            if (!item?.parentElement) throw new Error(`No grid item holds the field ${text}`);
            return item;
        });
        const box = (element: Element) => {
            const { left, top, width } = element.getBoundingClientRect();
            return { left, top, width };
        };
        return { grid: box(items[0].parentElement!), items: items.map(box) };
    }, labels);
}

/** Whether the fields labelled `first` and `second` in `root` share a row, and how wide their grid is. */
async function sideBySide(root: Locator, first: string, second: string) {
    const {
        grid,
        items: [a, b],
    } = await boxes(root, first, second);
    if (b.top === a.top) {
        expect(b.left, `${second} sits after ${first}`).toBeGreaterThan(a.left + a.width - 1);
        return { together: true, width: grid.width };
    }
    expect(b, `${second} sits under ${first}, as wide`).toMatchObject({ left: a.left, width: a.width });
    expect(b.top).toBeGreaterThan(a.top);
    return { together: false, width: grid.width };
}

const form = (page: Page) => page.getByRole('main');

test("the post form's grid follows its own width at every window width", async ({ browser }) => {
    for (const { width, touch } of [
        { width: 390, touch: true },
        { width: 768, touch: true },
        { width: 1024, touch: false },
        { width: 1280, touch: false },
        { width: 1920, touch: false },
    ]) {
        const context = await browser.newContext({ viewport: { width, height: 900 }, isMobile: touch, hasTouch: touch });
        const page = await context.newPage();
        await signIn(page, 'admin');
        await page.goto('/admin/forge/posts/create');
        await page.getByLabel('Title', { exact: true }).waitFor();
        const { together, width: grid } = await sideBySide(form(page), 'Stage', 'Tags');
        expect(together, `at ${width}px the grid is ${grid}px wide`).toBe(grid >= TWO_COLUMNS);
        if (width === 390) expect(together, 'a phone stacks them').toBe(false);
        if (width === 1920) expect(together, 'a wide window sets them side by side').toBe(true);
        await context.close();
    }
});

test("a speaker's two columns on the meetup's page are one in the 448 px slide-over", async ({ page }) => {
    await page.setViewportSize({ width: 1440, height: 900 });
    await signIn(page, 'admin');
    await page.goto('/admin/forge/meetups/1/edit');
    const speakers = form(page).getByRole('group', { name: 'Speakers' }).first();
    const onPage = await sideBySide(speakers, 'Name', 'Topic');
    expect(onPage.together, `on the page, the speaker's grid is ${onPage.width}px wide`).toBe(true);

    await page.goto('/admin/forge/meetups');
    await runFoldedAction(records(page.getByRole('table', { name: 'Meetups', exact: true })).first(), 'Add speakers');
    const slideOver = page.getByRole('dialog', { name: 'Add speakers' });
    // Measured once it slides in: mid-slide, its translate's fractions leave its box 447.9999 px wide.
    await slideOver.evaluate((element) => Promise.all(element.getAnimations().map((animation) => animation.finished)));
    expect((await slideOver.boundingBox())!.width, 'the slide-over is 448 px wide').toBe(TWO_COLUMNS);
    await slideOver.getByRole('button', { name: 'Add speaker', exact: true }).click();
    const inModal = await sideBySide(slideOver, 'Name', 'Topic');
    expect(inModal.together, `in the slide-over, the speaker's grid is ${inModal.width}px wide`).toBe(false);
});

test("a meetup's speakers' table keeps each word of its cells whole on a phone", async ({ browser }) => {
    const context = await browser.newContext({ viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true });
    const page = await context.newPage();
    await signIn(page, 'admin');
    await page.goto('/admin/forge/meetups/6');
    const table = page.getByRole('table').filter({ hasText: 'Components in practice' });
    await table.waitFor();
    // Each cell's room against the widest of its words, as one line in the cell's own font.
    const cells = await table.getByRole('cell').evaluateAll((cells) =>
        cells.map((cell) => {
            const style = getComputedStyle(cell);
            const room = cell.clientWidth - parseFloat(style.paddingInlineStart) - parseFloat(style.paddingInlineEnd);
            const text = cell.querySelector('p');
            const probe = document.createElement('span');
            probe.style.cssText = `position: absolute; white-space: nowrap; font: ${getComputedStyle(text ?? cell).font}`;
            document.body.append(probe);
            const words = (text?.textContent ?? '').split(/\s+/).filter(Boolean);
            const widest = Math.max(0, ...words.map((word) => ((probe.textContent = word), probe.offsetWidth)));
            probe.remove();
            return { text: cell.textContent, room, widest };
        }),
    );
    for (const { text, room, widest } of cells) {
        expect(room, `the cell "${text}" holds its widest word`).toBeGreaterThanOrEqual(widest);
    }
    await context.close();
});
