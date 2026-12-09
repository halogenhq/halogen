// The newsroom's activity log: a post's View page asks for its timeline only once the Activity section scrolls into
// view, shows the admin's create and edit with the title's change, and passes axe; its link opens the panel's
// Activity page filtered by the post, which passes axe too. It creates a post named for the run.
import { audit, expect, logIn, records, test } from './support';

// A window short enough that the View page's last section starts below the fold.
test.use({ viewport: { width: 1280, height: 640 } });

test("a post's timeline loads as its section scrolls into view", async ({ page, run }) => {
    await logIn(page);
    const title = `Activity log ${run}`;
    await page.goto('/admin/forge/posts/create');
    await page.getByLabel('Title', { exact: true }).fill(title);
    await page.getByRole('button', { name: 'Create', exact: true }).click();
    await page.waitForURL(/\/admin\/forge\/posts\/\d+\/edit/);
    const edit = page.url().split('?')[0];
    await page.getByLabel('Title', { exact: true }).fill(`${title}, revised`);
    await page.getByRole('button', { name: 'Save changes', exact: true }).click();
    await page.waitForResponse((response) => response.request().method() === 'GET' && response.url().startsWith(edit));

    // Every partial reload that asks for the timeline.
    const asked: string[] = [];
    page.on('request', (request) => {
        const partial = request.headers()['x-inertia-partial-data'] ?? '';
        if (partial.split(',').includes('activity')) asked.push(request.url());
    });
    await page.goto(edit.replace(/\/edit$/, ''));
    await page.waitForLoadState('networkidle');
    expect(asked, 'the timeline waits for its section').toEqual([]);

    const logLink = page.getByRole('link', { name: 'View in the activity log', exact: true });
    await logLink.scrollIntoViewIfNeeded();
    await expect.poll(() => asked.length, { message: 'the section asks for its timeline' }).toBeGreaterThan(0);
    const timeline = page.getByRole('list').filter({ hasText: 'Updated' }).last();
    await expect(timeline).toContainText('Created');
    await expect(timeline).toContainText(`${title}, revised`);
    await audit(page, "the post's timeline");

    await logLink.click();
    await page.waitForURL(/\/admin\/forge\/activity\?/);
    const entries = records(page.getByRole('table', { name: 'Activity', exact: true }));
    await expect(entries.filter({ hasText: 'Updated' })).toHaveCount(1);
    await expect(entries.filter({ hasText: 'Created' })).toHaveCount(1);
    await audit(page, 'the Activity page');
});
