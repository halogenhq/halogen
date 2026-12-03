// E2E for the dashboard, the editor-in-chief's morning: the audience figures show with the page and the other widgets
// load after it, from skeletons; the new subscribers' chart with its table of values, which the From and To filters
// narrow; the pending comments in the moderation queue's own table, whose pages keep apart from the page's query; the
// next meetup with its place on the map; the writer fees and the subscribers' chart, which only those allowed see; an
// invalid filter shows its error; the posts' weekly chart follows the list's "My posts" toggle; and axe finds no
// serious or critical violation (WCAG 2.2 AA) in light and dark mode.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/dashboard.mjs
//
// See `support.mjs` for the browser and axe. It changes no data.
import { audit, base, check, checkNoErrors, launch, logIn, watch } from './support.mjs';

const browser = await launch();
const errors = [];

async function newPage(colorScheme = 'light') {
    const page = await (await browser.newContext({ colorScheme })).newPage();
    watch(page, errors);
    return page;
}

/** The ISO date `days` from today. */
function day(days) {
    const date = new Date();
    date.setDate(date.getDate() + days);
    return date.toISOString().slice(0, 10);
}

try {
    const page = await newPage();
    await logIn(page);

    check((await page.getByText('New each day over 30 days').count()) === 1, 'the audience figures show with the page');
    const subscribers = page.getByRole('region', { name: 'New subscribers' });
    await subscribers.locator('[data-slot=chart] svg').first().waitFor();
    check(true, "the new subscribers' chart draws once its data loads");
    await page.locator('section [role=status]').first().waitFor({ state: 'detached' });
    check(true, 'no widget still shows its skeleton');
    check(
        (await subscribers.locator('[aria-hidden=true] [data-slot=chart]').count()) === 1,
        'the drawing is hidden from assistive technology',
    );
    await subscribers.getByText('Show the data').click();
    const days = await subscribers.getByRole('table').getByRole('row').count();
    check(days === 31, `the table of values has a row per day of the last 30, under its header (${days})`);
    check(
        (await subscribers.getByRole('columnheader', { name: 'Subscribers' }).count()) === 1,
        'the table has a column per dataset',
    );
    const sections = page.getByRole('region', { name: 'Published posts by section' });
    await sections.getByText('Show the data').click();
    check((await sections.getByRole('row', { name: /^Tutorials/ }).count()) === 1, 'the pie counts the posts by section');

    const pending = page.getByRole('region', { name: 'Pending comments' });
    const queue = pending.getByRole('table', { name: 'Comments' });
    await queue.waitFor();
    check(
        (await queue.getByRole('cell', { name: 'Pending', exact: true }).count()) === 10,
        'the pending comments show in the moderation queue’s table',
    );
    await pending.getByRole('button', { name: 'Next' }).click();
    await page.waitForURL((url) => url.search.includes('pending-comments'));
    const query = new URL(page.url()).searchParams;
    check(
        !query.has('page') && query.get('pending-comments[page]') === '2',
        `the table's page keeps under its own name (${query})`,
    );

    const meetup = page.getByRole('region', { name: 'Next meetup' });
    const map = meetup.getByRole('link', { name: /^Open the map at / });
    check(
        /#map=\d+\/[\d.]+\/[\d.]+$/.test((await map.getAttribute('href')) ?? ''),
        'the next meetup links to its place on the map',
    );
    const fees = page.getByRole('region', { name: 'Writer fees this month' });
    check((await fees.count()) === 1, 'an admin sees the writer fees');
    check(/₫/.test(await fees.locator('dd').first().innerText()), 'the writer fees show in dong, even when none');
    await audit(page, 'the dashboard');

    const dark = await newPage('dark');
    await logIn(dark);
    await dark.getByRole('region', { name: 'New subscribers' }).locator('[data-slot=chart] svg').first().waitFor();
    await dark.locator('section [role=status]').first().waitFor({ state: 'detached' });
    await audit(dark, 'the dashboard in dark mode');

    // An author sees neither what the magazine pays its writers nor its subscribers.
    const author = await newPage();
    await logIn(author, 'author@example.com');
    await author.getByRole('region', { name: 'Next meetup' }).waitFor();
    await author.locator('section [role=status]').first().waitFor({ state: 'detached' });
    check(
        (await author.getByRole('region', { name: 'Writer fees this month' }).count()) === 0 &&
            (await author.getByRole('region', { name: 'New subscribers' }).count()) === 0,
        'an author sees no writer fees and no subscribers',
    );

    // The filters narrow the charts to their days, and an end before the start is an error.
    await page.goto(`${base}/admin?filters[from]=${day(-6)}&filters[to]=${day(0)}`);
    const week = page.getByRole('region', { name: 'New subscribers' });
    await week.getByText('Show the data').click();
    const weekDays = await week.getByRole('table').getByRole('row').count();
    check(weekDays === 8, `From and To narrow the chart to their days (${weekDays})`);
    await page.goto(`${base}/admin?filters[from]=${day(0)}&filters[to]=${day(-6)}`);
    const filters = page.getByRole('form', { name: 'Filters' });
    const to = filters.getByRole('textbox', { name: 'To' });
    await page.getByRole('region', { name: 'New subscribers' }).waitFor();
    check((await to.getAttribute('aria-invalid')) === 'true', 'an end before the start shows its error');
    await filters.getByRole('button', { name: 'Reset' }).click();
    await page.waitForURL(`${base}/admin`);
    check((await to.getAttribute('aria-invalid')) !== 'true', 'Reset clears the filters and their errors');

    // The posts' weekly chart counts what the list shows, so the "My posts" toggle reloads it with the records.
    await page.goto(`${base}/admin/posts`);
    await page.getByRole('region', { name: 'Published per week' }).locator('[data-slot=chart] svg').first().waitFor();
    const reload = page.waitForRequest(
        (request) => request.headers()['x-inertia-partial-data']?.includes('widget:posts-per-week') ?? false,
    );
    await page.getByRole('switch', { name: 'My posts' }).click();
    await page.waitForURL(/filter%5Bmine%5D|filter\[mine\]/);
    await reload;
    check(true, "the toggle reloads the posts' weekly chart");

    checkNoErrors(errors);
} finally {
    await browser.close();
}
