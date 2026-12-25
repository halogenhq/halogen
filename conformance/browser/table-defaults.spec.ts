// The table defaults: "Create and add another" on the comment form, and Issues without it; the Comments queue's
// default sort and its arrow; the posts' rows that link to their edit page and prefetch it with the record's cache
// tags; a save that invalidates those tags; and a prefetch that runs no side effect, such as becoming the page a guest
// returns to after logging in. It creates two approved comments from readers named for the run, and saves a seeded
// post unchanged.
import type { Page, Request } from '@playwright/test';

import {
    cellsOf,
    CHALLENGE,
    columnIndex,
    enterRecoveryCode,
    expect,
    navigation,
    records,
    test,
    toast,
} from './support';

const isPrefetch = (request: Request) => request.headers().purpose === 'prefetch';
const editPath = /^\/admin\/forge\/posts\/\d+\/edit$/;
const sidebarLink = (page: Page, name: string) => navigation(page).getByRole('link', { name, exact: true });
const posts = (page: Page) => page.getByRole('table', { name: 'Posts', exact: true });
const comments = (page: Page) => records(page.getByRole('table', { name: 'Comments', exact: true }));
/** The link of the row of the post titled `title`, which its title cell holds and names. */
const rowLink = (page: Page, title: string) =>
    records(posts(page)).getByRole('link', { name: title, exact: true }).first();

// The first two posts' titles, without the excerpt under each, which tell their rows apart in the seed.
async function firstTitles(page: Page) {
    const column = await columnIndex(posts(page), 'Title');
    const rows = (await records(posts(page)).all()).slice(0, 2);
    return Promise.all(
        rows.map(async (row) => (await cellsOf(row).nth(column).innerText()).split('\n')[0].trim()),
    );
}

/** Waits for a prefetch of a post's edit page, or `null` when none starts within `timeout`. */
function prefetchOfAnEditPage(page: Page, timeout = 2000) {
    return page
        .waitForRequest((request) => isPrefetch(request) && editPath.test(new URL(request.url()).pathname), { timeout })
        .catch(() => null);
}

/**
 * Logs the admin in on the login page that the browser is on, with one of her recovery codes, without waiting for where
 * it leads.
 */
async function submitLogin(page: Page) {
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password', { exact: true }).fill('password');
    await page.getByRole('button', { name: 'Log in', exact: true }).click();
    await page.waitForURL(CHALLENGE);
    await enterRecoveryCode(page, 'admin');
}

/** Fills the comment form for the reader `name`, on a seeded post, approved so that it skips the queue. */
async function fillComment(page: Page, name: string) {
    await page.getByRole('combobox', { name: 'Post', exact: true }).fill('React 19 in practice');
    await page.getByRole('option', { name: 'React 19 in practice', exact: true }).click();
    await page.getByLabel('Author name', { exact: true }).fill(name);
    await page
        .getByLabel('Author email', { exact: true })
        .fill(`${name.toLowerCase().replaceAll(' ', '.')}@example.net`);
    await page.getByLabel('Body', { exact: true }).fill('Sent by email, and added by the moderators.');
    await page.getByRole('combobox', { name: 'Status', exact: true }).click();
    await page.getByRole('option', { name: 'Approved', exact: true }).click();
}

test('create another, default sorts and row prefetch', async ({ page, context, run, errors }) => {
    await page.goto('/admin/login');
    await submitLogin(page);
    await page.waitForURL('/admin/forge');

    // "Create and add another" returns to a blank create form, with the toast.
    await page.goto('/admin/forge/comments/create');
    await fillComment(page, `First reader ${run}`);
    await page.getByRole('button', { name: 'Create and add another' }).click();
    await toast(page, 'Comment created').waitFor();
    await page.waitForLoadState('networkidle');
    expect(new URL(page.url()).pathname, 'create another stays on the create page').toBe('/admin/forge/comments/create');
    await expect(
        page.getByLabel('Author name', { exact: true }),
        'create another starts the form over blank',
    ).toHaveValue('');
    await fillComment(page, `Second reader ${run}`);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    // Create still lands on the new record.
    await page.waitForURL(/\/admin\/forge\/comments\/\d+\/edit(\?|$)/);

    await page.goto('/admin/forge/issues/create');
    await page.getByLabel('Number', { exact: true }).waitFor();
    await expect(
        page.getByRole('button', { name: 'Create and add another' }),
        'Issues, numbered one at a time, offer no create another',
    ).toHaveCount(0);

    // The default sort shows its arrow, and sorts the newest first. The queue groups its comments by the day they
    // arrived, in the order of their time, so the sort shows once the queue is ungrouped, in a list wide enough for the
    // column.
    await page.setViewportSize({ width: 1440, height: 900 });
    await page.goto(`/admin/forge/comments?tab=approved&search=${run}&group=`);
    const received = page.getByRole('columnheader', { name: 'Received' });
    await expect(received, 'the default sort shows a descending arrow').toHaveAttribute('aria-sort', 'descending');
    await expect(comments(page).first(), 'the newest comment comes first').toContainText(`Second reader ${run}`);
    await received.getByRole('button').click();
    await page.waitForURL(/sort=created_at/);
    await expect(received).toHaveAttribute('aria-sort', 'ascending');
    await expect(comments(page).first(), 'toggling the default sort sorts the oldest first').toContainText(
        `First reader ${run}`,
    );

    await page.setViewportSize({ width: 1280, height: 720 });

    // Rows link to their edit page and prefetch it on mousedown, which a pointer sweeping across the rows never starts.
    await page.goto('/admin/forge/posts');
    await records(posts(page)).first().waitFor();
    const [first, second] = await firstTitles(page);
    const hovered = prefetchOfAnEditPage(page, 1000);
    await rowLink(page, first).hover();
    expect(await hovered, 'hovering a row prefetches nothing').toBeNull();
    const edits: string[] = [];
    page.on('request', (request) => {
        if (isPrefetch(request) && editPath.test(new URL(request.url()).pathname)) edits.push(request.url());
    });
    const firstPrefetch = prefetchOfAnEditPage(page);
    await rowLink(page, first).dispatchEvent('mousedown');
    const prefetched = await firstPrefetch;
    expect(prefetched, 'pressing a row prefetches its edit page').not.toBeNull();
    await prefetched!.response();
    const secondPrefetch = prefetchOfAnEditPage(page);
    await rowLink(page, second).dispatchEvent('mousedown');
    expect(await secondPrefetch, 'pressing another row prefetches its edit page').not.toBeNull();

    await rowLink(page, first).click();
    // Clicking a row opens its edit page.
    await page.waitForURL((url) => editPath.test(url.pathname));

    // A save invalidates every prefetched page of the resource, so the other row prefetches again.
    await page.getByRole('button', { name: 'Save changes' }).click();
    await toast(page, 'Post saved').waitFor();
    const opened = edits.filter((url) => url === prefetched!.url());
    expect(opened, 'opening the prefetched row reuses its page').toHaveLength(1);
    await sidebarLink(page, 'Posts').click();
    await page.waitForURL('/admin/forge/posts');
    const again = prefetchOfAnEditPage(page);
    await rowLink(page, second).dispatchEvent('mousedown');
    expect(await again, "after a save, a row's prefetched page is fetched again").not.toBeNull();

    // A prefetch from an expired session isn't the page the guest returns to after logging in.
    await page.goto('/admin/forge/posts');
    await records(posts(page)).first().waitFor();
    // The sidebar's badges and the header widget would otherwise answer after the cookies go, with the session's again.
    await page.waitForLoadState('networkidle');
    // The page's realtime connection may still ask for its channels, as a guest.
    errors.allow(/status of 401/);
    await context.clearCookies();
    const guestPrefetch = page.waitForResponse((response) => isPrefetch(response.request()));
    await rowLink(page, second).dispatchEvent('mousedown');
    await guestPrefetch;
    await page.goto('/admin/login');
    await submitLogin(page);
    // A guest's prefetch doesn't become the page they return to.
    await page.waitForURL('/admin/forge');
});
