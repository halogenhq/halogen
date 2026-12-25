// What the Redirects plugin adds through the panel's extension points, on every renderer: its stylesheet, which styles
// its banner under the heading of a post's edit page with the panel's tokens; and the editors' notice at the end of the
// sidebar's navigation, whose count of the redirects that lead nowhere the page asks for once it shows, with the link
// that downloads their list from the plugin's own route. The scenario adds a redirect to a post link that no post has,
// named for the run, and deletes it at the end.
import { audit, expect, openDashboard, records, redirectsNotice, signIn, test, toast } from './support';

test("the plugin's stylesheet styles its banner", async ({ page }) => {
    await signIn(page, 'admin');
    await page.goto('/admin/forge/posts/1/edit');
    const banner = redirectsNotice(page);
    await expect(banner).toBeVisible();
    expect(
        await banner.evaluate((element) => getComputedStyle(element).borderTopStyle),
        "`redirects.css`, linked after the panel's stylesheet, draws the banner's border",
    ).toBe('solid');
    const [heading, box] = await Promise.all([
        page.getByRole('heading', { level: 1 }).boundingBox(),
        banner.boundingBox(),
    ]);
    expect(box!.y - (heading!.y + heading!.height), 'the banner keeps clear of the heading').toBeGreaterThanOrEqual(4);
    await audit(page, "a post's edit page with the plugin's banner");
});

test("the editors' notice counts the redirects that lead nowhere", async ({ page, run }) => {
    const from = `/read/forge/gone-${run}`;
    await signIn(page, 'admin');
    await page.goto('/admin/forge/website/redirects/create');
    await page.getByLabel('Old link', { exact: true }).fill(from);
    await page.getByLabel('Leads to', { exact: true }).fill(`/read/forge/nowhere-${run}`);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    // The save waits for the page's other requests, such as its realtime channels' authorizations, and leaving the page
    // before it lands would cancel it.
    await toast(page, 'Redirect created').waitFor();

    await page.goto('/admin/forge');
    // The notice ends the sidebar's navigation, below the fold of a laptop's window, and asks for its count once the
    // sidebar scrolls it into view.
    const sidebar = page.getByRole('complementary', { name: 'Sidebar' });
    const notice = sidebar.getByText(/redirects? leads? nowhere/).first();
    await sidebar.hover();
    await page.mouse.wheel(0, 1000);
    await expect(notice, 'the notice loads its count as it shows').toBeVisible();
    const download = page.waitForEvent('download');
    await notice.getByRole('link', { name: 'Download the list' }).click();
    expect((await download).suggestedFilename()).toBe('broken-links.csv');

    await page.goto(`/admin/forge/website/redirects?search=${encodeURIComponent(from)}`);
    // Delete, a danger action, waits in the row's menu.
    const redirects = records(page.getByRole('table', { name: 'Redirects' }));
    await redirects.first().getByRole('button', { name: 'Open actions' }).click();
    await page.getByRole('menuitem', { name: 'Delete' }).click();
    await page.getByRole('alertdialog').getByRole('button', { name: 'Delete' }).click();
    await expect(redirects).toHaveCount(0);
});

test('a writer gets neither the notice nor its download', async ({ page }) => {
    await signIn(page, 'author');
    await openDashboard(page);
    await expect(page.getByRole('link', { name: 'Download the list' })).toHaveCount(0);
    const response = await page.request.get('/admin/redirects/broken-links');
    expect(response.status()).toBe(403);
});
