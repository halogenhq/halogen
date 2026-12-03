// E2E for how the renderer visits the Posts list: the sidebar's icons load as their own chunks, a
// search keystroke reloads only the table's props, and a save invalidates the list that a sidebar
// link prefetched.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/list-visits.mjs
//
// See `support.mjs` for the browser. It creates a draft named for the run.
import { base, check, checkNoErrors, launch, logIn, run, watch } from './support.mjs';

const browser = await launch();
const errors = [];
const page = watch(await browser.newPage(), errors);
const scripts = [];
page.on('request', (request) => request.resourceType() === 'script' && scripts.push(new URL(request.url()).pathname));

const sidebarLink = (name) => page.locator('[data-slot="sidebar"]').getByRole('link', { name, exact: true });
const isInertia = (request) => !!request.headers()['x-inertia'];
const isPrefetch = (request) => request.headers().purpose === 'prefetch';
/** The number of posts that the list's pagination counts. */
const total = async () => Number((await page.getByText(/^Showing 1 to 10 of \d+ results/).innerText()).match(/of (\d+)/)[1]);

try {
    await logIn(page);

    // The sidebar's resource icons come from their own chunks, not from the layout's.
    await sidebarLink('Posts').locator('svg path').first().waitFor({ state: 'attached' });
    check(scripts.includes('/vendor/halogen/assets/icons/newspaper.js'), 'the Posts icon loads as its own chunk');

    // A search keystroke reloads only the records, their abilities, URLs and actions, the query, and the header
    // widget, which follows the list's search.
    await page.goto(`${base}/admin/posts`);
    await page.getByLabel('Search').waitFor();
    const searched = page.waitForRequest((request) => isInertia(request) && request.url().includes('search='));
    await page.getByLabel('Search').fill('a');
    const request = await searched;
    const headers = request.headers();
    check(
        headers['x-inertia-partial-component'] === 'Halogen/Resources/Index' &&
            headers['x-inertia-partial-data'] ===
                'records,can,recordUrls,recordActions,bulkActions,query,widget:posts-per-week',
        `the search asks for only the records, can, recordUrls, recordActions, bulkActions, query and the widget: ${headers['x-inertia-partial-data']}`,
    );
    const { props } = await (await request.response()).json();
    check(
        'records' in props && 'query' in props && !('resource' in props) && !('canCreate' in props),
        `the search response leaves out the schema and canCreate: ${Object.keys(props)}`,
    );

    // A save invalidates the list that the sidebar prefetched before it.
    await page.goto(`${base}/admin/posts`);
    const before = await total();
    await page.goto(`${base}/admin/posts/create`);
    await page.getByLabel('Title', { exact: true }).waitFor();
    const prefetched = page.waitForResponse(
        (response) => isPrefetch(response.request()) && new URL(response.url()).pathname === '/admin/posts',
    );
    await sidebarLink('Posts').hover();
    await prefetched;
    await page.mouse.move(600, 10);

    await page.getByRole('combobox', { name: 'Author' }).click();
    await page.getByRole('option', { name: 'Linh Tran', exact: true }).click();
    await page.getByLabel('Title', { exact: true }).fill(`Fresh from the cache ${run}`);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.getByText('Created.').waitFor();
    await page.waitForURL(/\/admin\/posts\/\d+\/edit$/);
    check(true, "a create lands on the new post's edit page");

    await sidebarLink('Dashboard').click();
    await page.waitForURL(`${base}/admin`);
    await sidebarLink('Posts').click();
    await page.waitForURL(`${base}/admin/posts`);
    await page.getByText(`of ${before + 1} results`).waitFor({ timeout: 5000 });
    check(true, 'after a save, the prefetched sidebar link counts the new post');

    checkNoErrors(errors);
} finally {
    await browser.close();
}
