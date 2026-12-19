// The publisher's two titles in the staff's panel: the section editor, who serves The Forge and The Anvil, switches
// from one to the other in the publication menu at the top of the sidebar and stays on the posts list, which then
// lists The Anvil's posts alone; an admin launches a new title from the same menu, which the panel takes them to;
// and axe finds no violation in the open menu. The new title's name is unique to the run.
import type { Page } from '@playwright/test';

import { columnName } from './backend';
import { audit, columnIndex, expect, records, signIn, test } from './support';

/** The trigger of the publication menu, which names the current title. */
const publicationMenu = (page: Page, title: string) =>
    page.getByRole('button', { name: new RegExp(title) }).first();

// The list holds the table of values of its header widget's chart too, so the posts' table is found by its name, which
// the editor reads in Vietnamese.
async function postTitles(page: Page) {
    const table = page.getByRole('table', { name: 'Bài viết', exact: true });
    const rows = records(table);
    await rows.first().waitFor();
    const column = await columnIndex(table, columnName('vi', 'title'));
    const cells = await Promise.all((await rows.all()).map((row) => row.getByRole('cell').nth(column).innerText()));
    return cells.map((text) => text.split('\n')[0].trim());
}

test('the section editor switches from The Forge to The Anvil and stays on the posts list', async ({ page }) => {
    await signIn(page, 'editor');
    await page.goto('/admin/forge/posts');
    const forgePosts = await postTitles(page);
    expect(forgePosts.length, 'The Forge has posts').toBeGreaterThan(0);

    await publicationMenu(page, 'The Forge').click();
    // The editor reads the panel in Vietnamese.
    const others = page.getByRole('list', { name: 'Chuyển sang' });
    await others.getByRole('link', { name: /The Anvil/ }).click();

    await page.waitForURL('/admin/anvil/posts');
    await expect(publicationMenu(page, 'The Anvil')).toBeVisible();
    const anvilPosts = await postTitles(page);
    expect(anvilPosts.length, 'The Anvil has posts of its own').toBeGreaterThan(0);
    expect(anvilPosts.filter((title) => forgePosts.includes(title)), 'none of them is The Forge’s').toEqual([]);
});

test('a title launched from the publication menu becomes the current one', async ({ page, run }) => {
    const name = `Rust Weekly ${run}`;
    const slug = `rust-weekly-${run}`;
    await signIn(page, 'admin');
    await page.goto('/admin/forge/posts');

    await publicationMenu(page, 'The Forge').click();
    await page.getByRole('link', { name: 'Register publication' }).click();
    await page.waitForURL('/admin/new');
    await page.getByLabel('Name', { exact: true }).fill(name);
    await page.getByLabel('Slug', { exact: true }).fill(slug);
    await page.getByRole('button', { name: 'Register publication' }).click();

    await page.waitForURL(`/admin/${slug}`);
    await expect(publicationMenu(page, name)).toBeVisible();
});

test('the open publication menu passes axe', async ({ page }) => {
    await signIn(page, 'editor');
    await page.goto('/admin/forge/posts');
    await publicationMenu(page, 'The Forge').click();
    await page.getByRole('list', { name: 'Chuyển sang' }).getByRole('link', { name: /The Anvil/ }).waitFor();
    await audit(page, 'the publication menu');
});
