// Dependent options on the Post form: the subcategory select loads the children of the chosen category from the
// field-options endpoint, once per change, drops a choice that a new category doesn't offer, submits its choice, and
// shows it by its label on the edit page. The seed's News section has the subsections Releases and Industry, and
// Tutorials has Databases and Web. It creates a draft named for the run.
import type { Page } from '@playwright/test';

import { expect, staff, test, toast } from './support';

test.use({ storageState: staff('admin') });

const OPTIONS = '/admin/forge/posts/fields/subcategory_id/options';

const subcategory = (page: Page) => page.getByRole('combobox', { name: 'Subcategory', exact: true });

/** Chooses the post's category from the relationship select. */
async function chooseCategory(page: Page, name: string) {
    await page.getByRole('combobox', { name: 'Category', exact: true }).click();
    await page.getByRole('option', { name, exact: true }).click();
}

test('the subcategory offers the children of the category', async ({ page, run }) => {
    // The parents that the subcategory's options were loaded for, in order.
    const loads: (string | null)[] = [];
    let answered = 0;
    page.on('request', (request) => {
        const url = new URL(request.url());
        if (url.pathname === OPTIONS) loads.push(url.searchParams.get('parent'));
    });
    page.on('response', (response) => {
        if (new URL(response.url()).pathname === OPTIONS) answered += 1;
    });

    /** Waits until the options have loaded `count` times in all, and checks that no other load follows. */
    async function loaded(count: number) {
        await expect.poll(() => answered).toBeGreaterThanOrEqual(count);
        await page.clock.runFor(400);
        expect(loads, 'the options load once per change').toHaveLength(count);
    }


    // The page's clock, which the checks that nothing more loads run on past the options' debounce.
    await page.clock.install();
    await page.goto('/admin/forge/posts/create');
    await page.getByLabel('Title', { exact: true }).fill(`Filed post ${run}`);
    await page.clock.runFor(400);
    expect(loads, 'a subcategory without a category loads no options').toEqual([]);

    await chooseCategory(page, 'News');
    await loaded(1);
    await subcategory(page).click();
    await page.getByRole('option', { name: 'Releases', exact: true }).click();
    await expect(subcategory(page), 'the subcategory offers the children of News').toContainText('Releases');

    // Tutorials has other subsections, so the one chosen under News no longer stands.
    await chooseCategory(page, 'Tutorials');
    await loaded(2);
    await expect(subcategory(page), 'a new category drops a choice it does not offer').not.toContainText('Releases');
    await subcategory(page).click();
    await expect(page.getByRole('option'), 'the subcategory offers the children of Tutorials').toHaveText(['Databases', 'Web']);
    await page.keyboard.press('Escape');

    await chooseCategory(page, 'News');
    await loaded(3);
    await subcategory(page).click();
    await page.getByRole('option', { name: 'Industry', exact: true }).click();
    const request = page.waitForRequest(
        (request) => request.method() === 'POST' && new URL(request.url()).pathname === '/admin/forge/posts',
    );
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    const body = JSON.parse((await request).postData() ?? '{}');
    expect(body.category_id, 'the form submits the category').toBe(loads[2]);
    expect(typeof body.subcategory_id, 'and its subcategory').toBe('string');
    await toast(page, 'Post created').waitFor();
    await page.waitForURL(/\/admin\/forge\/posts\/\d+\/edit(\?|$)/);

    await expect(subcategory(page), 'the edit page shows the subcategory by its label').toContainText('Industry');
    expect(loads, 'the edit page loads the options of its category at once').toEqual([...loads.slice(0, 3), loads[2]]);
});
