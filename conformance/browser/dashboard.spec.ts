// The dashboard, the editor-in-chief's morning: the audience figures show with the page, against the 30 days before,
// the new subscribers cover the range that the user picks, which a reload keeps, and the pending comments lead to the
// moderation queue; the other widgets load after it, from skeletons, and the charts once they scroll into view; the new
// subscribers' chart with its table of values, which the days narrow; the posts of a section behind its count and its
// slice; the pending comments in the moderation queue's own table, which opens the queue, and whose pages keep apart
// from the page's query; the next meetup with its place on the map; the writer fees and the subscribers' chart, which
// only those allowed see; an invalid filter shows its error; the posts' weekly chart follows the list's "My posts"
// toggle; and axe finds no violation (WCAG 2.2 AA) in light and dark mode. It changes no data.
import type { Locator, Page } from '@playwright/test';

import { audit, dashboardReady, expect, openDashboard, signIn, test } from './support';

/** The ISO date `days` from today. */
function day(days: number) {
    const date = new Date();
    date.setDate(date.getDate() + days);
    return date.toISOString().slice(0, 10);
}

/** Waits until the widgets have loaded, and none shows its skeleton. */
async function loaded(page: Page, region: string) {
    await page.getByRole('region', { name: region }).waitFor();
    await page
        .getByRole('status', { name: /^Loading / })
        .first()
        .waitFor({ state: 'detached' });
}

/** A chart's drawing: one whose categories the arrow keys step through, or a picture. */
const drawing = (widget: Locator) => widget.getByRole('application').or(widget.getByRole('img'));

/** Scrolls each chart into view, where it loads, and waits until it draws. */
async function drawCharts(page: Page) {
    for (const name of ['New subscribers', 'Published posts by section']) {
        const chart = page.getByRole('region', { name });
        await chart.scrollIntoViewIfNeeded();
        await drawing(chart).waitFor();
    }
}

test('the new subscribers cover the range that the user picks, which a reload keeps', async ({ page }) => {
    await signIn(page, 'admin');
    await openDashboard(page);

    const picker = page.getByRole('combobox', { name: 'Range of New subscribers' });
    await expect(picker, 'the figure covers the last 30 days until the user picks another range').toHaveText(
        'Last 30 days',
    );
    await picker.click();
    await expect(page.getByRole('option'), "the picker offers the stat's ranges in order").toHaveText([
        'Last 7 days',
        'Last 30 days',
        'Last 90 days',
        'Month to date',
        'Quarter to date',
    ]);
    await page.getByRole('option', { name: 'Month to date' }).click();
    await page.waitForURL((url) => url.searchParams.get('audience-overview[range]') === 'mtd');
    await expect(picker, 'the widget reloads with the month so far').toHaveText('Month to date');
    await expect(page.getByText('vs the previous 30 days'), 'and compares it with the month before').toHaveCount(0);

    await page.reload();
    await dashboardReady(page);
    await expect(picker, 'a reload keeps the pick').toHaveText('Month to date');
});

test("a click on a section's slice opens its published posts", async ({ page }) => {
    await signIn(page, 'admin');
    await openDashboard(page);
    await drawCharts(page);
    const doughnut = drawing(page.getByRole('region', { name: 'Published posts by section' }));
    await doughnut.scrollIntoViewIfNeeded();
    const { x, y, width, height } = (await doughnut.boundingBox())!;
    // The middle of the ring, just past the top, where the first slice starts.
    const ring = 0.8 * (Math.min(width, height) / 2 - 28);
    await page.mouse.click(x + width / 2 + 0.2 * ring, y + height / 2 - 0.98 * ring);
    await page.waitForURL(/\/admin\/forge\/posts\?filter%5Bpublished%5D=true&filter%5Bcategory%5D=\d+$/);
    await page.getByRole('table', { name: 'Posts', exact: true }).waitFor();
});

test("the dashboard's widgets and filters", async ({ page, browser }) => {
    await signIn(page, 'admin');
    await openDashboard(page);

    await expect(
        page.getByText('vs the previous 30 days'),
        'the audience figures show with the page, against the 30 days before',
    ).toHaveCount(1);
    await expect(
        page.getByRole('link', { name: /^Pending comments/ }),
        'the pending comments lead to the moderation queue',
    ).toHaveAttribute('href', /\/admin\/forge\/comments\?tab=pending$/);
    const subscribers = page.getByRole('region', { name: 'New subscribers' });
    await subscribers.scrollIntoViewIfNeeded();
    await expect(
        subscribers.getByRole('application', { name: 'New subscribers' }),
        "the new subscribers' chart draws once it scrolls into view and its data loads",
    ).toBeVisible();
    await drawCharts(page);
    await expect(page.getByRole('status', { name: /^Loading / }), 'no widget still shows its skeleton').toHaveCount(0);
    await subscribers.getByRole('application').focus();
    const tooltip = subscribers.locator('.recharts-tooltip-wrapper, [data-slot=chart-tooltip]');
    const first = await tooltip.textContent();
    expect(first, 'the chart shows its first day as it takes the focus').toMatch(/Subscribers/);
    await page.keyboard.press('ArrowRight');
    await expect(tooltip, 'and the next one by the arrow keys').not.toHaveText(first!);
    await subscribers.getByRole('button', { name: 'Show the data' }).click();
    await expect(
        subscribers.getByRole('table').getByRole('row'),
        'the table of values has a row per day of the last 30, under its header',
    ).toHaveCount(31);
    await expect(
        subscribers.getByRole('columnheader', { name: 'Subscribers' }),
        'the table has a column per dataset',
    ).toHaveCount(1);
    const sections = page.getByRole('region', { name: 'Published posts by section' });
    await sections.getByRole('button', { name: 'Show the data' }).click();
    await expect(sections.getByRole('row', { name: /^Tutorials/ }), 'the pie counts the posts by section').toHaveCount(
        1,
    );

    await expect(
        sections.getByRole('row', { name: /^Tutorials/ }).getByRole('link'),
        "a section's count leads to its published posts",
    ).toHaveAttribute('href', /\/admin\/forge\/posts\?filter%5Bpublished%5D=true&filter%5Bcategory%5D=\d+$/);

    const pending = page.getByRole('region', { name: 'Pending comments' });
    await expect(
        pending.getByRole('link', { name: 'Open the list' }),
        'the table opens the moderation queue as it shows it',
    ).toHaveAttribute('href', /\/admin\/forge\/comments\?.*tab=pending/);
    const queue = pending.getByRole('table', { name: 'Pending comments' });
    await expect(
        queue.getByRole('cell', { name: 'Pending', exact: true }),
        'the pending comments show in the moderation queue’s table, each with its status as text, which the widget shows only',
    ).toHaveCount(10);
    await pending.getByRole('button', { name: 'Next' }).click();
    await page.waitForURL((url) => url.search.includes('pending-comments'));
    const query = new URL(page.url()).searchParams;
    expect(query.has('cursor'), "the table's page keeps out of the page's query").toBe(false);
    expect(query.get('pending-comments[cursor]'), "the table's page keeps under its own name").toBeTruthy();

    const meetup = page.getByRole('region', { name: 'Next meetup' });
    await expect(
        meetup.getByRole('link', { name: /^Open the map at / }),
        'the next meetup links to its place on the map',
    ).toHaveAttribute('href', /#map=\d+\/[\d.]+\/[\d.]+$/);
    const fees = page.getByRole('region', { name: 'Writer fees this month' });
    await expect(fees, 'an admin sees the writer fees').toHaveCount(1);
    await expect(fees.getByRole('definition').first(), 'the writer fees show in dong, even when none').toContainText(
        '₫',
    );
    await audit(page, 'the dashboard');

    // axe opens a page of its own in the context, which a context of `browser.newPage()` refuses.
    const dark = await (await browser.newContext({ colorScheme: 'dark' })).newPage();
    await signIn(dark, 'admin');
    await openDashboard(dark);
    await drawCharts(dark);
    await loaded(dark, 'New subscribers');
    await audit(dark, 'the dashboard in dark mode');

    // An author sees neither what the magazine pays its writers nor its subscribers.
    const author = await browser.newPage();
    await signIn(author, 'author');
    await openDashboard(author);
    await loaded(author, 'Next meetup');
    await expect(
        author.getByRole('region', { name: 'Writer fees this month' }),
        'an author sees no writer fees',
    ).toHaveCount(0);
    await expect(author.getByRole('region', { name: 'New subscribers' }), 'and no subscribers').toHaveCount(0);

    // The filters narrow the charts to their days, and an end before the start is an error.
    await page.goto(`/admin/forge?filters[from]=${day(-6)}&filters[to]=${day(0)}`);
    const week = page.getByRole('region', { name: 'New subscribers' });
    await drawCharts(page);
    await week.getByRole('button', { name: 'Show the data' }).click();
    await expect(week.getByRole('table').getByRole('row'), 'From and To narrow the chart to their days').toHaveCount(8);
    await page.goto(`/admin/forge?filters[from]=${day(0)}&filters[to]=${day(-6)}`);
    const filters = page.getByRole('form', { name: 'Filters' });
    const to = filters.getByRole('textbox', { name: 'To' });
    await page.getByRole('region', { name: 'New subscribers' }).waitFor();
    await expect(to, 'an end before the start shows its error').toHaveAttribute('aria-invalid', 'true');
    await filters.getByRole('button', { name: 'Reset' }).click();
    await page.waitForURL('/admin/forge');
    await expect(to, 'Reset clears the filters and their errors').not.toHaveAttribute('aria-invalid', 'true');

    // The posts' weekly chart counts what the list shows, so the "My posts" toggle, applied from the filters' modal,
    // reloads it with the records.
    await page.goto('/admin/forge/posts');
    const perWeek = page.getByRole('region', { name: 'Published per week' });
    // This window has no room for the chart beside the counts.
    await perWeek.getByRole('button', { name: /^Show/ }).click();
    await drawing(perWeek).waitFor();
    await page.reload();
    await drawing(perWeek).waitFor();
    const reload = page.waitForRequest(
        (request) => request.headers()['x-inertia-partial-data']?.includes('widget:posts-per-week') ?? false,
    );
    await page.getByRole('button', { name: /^Filters/ }).click();
    const postFilters = page.getByRole('dialog', { name: 'Filters' });
    await postFilters.getByRole('switch', { name: 'My posts' }).click();
    await postFilters.getByRole('button', { name: 'Apply' }).click();
    await page.waitForURL(/filter%5Bmine%5D|filter\[mine\]/);
    await reload;
});
