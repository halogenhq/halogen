// The magazine's sections, in the order of the website's menu and under their parents, which the admin arranges from
// the categories list: an arrow closes what is under a section, Reorder records turns each row's leading cell into a
// handle, sets the row's link aside and puts the moves in its menu, and a section moves within its parent, to another
// level and past what it may hold, from the keyboard or by clicks alone. The order holds after a reload. Each scenario
// puts the sections back before it ends.
import type { Page } from '@playwright/test';
import { audit, expect, records, staff, test } from './support';

test.use({ storageState: staff('admin') });

const tree = (page: Page) => page.getByRole('treegrid', { name: 'Categories', exact: true });

const handle = (page: Page, name: string) => page.getByRole('button', { name: `Reorder ${name}`, exact: true });

/** The sections in the order that the list shows them, each with its level. */
const sections = (page: Page) =>
    records(tree(page)).evaluateAll((rows) =>
        rows.map((row) => {
            const name = row.querySelector<HTMLElement>('[data-halogen-table-cell="name"]')!.innerText.trim();
            return `${row.getAttribute('aria-level')} ${name}`;
        }),
    );

async function open(page: Page) {
    await page.goto('/admin/forge/categories');
    // The list sorts and searches in the browser once its chunk loads, which draws the table anew.
    await page.waitForLoadState('networkidle');
    await records(tree(page)).first().waitFor();
}

/** Runs `act`, which moves a section, and waits for the page that the server answers a move that it took with. */
async function moved(page: Page, act: () => Promise<void>) {
    // A refusal goes back to the list too, with an error or a toast.
    const answered = page.waitForResponse(
        (response) => response.request().redirectedFrom()?.url().endsWith('/categories/reorderings') ?? false,
    );
    await act();
    const { props, flash } = await (await answered).json();
    expect({ errors: props.errors, toasts: flash?.toasts ?? [] }, 'the server takes the move').toEqual({
        errors: {},
        toasts: [],
    });
}

const move = (page: Page, name: string, ...keys: string[]) =>
    moved(page, async () => {
        await handle(page, name).focus();
        for (const key of ['Space', ...keys, 'Space']) await page.keyboard.press(key);
    });

const menu = (page: Page, name: string) =>
    tree(page).getByRole('button', { name: `Open actions for ${name}`, exact: true });

const choose = (page: Page, name: string, item: string) =>
    moved(page, async () => {
        await menu(page, name).click();
        await page.getByRole('menuitem', { name: item, exact: true }).click();
    });

test("the sections' order moves by keyboard and holds after a reload", async ({ page }) => {
    await open(page);
    const seeded = await sections(page);
    const [first, second] = seeded.filter((section) => section.startsWith('2 '));
    const swapped = seeded.map((section) => (section === first ? second : section === second ? first : section));

    await page.getByRole('button', { name: 'Reorder records' }).click();
    await expect(page.getByRole('button', { name: 'Finish reordering' })).toBeVisible();
    await menu(page, second.slice(2)).click();
    await expect(page.getByRole('menuitem', { name: 'Edit', exact: true }), 'the actions step aside').toHaveCount(0);
    await page.keyboard.press('Escape');

    await move(page, second.slice(2), 'ArrowUp');
    await expect.poll(() => sections(page)).toEqual(swapped);
    await page.getByRole('button', { name: 'Finish reordering' }).click();
    await expect(handle(page, first.slice(2))).toHaveCount(0);
    await expect(tree(page).getByRole('button', { name: 'Open actions' }).first()).toBeVisible();

    await open(page);
    await expect.poll(() => sections(page), 'the order holds after a reload').toEqual(swapped);

    await page.getByRole('button', { name: 'Reorder records' }).click();
    await move(page, first.slice(2), 'ArrowUp');
    await expect.poll(() => sections(page)).toEqual(seeded);
});

test('a section moves to another level, and Escape puts it back', async ({ page }) => {
    await open(page);
    const seeded = await sections(page);
    // The last section under a parent moves up a level without passing another.
    const index = seeded.findIndex((section, at) => section.startsWith('2 ') && !seeded[at + 1]?.startsWith('2 '));
    const name = seeded[index].slice(2);
    const raised = seeded.with(index, `1 ${name}`);

    await page.getByRole('button', { name: 'Reorder records' }).click();
    await handle(page, name).focus();
    for (const key of ['Space', 'ArrowLeft', 'Escape']) await page.keyboard.press(key);
    await expect.poll(() => sections(page), 'Escape puts it back').toEqual(seeded);

    await move(page, name, 'ArrowLeft');
    await expect.poll(() => sections(page)).toEqual(raised);
    await open(page);
    await expect.poll(() => sections(page), 'its parent holds after a reload').toEqual(raised);

    await page.getByRole('button', { name: 'Reorder records' }).click();
    await move(page, name, 'ArrowRight');
    await expect.poll(() => sections(page)).toEqual(seeded);
});

test("a section moves by its row's menu alone, among its neighbours and out of its parent", async ({ page }) => {
    await open(page);
    const seeded = await sections(page);
    // The last section under a parent, which stays the last there after a move up and down again.
    const index = seeded.findIndex((section, at) => section.startsWith('2 ') && !seeded[at + 1]?.startsWith('2 '));
    const name = seeded[index].slice(2);
    const parent = seeded
        .slice(0, index)
        .findLast((section) => section.startsWith('1 '))!
        .slice(2);
    const raised = seeded.with(index, `1 ${name}`);

    await page.getByRole('button', { name: 'Reorder records' }).click();
    await menu(page, name).click();
    await expect(page.getByRole('menuitem', { name: 'Move down', exact: true }), 'it is the last').toBeDisabled();
    await audit(page, 'the menu of a row that moves');
    await page.keyboard.press('Escape');

    await choose(page, name, 'Move up');
    await expect.poll(() => sections(page)).toEqual(seeded.with(index, seeded[index - 1]).with(index - 1, `2 ${name}`));
    await expect(page.getByRole('alert').filter({ hasText: `Dropped ${name}` })).toBeAttached();
    await expect(menu(page, name), "the focus returns to the row's menu").toBeFocused();
    await choose(page, name, 'Move down');
    await expect.poll(() => sections(page)).toEqual(seeded);
    await expect(menu(page, name), 'and again after a move down').toBeFocused();

    await choose(page, name, `Move out of ${parent}`);
    await expect.poll(() => sections(page)).toEqual(raised);
    await choose(page, name, `Move under ${parent}`);
    await expect.poll(() => sections(page)).toEqual(seeded);
});

test('a section closes over what is under it, and a search lists what it finds flat', async ({ page }) => {
    await open(page);
    const seeded = await sections(page);
    const index = seeded.findIndex((_, at) => seeded[at + 1]?.startsWith('2 '));
    const name = seeded[index].slice(2);
    const rest = seeded.slice(index + 1);
    const closed = [...seeded.slice(0, index + 1), ...rest.slice(rest.findIndex((section) => section.startsWith('1 ')))];

    await page.getByRole('button', { name: `Hide what is under ${name}`, exact: true }).click();
    await expect.poll(() => sections(page)).toEqual(closed);
    await records(tree(page)).nth(index).focus();
    await page.keyboard.press('ArrowRight');
    await expect.poll(() => sections(page), 'the right arrow opens it').toEqual(seeded);

    await page.getByRole('textbox', { name: 'Search' }).fill(rest[0].slice(2));
    await expect(page.getByRole('table', { name: 'Categories', exact: true })).toBeVisible();
    await expect(tree(page)).toHaveCount(0);
    await expect(page.getByRole('button', { name: 'Reorder records' })).toBeDisabled();
});
