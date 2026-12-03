// E2E for the accessibility baseline (WCAG 2.2 AA): axe finds no serious or critical violation, in light and dark
// mode, on the login page; the posts' list, create, edit and View pages; the Comments queue; the Venue and Subscriber
// View pages; the Settings page; the Calendar; and each step of the Issue wizard. Then the skip link; the focus and
// the announcement after a visit; the focus on the first invalid field after a failed save; `aria-sort`; the focus
// returning to a dialog's trigger; and the focus after a delete.
//
// Start the demo on a free port >= 8001 over a database after `migrate:fresh --seed`, then run:
//
//   PLAYWRIGHT_CORE=/path/to/node_modules/playwright-core BASE_URL=http://127.0.0.1:8001 \
//     node examples/demo/e2e/accessibility.mjs
//
// See `support.mjs` for the browser and axe. It creates three categories named for the run, and deletes them.
import { audit, base, check, checkNoErrors, launch, logIn, run, watch } from './support.mjs';

const browser = await launch();
const errors = [];

async function newPage(colorScheme) {
    const page = await (await browser.newContext({ colorScheme })).newPage();
    watch(page, errors);
    return page;
}

/** The accessible name, or else the text, of the element that has the focus. */
const focused = (page) =>
    page.evaluate(() => {
        const element = document.activeElement;
        return element?.getAttribute('aria-label') ?? element?.id ?? element?.textContent?.trim() ?? '';
    });

async function createCategory(page, name) {
    await page.goto(`${base}/admin/categories/create`);
    await page.getByLabel('Name', { exact: true }).fill(name);
    await page.getByLabel('Slug', { exact: true }).fill(name.toLowerCase().replace(/\W+/g, '-'));
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/categories\/[^/]+\/edit$/);
}

try {
    for (const colorScheme of ['light', 'dark']) {
        const page = await newPage(colorScheme);
        await page.goto(`${base}/admin/login`);
        await audit(page, `the login page (${colorScheme})`);
        await logIn(page);
        await page.goto(`${base}/admin/posts`);
        await audit(page, `the list (${colorScheme})`);
        const edit = await page.locator('tbody a[href$="/edit"]').first().getAttribute('href');
        await page.goto(`${base}/admin/posts/create`);
        await audit(page, `the create page (${colorScheme})`);
        await page.goto(`${base}${edit}`);
        await audit(page, `the edit page (${colorScheme})`);
        await page.goto(`${base}${edit.replace(/\/edit$/, '')}`);
        await audit(page, `the View page (${colorScheme})`);
        await page.goto(`${base}/admin/comments`);
        await audit(page, `the Comments queue (${colorScheme})`);
        for (const resource of ['venues', 'subscribers']) {
            await page.goto(`${base}/admin/${resource}`);
            const view = await page.locator('tbody a[href$="/edit"]').first().getAttribute('href');
            await page.goto(`${base}${view.replace(/\/edit$/, '')}`);
            await audit(page, `a ${resource.slice(0, -1)}'s View page (${colorScheme})`);
        }
        await page.goto(`${base}/admin/settings`);
        await audit(page, `the Settings page (${colorScheme})`);
        await page.goto(`${base}/admin/calendar`);
        await audit(page, `the Calendar (${colorScheme})`);
        // The wizard's steps, each opened once the server finds the step before valid; the issue isn't created.
        await page.goto(`${base}/admin/issues/create`);
        await audit(page, `the Issue wizard's Compose step (${colorScheme})`);
        await page.getByLabel('Number', { exact: true }).fill(String(1000 + (Number.parseInt(run, 36) % 1_000_000)));
        await page.getByLabel('Subject', { exact: true }).fill(`Accessible issue ${run}`);
        await page.getByRole('button', { name: 'Next' }).click();
        await page.getByRole('button', { name: 'Add a section' }).click();
        await page.getByRole('menuitem', { name: 'Story' }).click();
        await page.getByRole('menu').waitFor({ state: 'detached' });
        await audit(page, `the Issue wizard's Sections step with a story (${colorScheme})`);
        // The empty story would fail its step, so the Schedule step opens from a new form.
        await page.goto(`${base}/admin/issues/create`);
        await page.getByLabel('Number', { exact: true }).fill(String(1000 + (Number.parseInt(run, 36) % 1_000_000)));
        await page.getByLabel('Subject', { exact: true }).fill(`Accessible issue ${run}`);
        await page.getByRole('button', { name: 'Next' }).click();
        await page.getByRole('button', { name: 'Add a section' }).waitFor();
        await page.getByRole('button', { name: 'Next' }).click();
        await page.getByText('Issues go out on Hanoi time').waitFor();
        await audit(page, `the Issue wizard's Schedule step (${colorScheme})`);
        await page.context().close();
    }

    const page = await newPage('light');
    await logIn(page);

    // The skip link is the first stop, and leads past the sidebar to the page's heading.
    await page.goto(`${base}/admin/posts`);
    await page.locator('tbody tr').first().waitFor();
    await page.keyboard.press('Tab');
    const skip = page.getByRole('link', { name: 'Skip to content' });
    check(await skip.evaluate((link) => link === document.activeElement), 'the skip link takes the focus first');
    check(await skip.isVisible(), 'the focused skip link shows');
    await page.keyboard.press('Enter');
    check((await focused(page)) === 'halogen-content', 'the skip link moves the focus to the heading');
    check(!page.url().includes('#'), 'the skip link leaves the URL alone');

    // A visit moves the focus to the new page's heading, and announces its title.
    await page.locator('[data-slot="sidebar"]').getByRole('link', { name: 'Categories', exact: true }).click();
    await page.waitForURL(`${base}/admin/categories`);
    await page.waitForFunction(() => document.activeElement?.tagName === 'H1');
    check((await page.locator('h1').innerText()) === 'Categories', 'a visit focuses the new heading');
    await page.getByRole('status').filter({ hasText: 'Categories · The Forge' }).waitFor();
    check(true, "a visit announces the new page's title");
    await page.goBack();
    await page.waitForURL(`${base}/admin/posts`);
    await page.waitForFunction(() => document.activeElement?.textContent === 'Posts');
    check(true, 'going back focuses the heading too');

    // Sortable headers say how they sort.
    const header = page.locator('thead th').filter({ has: page.getByRole('button', { name: 'Title' }) });
    check((await header.getAttribute('aria-sort')) === 'none', 'an unsorted column is aria-sort=none');
    await header.getByRole('button').click();
    await page.waitForURL(/sort=title/);
    await page.waitForFunction(
        () => document.querySelector('th[aria-sort="ascending"]')?.textContent?.includes('Title') ?? false,
    );
    check(true, 'the sorted column is aria-sort=ascending');
    check(
        (await page.locator('thead th:not([aria-sort])').count()) > 0,
        'a column that does not sort has no aria-sort',
    );

    // A save that the server rejects, here for a slug that the seeded "News" has, focuses the first invalid field.
    await page.goto(`${base}/admin/categories/create`);
    await page.getByLabel('Name', { exact: true }).fill('A11y');
    await page.getByLabel('Slug', { exact: true }).fill('news');
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForFunction(() => document.activeElement?.getAttribute('aria-invalid') === 'true');
    check((await focused(page)) === 'slug', 'a failed save focuses the first invalid field');
    await audit(page, 'the create page with errors');

    // A dialog returns the focus to its trigger, and a delete moves it to the next row, or else the caption.
    // A delete redirects to the list without its query, so this list has none.
    const prefix = `a11y${run}`;
    for (const suffix of ['a', 'b', 'c']) await createCategory(page, `${prefix}${suffix}`);
    await page.goto(`${base}/admin/categories`);
    await page.locator('tbody tr').first().waitFor();
    const names = () => page.locator('tbody tr td:nth-child(2)').allInnerTexts();
    const before = await names();
    const index = before.indexOf(`${prefix}a`);
    const row = page.locator('tbody tr').nth(index);
    const trigger = row.getByRole('button', { name: 'Open actions' });
    await trigger.click();
    await page.getByRole('menuitem', { name: 'Delete' }).click();
    await page.getByRole('alertdialog').waitFor();
    await page.keyboard.press('Escape');
    await page.getByRole('alertdialog').waitFor({ state: 'detached' });
    check(
        await trigger.evaluate((button) => button === document.activeElement),
        'closing a dialog refocuses its trigger',
    );

    await trigger.click();
    await page.getByRole('menuitem', { name: 'Delete' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Delete' }).click();
    await page.waitForFunction((name) => !document.querySelector('tbody')?.innerText.includes(name), `${prefix}a`);
    // The next row, which may come from the next page, or else the previous one.
    const after = await names();
    const expected = after[index] ?? after[index - 1];
    await page.waitForFunction(
        (name) =>
            document.activeElement?.closest('tr[data-record-row]')?.querySelector('td:nth-child(2)')?.innerText ===
            name,
        expected,
    );
    check(true, 'a delete focuses the row that took its place');

    // A bulk delete that leaves the list empty focuses its caption.
    await page.goto(`${base}/admin/categories?search=${prefix}`);
    await page.locator('tbody tr').nth(1).waitFor();
    await page.getByRole('checkbox', { name: 'Select page' }).click();
    await page.getByRole('button', { name: 'Delete selected' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Delete' }).click();
    await page.getByText('No categories match').waitFor();
    await page.waitForFunction(() => document.activeElement?.tagName === 'CAPTION');
    check(true, 'a delete that leaves no row focuses the caption');

    checkNoErrors(errors);
} finally {
    await browser.close();
}
