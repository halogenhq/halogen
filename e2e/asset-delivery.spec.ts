// How the panel's bundle reaches the browser on the posts list and the post form: every script and the stylesheet
// arrive compressed and `immutable`, the icons included, and a reload asks the server for none of them again. It
// changes nothing on the server.
import type { Page, Response } from '@playwright/test';

import { expect, logIn, test } from './support';

/** The responses of the panel's bundle, from now on. */
function bundle(page: Page): Response[] {
    const responses: Response[] = [];
    page.on('response', (response) => {
        if (new URL(response.url()).pathname.startsWith('/vendor/halogen/')) responses.push(response);
    });
    return responses;
}

/** Checks that each script and stylesheet in `responses` came compressed and immutable. */
async function expectCompressedAndImmutable(responses: Response[]): Promise<void> {
    for (const response of responses.filter((response) => response.status() === 200)) {
        const path = new URL(response.url()).pathname;
        if (!/\.(js|css)$/.test(path)) continue;
        expect(await response.headerValue('content-encoding'), `${path} arrives compressed`).toMatch(/^(br|gzip)$/);
        expect(await response.headerValue('cache-control'), `${path} is immutable`).toContain('immutable');
    }
}

test("the bundle's delivery", async ({ page }) => {
    await logIn(page);
    const responses = bundle(page);

    // The search field, the column and filter menus, the sidebar's toggle and the user menu show their icons, each a
    // chunk named by its content hash.
    await page.goto('/admin/posts');
    await expect(page.getByRole('table')).toBeVisible();
    await page.waitForLoadState('networkidle');
    const icons = responses
        .map((response) => new URL(response.url()).pathname)
        .filter((path) => path.includes('/icons/'));
    expect(icons, 'the posts list shows icons').toContainEqual(expect.stringMatching(/\/assets\/icons\/search-/));
    for (const icon of icons) expect(icon, 'an icon chunk is named by its hash').toMatch(/\/icons\/.+-[\w-]{8}\.js$/);
    await expectCompressedAndImmutable(responses);

    // The rich editor and its toolbar's icons.
    responses.length = 0;
    await page.goto('/admin/posts/create');
    await expect(page.getByRole('toolbar', { name: 'Formatting of Content' })).toBeVisible();
    await page.waitForLoadState('networkidle');
    await expectCompressedAndImmutable(responses);

    // A reload takes the whole bundle from the browser's cache, without asking whether it changed.
    await page.goto('/admin/posts');
    await page.waitForLoadState('networkidle');
    responses.length = 0;
    await page.reload();
    await expect(page.getByRole('table')).toBeVisible();
    await page.waitForLoadState('networkidle');
    expect(
        responses.filter((response) => response.status() === 304).map((response) => response.url()),
        'a reload revalidates nothing',
    ).toEqual([]);
});
