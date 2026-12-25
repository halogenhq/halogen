// A tab that stays open over a deploy. A writer fills in a new post, and the server then runs another version of the
// panel: a part that hasn't loaded is gone, and each visit is answered with the version. The bell's drawer says so, one
// toast tells to reload, and the form keeps its values. Without the deploy, a part that the network drops loads on Try
// again. The test answers for the server and stops the browser's reload at its prompt, so nothing is saved.
import { expect, staff, test, toast } from './support';

test.use({ storageState: staff('admin') });

const PARTS = /\/vendor\/halogen-[^/]+\/assets\//;

test('a form outlives a deploy, and a part that is gone says to reload', async ({ page, errors, run }) => {
    errors.allow(
        /status of (404|409)|Failed to fetch dynamically imported module|Importing a module script failed|failed to load/,
    );
    await page.goto('/admin/forge/posts/create');
    const title = page.getByLabel('Title', { exact: true });
    await title.fill(`Written over a deploy ${run}`);
    await page.waitForLoadState('networkidle');

    await page.route(PARTS, (route) => route.fulfill({ status: 404 }));
    await page.route('**/admin/forge/**', (route) => {
        const request = route.request();
        if (request.method() !== 'GET' || !request.headers()['x-inertia']) return route.fallback();
        const headers = { 'x-inertia-location': request.url(), 'x-inertia-version': 'another-build' };
        return route.fulfill({ status: 409, headers });
    });
    await page.getByRole('button', { name: /^Notifications/ }).click();
    const drawer = page.getByRole('dialog', { name: 'Notifications' });
    await expect(drawer.getByRole('alert'), 'the part says why it is missing').toContainText('The panel was updated');
    await expect(drawer.getByRole('alert')).toContainText('Save your changes, then reload the page.');
    await expect(drawer.getByRole('button', { name: 'Reload page' })).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(toast(page, 'The panel was updated'), 'one toast tells to reload').toHaveCount(1);
    await expect(page, 'the page stays').toHaveURL('/admin/forge/posts/create');
    await expect(title, 'with the form').toHaveValue(`Written over a deploy ${run}`);

    // The click waits for the browser's prompt to close.
    const asked: string[] = [];
    page.once('dialog', async (prompt) => {
        asked.push(prompt.type());
        await prompt.dismiss();
    });
    await toast(page, 'The panel was updated').getByRole('button', { name: 'Reload page' }).click();
    await expect.poll(() => asked, 'the browser asks before the form goes').toEqual(['beforeunload']);
    await expect(title).toHaveValue(`Written over a deploy ${run}`);
});

test('a part that the network drops loads on Try again', async ({ page, errors }) => {
    errors.allow(
        /ERR_FAILED|Failed to fetch dynamically imported module|Importing a module script failed|failed to load/,
    );
    await page.goto('/admin/forge/posts');
    await page.waitForLoadState('networkidle');
    await page.route(PARTS, (route) => route.abort());
    await page.getByRole('button', { name: /^Notifications/ }).click();
    const drawer = page.getByRole('dialog', { name: 'Notifications' });
    await expect(drawer.getByRole('alert')).toContainText("This part didn't load");
    await page.unroute(PARTS);
    await drawer.getByRole('button', { name: 'Try again' }).click();
    await expect(drawer.getByRole('alert'), 'the notice goes').toHaveCount(0);
    await expect(toast(page, 'The panel was updated')).toHaveCount(0);
});
