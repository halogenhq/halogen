// E2E for the table defaults: "Create & create another" on the comment form, and Issues without it; the Comments
// queue's default sort and its arrow; the posts' rows that link to their edit page and prefetch it with the record's
// cache tags; a save that invalidates those tags; and a prefetch that runs no side effect, such as becoming the page
// a guest returns to after logging in.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/table-defaults.mjs
//
// See `support.mjs` for the browser. It creates two approved comments from readers named for the run, and saves a
// seeded post unchanged.
import { base, check, checkNoErrors, launch, run, watch } from './support.mjs';

const browser = await launch();
const context = await browser.newContext();
const errors = [];
const page = watch(await context.newPage(), errors);

const isPrefetch = (request) => request.headers().purpose === 'prefetch';
const editPath = /^\/admin\/posts\/\d+\/edit$/;
const sidebarLink = (name) => page.locator('[data-slot="sidebar"]').getByRole('link', { name, exact: true });
const posts = () => page.getByRole('table', { name: 'Posts', exact: true });
const comments = () => page.getByRole('table', { name: 'Comments', exact: true }).locator('tbody tr');
/** The first cell link of the row that leads to `href`, the one that takes the focus. */
const rowLink = (href) => posts().locator(`tbody a[href="${href}"]`).first();

/** Waits for a prefetch of a post's edit page, or `null` when none starts within `timeout`. */
function prefetchOfAnEditPage(timeout = 2000) {
    return page
        .waitForRequest((request) => isPrefetch(request) && editPath.test(new URL(request.url()).pathname), { timeout })
        .catch(() => null);
}

async function logIn() {
    await page.getByLabel('Email address').fill('test@example.com');
    await page.getByLabel('Password').fill('password');
    await page.getByRole('button', { name: 'Log in' }).click();
}

/** Fills the comment form for the reader `name`, on a seeded post, approved so that it skips the queue. */
async function fillComment(name) {
    await page.getByRole('combobox', { name: 'Post', exact: true }).fill('React 19 in practice');
    await page.getByRole('option', { name: 'React 19 in practice', exact: true }).click();
    await page.getByLabel('Author name', { exact: true }).fill(name);
    await page.getByLabel('Author email', { exact: true }).fill(`${name.toLowerCase().replaceAll(' ', '.')}@example.net`);
    await page.getByLabel('Body', { exact: true }).fill('Sent by email, and added by the moderators.');
    await page.getByRole('combobox', { name: 'Status', exact: true }).click();
    await page.getByRole('option', { name: 'Approved', exact: true }).click();
}

try {
    await page.goto(`${base}/admin/login`);
    await logIn();
    await page.waitForURL(`${base}/admin`);

    // "Create & create another" returns to a blank create form, with the toast.
    await page.goto(`${base}/admin/comments/create`);
    await fillComment(`First reader ${run}`);
    await page.getByRole('button', { name: 'Create & create another' }).click();
    await page.getByText('Created.').waitFor();
    await page.waitForLoadState('networkidle');
    check(new URL(page.url()).pathname === '/admin/comments/create', 'create another stays on the create page');
    check(
        (await page.getByLabel('Author name', { exact: true }).inputValue()) === '',
        'create another starts the form over blank',
    );
    await fillComment(`Second reader ${run}`);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/comments\/\d+\/edit$/);
    check(true, 'Create still lands on the new record');

    await page.goto(`${base}/admin/issues/create`);
    await page.getByLabel('Number', { exact: true }).waitFor();
    check(
        (await page.getByRole('button', { name: 'Create & create another' }).count()) === 0,
        'Issues, numbered one at a time, offer no create another',
    );

    // The default sort shows its arrow, and sorts the newest first.
    await page.goto(`${base}/admin/comments?tab=approved&search=${run}`);
    const received = page.locator('thead').getByRole('button', { name: 'Received' });
    await received.waitFor();
    check((await received.locator('svg.lucide-arrow-down').count()) === 1, 'the default sort shows a descending arrow');
    check((await comments().first().innerText()).includes(`Second reader ${run}`), 'the newest comment comes first');
    await received.click();
    await page.waitForURL(/sort=created_at/);
    await received.locator('svg.lucide-arrow-up').waitFor();
    check(
        (await comments().first().innerText()).includes(`First reader ${run}`),
        'toggling the default sort sorts the oldest first',
    );

    // Rows link to their edit page and prefetch it on hover.
    await page.goto(`${base}/admin/posts`);
    await posts().locator('tbody tr').first().waitFor();
    const [first, second] = await posts()
        .locator('tbody tr')
        .evaluateAll((rows) => rows.slice(0, 2).map((row) => row.querySelector('a')?.getAttribute('href')));
    const firstPrefetch = prefetchOfAnEditPage();
    await rowLink(first).hover();
    const prefetched = await firstPrefetch;
    check(prefetched !== null, 'hovering a row prefetches its edit page');
    await prefetched.response();
    const secondPrefetch = prefetchOfAnEditPage();
    await rowLink(second).hover();
    check((await secondPrefetch) !== null, 'hovering another row prefetches its edit page');

    await rowLink(first).click();
    await page.waitForURL((url) => editPath.test(url.pathname));
    check(true, 'clicking a row opens its edit page');

    // A save invalidates every prefetched page of the resource, so the other row prefetches again.
    await page.getByRole('button', { name: 'Save changes' }).click();
    await page.getByText('Saved.').waitFor();
    await sidebarLink('Posts').click();
    await page.waitForURL(`${base}/admin/posts`);
    const again = prefetchOfAnEditPage();
    await rowLink(second).hover();
    check((await again) !== null, "after a save, a row's prefetched page is fetched again");

    // A long page prefetches a row on mousedown only.
    await page.goto(`${base}/admin/posts?per_page=100`);
    await posts().locator('tbody tr').first().waitFor();
    const hovered = prefetchOfAnEditPage(1000);
    await rowLink(second).hover();
    check((await hovered) === null, 'a page of more than 50 rows prefetches nothing on hover');

    // A prefetch from an expired session isn't the page the guest returns to after logging in. The pointer leaves the
    // row first: one resting over it would prefetch it as the page loads, before the cookies go.
    await page.mouse.move(0, 0);
    await page.goto(`${base}/admin/posts`);
    await posts().locator('tbody tr').first().waitFor();
    // The sidebar's badges and the header widget would otherwise answer after the cookies go, with the session's again.
    await page.waitForLoadState('networkidle');
    await context.clearCookies();
    const guestPrefetch = page.waitForResponse((response) => isPrefetch(response.request()));
    await rowLink(second).hover();
    await guestPrefetch;
    await page.goto(`${base}/admin/login`);
    await logIn();
    await page.waitForURL(`${base}/admin`);
    check(true, "a guest's prefetch doesn't become the page they return to");

    checkNoErrors(errors);
} finally {
    await browser.close();
}
