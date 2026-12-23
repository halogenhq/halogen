// The panel's pages that the server renders, on the Forge that runs with `INERTIA_SSR`: the posts list comes with its
// rows and a post's form with its values, before the bundle runs, and neither takes input until the browser has taken
// it over. Every kind of page is taken over with no error, which React reports when the browser draws anything but what
// the server did: in English, in Vietnamese, and on a phone in the dark. It changes nothing.
import type { Page } from '@playwright/test';

import { cards, expect, hold, navigation, records, SELECT_RECORD, staff, test } from './support';

const PAGES = {
    'the dashboard': '/admin/forge',
    'a list': '/admin/forge/posts',
    'a create form': '/admin/forge/posts/create',
    'an edit form': '/admin/forge/posts/1/edit',
    "a record's page": '/admin/forge/posts/1',
    "a record's relation": '/admin/forge/posts/1/comments',
    'a schema page': '/admin/forge/website/settings',
};

const posts = (page: Page) => page.getByRole('table', { name: 'Posts', exact: true });
const heldBundle = (page: Page, renderer: string) => hold(page, new RegExp(`/vendor/halogen-${renderer}/app\\.js`));

async function opensRendered(page: Page, url: string) {
    const response = await page.goto(url);
    expect(await response!.text(), `the document of ${url} holds the page`).toContain('data-server-rendered="true"');
    await page.waitForLoadState('networkidle');
}

test.describe('for the admin', () => {
    test.use({ storageState: staff('admin') });

    test('a list comes with its rows, and works once the bundle has run', async ({ page, renderer, ssrURL }) => {
        const release = await heldBundle(page, renderer);
        await page.goto(`${ssrURL}/admin/forge/posts`, { waitUntil: 'commit' });
        const row = records(posts(page)).first();
        await expect(row, 'the rows show while the bundle is on its way').toBeVisible();
        await expect(page.locator('[data-halogen-shell="app"]'), 'with no shell to paint').toHaveCount(0);
        await expect(
            navigation(page).getByRole('link', { name: 'Categories', exact: true }),
            'the navigation links work from the start',
        ).toHaveAttribute('href', /\/admin\/forge\/categories$/);

        release();
        await row.getByRole('checkbox', { name: SELECT_RECORD }).click();
        await expect(page.getByRole('region', { name: 'Selected posts' }), 'a row is selected').toBeVisible();
    });

    test('a form comes with its values, and takes input once the bundle has run', async ({
        page,
        renderer,
        ssrURL,
    }) => {
        const release = await heldBundle(page, renderer);
        await page.goto(`${ssrURL}/admin/forge/posts/1/edit`, { waitUntil: 'commit' });
        const title = page.getByLabel('Title', { exact: true });
        await expect(title, "the post's title shows while the bundle is on its way").not.toHaveValue('');
        const was = await title.inputValue();
        await expect(title.fill('Typed too early', { timeout: 1_000 }), 'which takes no input yet').rejects.toThrow();

        release();
        const status = page.getByRole('status').filter({ hasText: 'Unsaved changes' });
        await title.fill(`${was}, rewritten`);
        await expect(status, 'the form follows what is typed').toBeVisible();
        // Before the post saves on its own, five seconds later.
        await title.fill(was);
        await expect(status, 'from what the server rendered').toBeHidden();
        await page.getByRole('combobox', { name: 'Category', exact: true }).click();
        await expect(page.getByRole('listbox'), 'a control that loads by itself opens').toBeVisible();
    });

    for (const [name, path] of Object.entries(PAGES)) {
        test(`the browser takes ${name} over as the server rendered it`, async ({ page, ssrURL }) => {
            await opensRendered(page, ssrURL + path);
        });
    }

    test.describe('on a phone in the dark', () => {
        test.use({ viewport: { width: 390, height: 844 }, colorScheme: 'dark' });

        test('the list turns into cards once the browser has taken it over', async ({ page, ssrURL }) => {
            await opensRendered(page, `${ssrURL}/admin/forge/posts`);
            await expect(cards(page, 'Posts').first()).toBeVisible();
        });
    });
});

test.describe('for the editor, who works in Vietnamese', () => {
    test.use({ storageState: staff('editor'), locale: 'vi-VN' });

    for (const path of [PAGES['a list'], PAGES['an edit form']]) {
        test(`the browser takes ${path} over with its words and dates`, async ({ page, ssrURL }) => {
            await opensRendered(page, ssrURL + path);
            await expect(page.getByRole('document')).toHaveAttribute('lang', 'vi');
        });
    }
});
