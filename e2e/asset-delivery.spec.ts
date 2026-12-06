// How the panel's bundle reaches the browser on the posts list and the post form: every script and the stylesheet
// arrive compressed and `immutable`, the icons included, and a reload asks the server for none of them again. Then the
// Calendar, the demo's asset module's page: the entry and each shared module load once, at their content hashes, no
// chunk imports them, and the module's imports resolve to the panel's own React, Inertia router and registry. It
// changes nothing on the server.
import type { Page, Response } from '@playwright/test';

import { expect, logIn, test } from './support';

/** The renderers that React DOM registers with React's DevTools hook, which the test installs before the page loads. */
declare global {
    interface Window {
        __REACT_DEVTOOLS_GLOBAL_HOOK__?: { renderers: { currentDispatcherRef: unknown }[] };
    }
}

/** The responses of the panel's bundle, from now on. */
function bundle(page: Page): Response[] {
    const responses: Response[] = [];
    page.on('response', (response) => {
        if (new URL(response.url()).pathname.startsWith('/vendor/halogen-react/')) responses.push(response);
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

test("the host's asset module shares the panel's modules", async ({ page }) => {
    await page.addInitScript(() => {
        const renderers: { currentDispatcherRef: unknown }[] = [];
        Object.assign(window, {
            __REACT_DEVTOOLS_GLOBAL_HOOK__: {
                renderers,
                supportsFiber: true,
                isDisabled: false,
                inject: (renderer: { currentDispatcherRef: unknown }) => renderers.push(renderer),
                checkDCE: () => {},
                onCommitFiberRoot: () => {},
                onCommitFiberUnmount: () => {},
                onPostCommitFiberRoot: () => {},
            },
        });
    });
    await logIn(page);
    // The dashboard's components finish loading first, so that only the Calendar's document is counted.
    await page.waitForLoadState('networkidle');
    const responses = bundle(page);
    await page.goto('/admin/calendar');
    await page.locator('[data-calendar]').waitFor();
    await page.waitForLoadState('networkidle');

    // The entry and each module of the import map load once, at their content hashes, and no chunk imports one of
    // them, which would load a second instance of it at the URL without its hash.
    const scripts = responses.map((response) => new URL(response.url())).filter((url) => url.pathname.endsWith('.js'));
    const entries = scripts.filter((url) => /^\/vendor\/halogen-react\/(app|runtime\/[\w-]+)\.js$/.test(url.pathname));
    expect(
        entries.map((url) => url.pathname).filter((path) => path.endsWith('/app.js')),
        'the page loads app.js once',
    ).toHaveLength(1);
    for (const url of entries) {
        expect(url.searchParams.get('id'), `${url.pathname} loads at its content hash`).toMatch(/^\w+$/);
        expect(
            entries.filter((other) => other.pathname === url.pathname),
            `${url.pathname} loads once`,
        ).toHaveLength(1);
    }
    expect(
        entries.map((url) => url.pathname),
        "the Calendar's imports load the import map's modules",
    ).toEqual(
        expect.arrayContaining([
            '/vendor/halogen-react/runtime/react.js',
            '/vendor/halogen-react/runtime/inertia-react.js',
        ]),
    );
    for (const url of new Set(scripts.map((url) => url.href))) {
        const path = new URL(url).pathname;
        expect(
            await (await page.request.get(url)).text(),
            `${path} imports neither the entry nor a shared module`,
        ).not.toMatch(/["'](?:\.{1,2}\/)+(?:app|runtime\/[\w-]+)\.js["']/);
    }

    // `react`, `@inertiajs/react` and `@halogenhq/core/registry` resolve to the panel's own instances: the React that
    // the panel's one React DOM renders with, the router of its visits, and the registry where the asset module
    // registered the Calendar.
    const shared = await page.evaluate(async () => {
        const specifiers = ['react', '@inertiajs/react', '@halogenhq/core/registry'];
        const [react, inertia, registry] = await Promise.all(specifiers.map((specifier) => import(specifier)));
        const renderers = window.__REACT_DEVTOOLS_GLOBAL_HOOK__?.renderers ?? [];
        let registered = '';
        try {
            registry.registerHalogenPage('Calendar', () => Promise.resolve({ default: () => null }));
        } catch (error) {
            registered = String(error);
        }
        document.body.dataset.e2eDocument = 'kept';
        inertia.router.visit('/admin/posts');
        return {
            renderers: renderers.length,
            react:
                renderers[0]?.currentDispatcherRef ===
                react.__CLIENT_INTERNALS_DO_NOT_USE_OR_WARN_USERS_THEY_CANNOT_UPGRADE,
            registered,
        };
    });
    expect(shared.renderers, 'one React DOM renders the panel').toBe(1);
    expect(shared.react, "the host's React is the one the panel renders with").toBe(true);
    expect(shared.registered, "the host's registry is the one where the asset module registered").toContain(
        'registered already',
    );
    await page.waitForURL('/admin/posts');
    await expect(page.getByRole('table')).toBeVisible();
    await expect(
        page.locator('body[data-e2e-document="kept"]'),
        "the host's router makes the panel's visit, with no document swap",
    ).toHaveCount(1);
});
