// How the renderer visits the Posts list: the sidebar draws its icons with no request, a search keystroke reloads only
// the table's props, and a save invalidates the list that a sidebar link prefetched. The browser keeps each user's last
// search of a list, which their logout forgets, and none of the Subscribers list, searched by readers' email addresses.
// Back returns to the row that led to a record, however slow the record's page is, and shows what a save changed. A
// change of the list joins the one whose records are still on their way. It creates two drafts named for the run.
import type { Page, Request } from '@playwright/test';

import { expect, hold, logInThroughForm, navigation, openDashboard, records, saveForm, signIn, test, toast } from './support';

/** The sidebar's link to `name`, in the navigation that `label` names in the user's language. */
const sidebarLink = (page: Page, name: string, label?: string) =>
    navigation(page, label).getByRole('link', { name, exact: true });
const isInertia = (request: Request) => !!request.headers()['x-inertia'];
const isPrefetch = (request: Request) => request.headers().purpose === 'prefetch';

/** The number of posts that the list's pagination counts. */
async function total(page: Page) {
    const summary = await page.getByText(/^1 to 10 of \d+$/).innerText();
    return Number(summary.match(/of (\d+)/)![1]);
}

test('the posts list reloads only what changes, and a save invalidates its prefetch', async ({ page, run }) => {
    const scripts: string[] = [];
    page.on(
        'request',
        (request) => request.resourceType() === 'script' && scripts.push(new URL(request.url()).pathname),
    );
    await signIn(page, 'admin');
    await openDashboard(page);

    // The navigation carries its icons' drawings.
    const posts = navigation(page).getByRole('link', { name: 'Posts', exact: true });
    await expect(posts.getByRole('img', { includeHidden: true })).toHaveClass(/lucide-newspaper/);
    await page.waitForLoadState('networkidle');
    expect(
        scripts.filter((path) => /\/(newspaper|dynamic)-[\w-]{8}\.js$/.test(path)),
        'neither a chunk of its icon nor the map of every icon loads',
    ).toEqual([]);

    // A search keystroke reloads only the records, their groups, abilities, URLs, actions, versions and icons, the
    // filters' indicators, whether the search stopped at its cap, the sum of the page's fees, the query, and the header
    // widget, which all follow the list's search. The sum of every match's fees follows in a request of its own.
    await page.goto('/admin/forge/posts');
    await page.getByRole('textbox', { name: 'Search', exact: true }).waitFor();
    const searched = page.waitForRequest((request) => isInertia(request) && request.url().includes('search='));
    const summed = page.waitForRequest(
        (request) =>
            request.url().includes('search=') && request.headers()['x-inertia-partial-data'] === 'allSummaries',
    );
    await page.getByRole('textbox', { name: 'Search', exact: true }).fill('a');
    const request = await searched;
    const headers = request.headers();
    expect(headers['x-inertia-partial-component'], 'the search reloads the list').toBe('Halogen/Resources/Index');
    expect(headers['x-inertia-partial-data'], 'the search asks for the table and the widget alone').toBe(
        'records,groups,can,recordParents,recordUrls,recordActions,bulkActions,recordVersions,recordIconNodes,filterForms,filterIndicators,searchCapped,pageSummaries,query,widget:posts-per-week',
    );
    const { props } = await (await request.response())!.json();
    expect(Object.keys(props), 'the search response holds the records and the query').toEqual(
        expect.arrayContaining(['records', 'query']),
    );
    expect(props, 'the search response leaves out the schema').not.toHaveProperty('resource');
    expect(props, 'the search response leaves out canCreate').not.toHaveProperty('canCreate');
    await summed;

    // A save invalidates the list that the sidebar prefetched before it.
    await page.goto('/admin/forge/posts');
    const before = await total(page);
    await page.goto('/admin/forge/posts/create');
    await page.getByLabel('Title', { exact: true }).waitFor();
    // The page's deferred props redraw the sidebar once they arrive, which would drop a hover that came before them.
    await page.waitForLoadState('networkidle');
    const prefetched = page.waitForResponse(
        (response) => isPrefetch(response.request()) && new URL(response.url()).pathname === '/admin/forge/posts',
    );
    await sidebarLink(page, 'Posts').hover();
    await prefetched;
    await page.mouse.move(600, 10);

    await page.getByLabel('Title', { exact: true }).fill(`Fresh from the cache ${run}`);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await toast(page, 'Post created').waitFor();
    // A create lands on the new post's edit page.
    await page.waitForURL(/\/admin\/forge\/posts\/\d+\/edit(\?|$)/);

    await sidebarLink(page, 'Dashboard').click();
    await page.waitForURL('/admin/forge');
    await sidebarLink(page, 'Posts').click();
    await page.waitForURL('/admin/forge/posts');
    await expect(
        page.getByText(`1 to 10 of ${before + 1}`, { exact: true }),
        'after a save, the prefetched sidebar link counts the new post',
    ).toBeVisible();
});

for (const isSlow of [false, true]) {
    const record = isSlow ? 'a record page that is slow to come' : 'its record';
    test(`Back returns to the row of a long page that led to ${record}`, async ({ page }) => {
        await signIn(page, 'admin');
        await page.goto('/admin/forge/posts?per_page=50');
        const rows = records(page.getByRole('table', { name: 'Posts', exact: true }));
        await expect(rows).toHaveCount(50);
        const link = rows.nth(45).getByRole('link').first();
        await link.scrollIntoViewIfNeeded();
        const top = () => link.evaluate((element) => Math.round(element.getBoundingClientRect().top));
        const before = await top();
        const scroll = () => page.evaluate(() => window.scrollY);
        const scrolled = await scroll();
        const release = isSlow ? await hold(page, /\/admin\/forge\/posts\/\d+/) : undefined;
        await link.click();
        if (release) {
            const skeleton = page.getByRole('status').filter({ hasText: /^\s*Loading\s*$/ });
            await expect(skeleton, 'the skeleton shows where the user is').toBeInViewport();
            await expect(link, 'in the place of the list').toBeHidden();
            expect(Math.abs((await scroll()) - scrolled), 'which stays scrolled').toBeLessThan(5);
            release();
        }
        await page.waitForURL(/\/admin\/forge\/posts\/\d+/);
        await page.goBack();
        await page.waitForURL(/per_page=50/);
        await expect.poll(async () => Math.abs((await top()) - before), 'the row is where it was').toBeLessThan(5);
    });
}

test('Back shows the list with what a save changed', async ({ page, run }) => {
    await signIn(page, 'admin');
    const name = `Before the save ${run}`;
    await page.goto('/admin/forge/posts/create');
    await page.getByLabel('Title', { exact: true }).fill(name);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/posts\/\d+\/edit/);
    await page.goto(`/admin/forge/posts?search=${run}`);
    const rows = records(page.getByRole('table', { name: 'Posts', exact: true }));
    await rows.getByRole('link', { name, exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/posts\/\d+\/edit/);
    await page.getByLabel('Title', { exact: true }).fill(`After the save ${run}`);
    await saveForm(page);
    await toast(page, 'Post saved').waitFor();
    await page.goBack();
    await page.waitForURL(/\/admin\/forge\/posts\?/);
    await expect(rows.getByRole('link', { name: `After the save ${run}`, exact: true })).toBeVisible();
});

test('a search joins the sort whose records are still on their way', async ({ page }) => {
    await signIn(page, 'admin');
    await page.goto('/admin/forge/posts');
    const header = page.getByRole('columnheader', { name: 'Title', exact: true });
    const search = page.getByRole('textbox', { name: 'Search', exact: true });
    await search.waitFor();
    const release = await hold(page, /\/admin\/forge\/posts\?.*sort=title/);
    await header.getByRole('button').click();
    const joined = page.waitForRequest(
        (request) => /sort=title/.test(request.url()) && /search=rust/.test(request.url()),
    );
    await search.fill('rust');
    await joined;
    release();
    await page.waitForURL(
        (url) => url.searchParams.get('sort') === 'title' && url.searchParams.get('search') === 'rust',
    );
    await expect(header, 'the list keeps the order').toHaveAttribute('aria-sort', 'ascending');
    await expect(search, 'and the input what was typed').toHaveValue('rust');
});

test("a list returns to the user's last search, which a logout forgets for the next user", async ({
    page,
    errors,
}) => {
    // What a page still loads as the user logs out, such as its channels, is refused.
    errors.allow(/status of 401/);
    await logInThroughForm(page, 'admin');
    await page.goto('/admin/forge/posts?search=rust');
    await page.getByText(/^(1 to \d+ of \d+|\d+ posts?)$/).waitFor();
    await sidebarLink(page, 'Dashboard').click();
    await page.waitForURL('/admin/forge');
    const asked = new Set<string>();
    page.on('request', (request) => {
        const { pathname, search } = new URL(request.url());
        const isVisit = isInertia(request) && !request.headers()['x-inertia-partial-component'];
        if (isVisit && pathname === '/admin/forge/posts') asked.add(search);
    });
    await sidebarLink(page, 'Posts').click();
    await page.waitForURL(/search=rust/);
    await expect(page.getByRole('textbox', { name: 'Search', exact: true }), 'the sidebar returns to the last search').toHaveValue('rust');
    // The link's prefetch may go out beside the click's visit.
    expect([...asked], "the sidebar's link asks for the last search alone, never for the bare list").toEqual([
        '?search=rust',
    ]);

    // Subscribers are searched by their email addresses, which the browser never keeps.
    await page.goto('/admin/forge/subscribers?search=example.net');
    await page.getByRole('textbox', { name: 'Search', exact: true }).waitFor();
    await sidebarLink(page, 'Dashboard').click();
    await page.waitForURL('/admin/forge');
    await sidebarLink(page, 'Subscribers').click();
    await page.waitForURL('/admin/forge/subscribers');
    await expect(page.getByRole('textbox', { name: 'Search', exact: true }), 'the subscribers list forgets its search').toHaveValue(
        '',
    );

    await page.getByRole('button', { name: 'Linh Tran' }).click();
    await page.getByRole('menuitem', { name: 'Log out' }).click();
    await page.waitForURL('/admin/login');
    expect(
        await page.evaluate(() => Object.keys(localStorage).filter((key) => key.startsWith('halogen:list:'))),
        'the logout forgets the lists of the last user',
    ).toEqual([]);
    // The editor works in Vietnamese.
    await logInThroughForm(page, 'editor');
    await sidebarLink(page, 'Bài viết', 'Điều hướng').click();
    await page.waitForURL('/admin/forge/posts');
    await expect(
        page.getByLabel('Tìm kiếm', { exact: true }),
        "the next user of the browser sees none of the last one's searches",
    ).toHaveValue('');
});
