// How the renderer's bundle reaches the browser on the posts list and the post form: every script and the stylesheet
// arrive compressed and `immutable`, the icons included, each the same file in every encoding, and a reload asks the
// server for none of them again. Then the Calendar, the demo's asset module's page: the entry and each shared module
// load once, at their content hashes, no chunk imports them, and the module's registry is the panel's own. On React,
// the module's imports resolve to the panel's own React and Inertia router. It changes nothing on the server.
import type { Page, Response } from '@playwright/test';

import { expect, openDashboard, staff, test } from './support';

test.use({ storageState: staff('admin') });

/** The renderers that React DOM registers with React's DevTools hook, which the test installs before the page loads. */
declare global {
    interface Window {
        __REACT_DEVTOOLS_GLOBAL_HOOK__?: { renderers: { currentDispatcherRef: unknown }[] };
        e2eDocument?: string;
    }
}

/** The responses of the bundle of `renderer`, from now on. */
function bundle(page: Page, renderer: string): Response[] {
    const responses: Response[] = [];
    page.on('response', (response) => {
        if (new URL(response.url()).pathname.startsWith(`/vendor/halogen-${renderer}/`)) responses.push(response);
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

/**
 * Opens the Calendar once the dashboard's components have loaded, so that only the Calendar's document counts, and
 * returns the scripts of the bundle of `renderer` that it loads: the entry, the shared modules of the import map and
 * the chunks.
 */
async function calendarScripts(page: Page, renderer: string): Promise<URL[]> {
    await openDashboard(page);
    await page.waitForLoadState('networkidle');
    const responses = bundle(page, renderer);
    await page.goto('/admin/forge/calendar');
    await page.getByRole('table', { name: /^Posts and meetups in / }).waitFor();
    await page.waitForLoadState('networkidle');
    return responses.map((response) => new URL(response.url())).filter((url) => url.pathname.endsWith('.js'));
}

/** The entry and the shared modules of the import map among `scripts`. */
const entries = (scripts: URL[], renderer: string) =>
    scripts.filter((url) => new RegExp(`^/vendor/halogen-${renderer}/(app|runtime/[\\w-]+)\\.js$`).test(url.pathname));

test("the bundle's delivery", async ({ page, renderer }) => {
    await openDashboard(page);
    const responses = bundle(page, renderer);

    // The search field, the column and filter menus, the sidebar's toggle and the user menu show their icons, each a
    // chunk named by its content hash.
    await page.goto('/admin/forge/posts');
    await expect(page.getByRole('table', { name: 'Posts', exact: true })).toBeVisible();
    await page.waitForLoadState('networkidle');
    const icons = responses
        .map((response) => new URL(response.url()).pathname)
        .filter((path) => path.includes('/icons/'));
    expect(icons, 'the posts list shows icons').toContainEqual(expect.stringMatching(/\/assets\/icons\/search-/));
    for (const icon of icons) expect(icon, 'an icon chunk is named by its hash').toMatch(/\/icons\/.+-[\w-]{8}\.js$/);
    await expectCompressedAndImmutable(responses);

    // A copy that the build compressed holds what the plain file does.
    const files = responses
        .map((response) => response.url())
        .filter((url) => /\.(js|css)$/.test(new URL(url).pathname));
    for (const url of new Set(files)) {
        const [compressed, plain] = await Promise.all(
            ['br', 'identity'].map(async (encoding) => {
                const response = await page.request.get(url, { headers: { 'accept-encoding': encoding } });
                return response.text();
            }),
        );
        expect(compressed === plain, `${url} is the same file in every encoding`).toBe(true);
    }

    // The rich editor and its toolbar's icons.
    responses.length = 0;
    await page.goto('/admin/forge/posts/create');
    await expect(page.getByRole('toolbar', { name: 'Formatting of Content' })).toBeVisible();
    await page.waitForLoadState('networkidle');
    await expectCompressedAndImmutable(responses);

    // A reload takes the whole bundle from the browser's cache, without asking whether it changed.
    await page.goto('/admin/forge/posts');
    await page.waitForLoadState('networkidle');
    responses.length = 0;
    await page.reload();
    await expect(page.getByRole('table', { name: 'Posts', exact: true })).toBeVisible();
    await page.waitForLoadState('networkidle');
    expect(
        responses.filter((response) => response.status() === 304).map((response) => response.url()),
        'a reload revalidates nothing',
    ).toEqual([]);
});

test("the host's asset module shares the panel's modules and registry", async ({ page, renderer }) => {
    const scripts = await calendarScripts(page, renderer);

    // The entry and each module of the import map load once, at their content hashes, and no chunk imports one of
    // them, which would load a second instance of it at the URL without its hash.
    const shared = entries(scripts, renderer);
    expect(
        shared.map((url) => url.pathname).filter((path) => path.endsWith('/app.js')),
        'the page loads app.js once',
    ).toHaveLength(1);
    for (const url of shared) {
        expect(url.searchParams.get('id'), `${url.pathname} loads at its content hash`).toMatch(/^\w+$/);
        expect(
            shared.filter((other) => other.pathname === url.pathname),
            `${url.pathname} loads once`,
        ).toHaveLength(1);
    }
    for (const url of new Set(scripts.map((url) => url.href))) {
        const path = new URL(url).pathname;
        expect(
            await (await page.request.get(url)).text(),
            `${path} imports neither the entry nor a shared module`,
        ).not.toMatch(/["'](?:\.{1,2}\/)+(?:app|runtime\/[\w-]+)\.js["']/);
    }

    // `@halogenhq/core/registry` resolves to the registry where the asset module registered the Calendar.
    const registered = await page.evaluate(async () => {
        const specifier = '@halogenhq/core/registry';
        const registry = await import(specifier);
        try {
            registry.registerHalogenPage('Calendar', () => Promise.resolve({ default: () => null }));
            return '';
        } catch (error) {
            return String(error);
        }
    });
    expect(registered, "the host's registry is the one where the asset module registered").toContain(
        'Another module already registered Calendar',
    );
});

test("the host's asset module shares the panel's React and router", { tag: '@react' }, async ({ page, renderer }) => {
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
    const scripts = await calendarScripts(page, renderer);
    expect(
        entries(scripts, renderer).map((url) => url.pathname),
        "the Calendar's imports load the import map's modules",
    ).toEqual(
        expect.arrayContaining([
            `/vendor/halogen-${renderer}/runtime/react.js`,
            `/vendor/halogen-${renderer}/runtime/inertia-react.js`,
        ]),
    );

    // `react` and `@inertiajs/react` resolve to the panel's own instances: the React that the panel's one React DOM
    // renders with, and the router of its visits.
    const shared = await page.evaluate(async () => {
        const specifiers = ['react', '@inertiajs/react'];
        const [react, inertia] = await Promise.all(specifiers.map((specifier) => import(specifier)));
        const renderers = window.__REACT_DEVTOOLS_GLOBAL_HOOK__?.renderers ?? [];
        window.e2eDocument = 'kept';
        inertia.router.visit('/admin/forge/posts');
        return {
            renderers: renderers.length,
            react:
                renderers[0]?.currentDispatcherRef ===
                react.__CLIENT_INTERNALS_DO_NOT_USE_OR_WARN_USERS_THEY_CANNOT_UPGRADE,
        };
    });
    expect(shared.renderers, 'one React DOM renders the panel').toBe(1);
    expect(shared.react, "the host's React is the one the panel renders with").toBe(true);
    await page.waitForURL('/admin/forge/posts');
    await expect(page.getByRole('table', { name: 'Posts', exact: true })).toBeVisible();
    expect(
        await page.evaluate(() => window.e2eDocument),
        "the host's router makes the panel's visit, with no document swap",
    ).toBe('kept');
});
