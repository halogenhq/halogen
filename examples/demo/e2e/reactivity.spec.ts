// Field conditions on the Post form: `published_at` shows only while `published` is on, toggling it sends no
// request, a hidden field submits nothing, the form store submits JSON values, and a server error keeps the user's
// input and is linked to its field. It creates a draft and a published post, named for the run.
import type { Page } from '@playwright/test';

import { expect, logIn, test } from './support';

// The form's only switch: the Toggle for `published`, in the Publishing section.
const published = (page: Page) => page.locator('form').getByRole('switch');
const publishedAt = (page: Page) => page.getByLabel('Published at', { exact: true });

/** Opens the create page, whose author starts as the writer, and fills in the title. */
async function startPost(page: Page, title: string) {
    await page.goto('/admin/posts/create');
    await page.getByLabel('Title', { exact: true }).waitFor();
    await expect(
        page.getByRole('combobox', { name: 'Author' }),
        'a new post starts with its writer as the author',
    ).toHaveValue('Linh Tran');
    await page.getByLabel('Title', { exact: true }).fill(title);
}

/** Submits the form and returns the JSON it sent. */
async function send(page: Page) {
    const request = page.waitForRequest(
        (request) => request.method() === 'POST' && new URL(request.url()).pathname === '/admin/posts',
    );
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    return JSON.parse((await request).postData() ?? '{}');
}

/** Creates the post and returns the JSON the form submitted. */
async function submit(page: Page) {
    const body = await send(page);
    await page.getByText('Created.').waitFor();
    return body;
}

test('the post form shows, hides and submits its fields by their conditions', async ({ page, run }) => {
    // The requests to the server, apart from the icon chunks that the sidebar still loads.
    let requests: string[] | null = null;
    page.on(
        'request',
        (request) =>
            ['fetch', 'xhr'].includes(request.resourceType()) && requests?.push(`${request.method()} ${request.url()}`),
    );
    await logIn(page);

    // Toggling shows and hides the field in the browser alone.
    await startPost(page, `Reactive draft ${run}`);
    await expect(publishedAt(page), 'published_at is hidden while published is off').toBeHidden();
    requests = [];
    await published(page).click();
    await expect(publishedAt(page), 'switching published on shows published_at').toBeVisible();
    await published(page).click();
    await expect(publishedAt(page), 'switching published off hides it again').toBeHidden();
    await published(page).click();
    await publishedAt(page).waitFor({ state: 'visible' });
    await page.waitForTimeout(300);
    expect(requests, 'toggling sends no request').toEqual([]);
    requests = null;

    // A field hidden after it was filled submits nothing.
    await publishedAt(page).fill('2026-12-02T10:30');
    await published(page).click();
    await publishedAt(page).waitFor({ state: 'hidden' });
    const draft = await submit(page);
    expect(draft.published, 'a hidden published_at submits nothing').toBe(false);
    expect(draft, 'a hidden published_at submits nothing').not.toHaveProperty('published_at');
    expect(draft, "the store submits each field's JSON value").toMatchObject({
        stage: 'draft',
        tags: expect.any(Array),
        featured: false,
        visibility: 'public',
        comments_enabled: true,
        reading_time: null,
    });
    expect(draft, 'the store submits no read-only field').not.toHaveProperty('created_at');
    expect(draft, 'the store submits no read-only field').not.toHaveProperty('word_count');

    // A server error keeps what the user entered, and is linked to its field.
    await startPost(page, '');
    await page.getByLabel('Reading time', { exact: true }).fill('5');
    await page.getByLabel('Title', { exact: true }).evaluate((input) => input.removeAttribute('required'));
    const rejected = await send(page);
    expect(rejected.reading_time, 'a number input submits a JSON number').toBe(5);
    await page.locator('#title-error').waitFor();
    await expect(page.getByLabel('Title', { exact: true }), "the title's error describes it").toHaveAttribute(
        'aria-describedby',
        'title-error',
    );
    await expect(
        page.getByLabel('Reading time', { exact: true }),
        'the form keeps its values after a server error',
    ).toHaveValue('5');

    // A shown field submits its value.
    await startPost(page, `Reactive post ${run}`);
    await published(page).click();
    await publishedAt(page).fill('2026-12-02T10:30');
    const live = await submit(page);
    expect(live.published, 'a shown published_at submits its value').toBe(true);
    expect(live.published_at, 'a shown published_at submits its instant').toMatch(/Z$/);
});
