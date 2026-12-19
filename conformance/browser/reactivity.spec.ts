// The forms' reactivity. In the browser, the Post form's field conditions: `published_at` shows only while
// `published` is on, toggling it sends no request, a hidden field submits nothing, the form store submits JSON values,
// and a server error keeps the user's input and is linked to its field. On the server, the Meetup form's venue, whose
// `after_state_updated` fills the capacity with the room's in one form-state request that saves nothing. It creates a
// draft and a published post, named for the run, and no meetup.
import type { Page } from '@playwright/test';

import { expect, signIn, test, toast } from './support';

// The form's only switch: the Toggle for `published`, in the Publishing section.
const published = (page: Page) => page.getByRole('main').getByRole('switch');
const publishedAt = (page: Page) => page.getByLabel('Published at', { exact: true });

/**
 * Types a date into `published_at`'s date input, which commits it, at midnight until a time is picked, as the focus
 * leaves it. Enter would also submit the form.
 */
async function pickPublishedAt(page: Page, date: string) {
    await publishedAt(page).fill(date);
    await publishedAt(page).blur();
}

/** Opens the create page, which leaves the author to the server, and fills in the title. */
async function startPost(page: Page, title: string) {
    await page.goto('/admin/forge/posts/create');
    await page.getByLabel('Title', { exact: true }).waitFor();
    await expect(page.getByRole('combobox', { name: 'Author' }), 'the server fills in the author').toHaveCount(0);
    await page.getByLabel('Title', { exact: true }).fill(title);
}

/** Submits the form and returns the JSON it sent. */
async function send(page: Page) {
    const request = page.waitForRequest(
        (request) => request.method() === 'POST' && new URL(request.url()).pathname === '/admin/forge/posts',
    );
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    return JSON.parse((await request).postData() ?? '{}');
}

/** Creates the post and returns the JSON the form submitted. */
async function submit(page: Page) {
    const body = await send(page);
    await toast(page, 'Post created').waitFor();
    return body;
}

test('the post form shows, hides and submits its fields by their conditions', async ({ page, run }) => {
    // The requests to the server, apart from the authorizations of the channels that the page's realtime connection
    // subscribes to once it opens, after the page has loaded.
    let requests: string[] | null = null;
    page.on(
        'request',
        (request) =>
            ['fetch', 'xhr'].includes(request.resourceType()) &&
            !request.url().endsWith('/admin/forge/broadcasting/auth') &&
            requests?.push(`${request.method()} ${request.url()}`),
    );
    await signIn(page, 'admin');
    // The page's clock, which the check that toggling sends nothing runs on.
    await page.clock.install();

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
    await page.clock.runFor(300);
    expect(requests, 'toggling sends no request').toEqual([]);
    requests = null;

    // A field hidden after it was filled submits nothing.
    await pickPublishedAt(page, '2026-12-02');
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
    await expect(page.getByLabel('Title', { exact: true })).toHaveAttribute('aria-invalid', 'true');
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
    await pickPublishedAt(page, '2026-12-02');
    const live = await submit(page);
    expect(live.published, 'a shown published_at submits its value').toBe(true);
    expect(live.published_at, 'a shown published_at submits its instant').toMatch(/Z$/);
});

test("choosing a meetup's venue fills its capacity from the server, and saves nothing", async ({ page }) => {
    // The live field's requests, and every write to the meetups.
    const states: unknown[] = [];
    const writes: string[] = [];
    page.on('request', (request) => {
        const path = new URL(request.url()).pathname;
        if (path === '/admin/forge/meetups/form-state') states.push(request.postDataJSON());
        else if (path.startsWith('/admin/forge/meetups') && request.method() !== 'GET') writes.push(path);
    });
    // The moderator reads the panel in Vietnamese.
    await signIn(page, 'moderator');
    // The page's clock, which the checks that no more requests follow run on.
    await page.clock.install();

    await page.goto('/admin/forge/meetups/create');
    const capacity = page.getByLabel('Sức chứa', { exact: true });
    await capacity.waitFor();
    await expect(capacity, 'a new meetup has no capacity').toHaveValue('');
    await expect(page.getByLabel('Ghế giữ trước', { exact: true }), 'nor reserved seats').toBeHidden();

    await page.getByRole('combobox', { name: 'Địa điểm', exact: true }).click();
    await page.getByRole('option', { name: 'Saigon Assembly Hall (Ho Chi Minh City)', exact: true }).click();
    await expect(capacity, "choosing a venue fills the capacity with its room's").toHaveValue('150');
    await expect(
        page.getByLabel('Ghế giữ trước', { exact: true }),
        "the filled capacity meets the reserved seats' condition",
    ).toBeVisible();
    await page.clock.runFor(400);
    expect(states, 'one request sends the form state').toEqual([
        expect.objectContaining({
            action: 'create',
            field: 'venue_id',
            state: expect.objectContaining({ capacity: null }),
        }),
    ]);
    expect(writes, 'the live field saves nothing').toEqual([]);

    // The organiser can still lower the capacity for a smaller event.
    await capacity.fill('60');
    await page.clock.runFor(400);
    expect(states, 'the capacity, which has no hook, sends nothing').toHaveLength(1);
});
