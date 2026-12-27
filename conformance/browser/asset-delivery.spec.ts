// How the renderer's bundle reaches the browser on the posts list and the post form: every script and the stylesheet
// arrive compressed and `immutable`, the locale's messages included, each the same file in every encoding. Then the
// dashboard, whose next meetup the demo's asset module registers: the entry and each shared module load once, at their
// content hashes, no chunk imports them, and the module's registry is the panel's own, as are the framework and the
// Inertia router that its imports resolve to. It changes nothing on the server.
import type { Page, Response } from '@playwright/test';

import { expect, openDashboard, staff, test } from './support';

test.use({ storageState: staff('admin') });

// The renderers that React DOM registers with React's DevTools hook, which the test installs before the page loads.
declare global {
    interface Window {
        __REACT_DEVTOOLS_GLOBAL_HOOK__?: { renderers: { currentDispatcherRef: unknown }[] };
        e2eDocument?: string;
    }
}

// Collects them from now on.
function bundle(page: Page, renderer: string): Response[] {
    const responses: Response[] = [];
    page.on('response', (response) => {
        if (new URL(response.url()).pathname.startsWith(`/vendor/halogen-${renderer}/`)) responses.push(response);
    });
    return responses;
}

async function expectCompressedAndImmutable(responses: Response[]): Promise<void> {
    for (const response of responses.filter((response) => response.status() === 200)) {
        const path = new URL(response.url()).pathname;
        if (!/\.(js|css)$/.test(path)) continue;
        expect(await response.headerValue('content-encoding'), `${path} arrives compressed`).toMatch(/^(br|gzip)$/);
        expect(await response.headerValue('cache-control'), `${path} is immutable`).toContain('immutable');
    }
}

// The dashboard opens again once its components have loaded, so that only its own document counts.
async function dashboardScripts(page: Page, renderer: string): Promise<URL[]> {
    await openDashboard(page);
    await page.waitForLoadState('networkidle');
    const responses = bundle(page, renderer);
    await page.goto('/admin/forge');
    await page.locator('[data-next-meetup]').waitFor();
    await page.waitForLoadState('networkidle');
    return responses.map((response) => new URL(response.url())).filter((url) => url.pathname.endsWith('.js'));
}

// With the shared modules of the import map.
const entries = (scripts: URL[], renderer: string) =>
    scripts.filter((url) => new RegExp(`^/vendor/halogen-${renderer}/(app|runtime/[\\w-]+)\\.js$`).test(url.pathname));

test("the bundle's delivery", async ({ page, renderer }) => {
    await openDashboard(page);
    const responses = bundle(page, renderer);
    const messages = page.waitForResponse((response) => new URL(response.url()).pathname === '/admin/lang/en.js');

    await page.goto('/admin/forge/posts');
    await expect(page.getByRole('table', { name: 'Posts', exact: true })).toBeVisible();
    await page.waitForLoadState('networkidle');
    responses.push(await messages);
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
});

test("the host's asset module shares the panel's modules and registry", async ({ page, renderer }) => {
    const scripts = await dashboardScripts(page, renderer);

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

    // `@halogenhq/core/registry` resolves to the registry where the asset module registered the next meetup.
    const registered = await page.evaluate(async () => {
        const specifier = '@halogenhq/core/registry';
        const registry = await import(specifier);
        try {
            registry.registerHalogenComponent('NextMeetup', () => Promise.resolve({ default: () => null }));
            return '';
        } catch (error) {
            return String(error);
        }
    });
    expect(registered, "the host's registry is the one where the asset module registered").toContain(
        'Another module already registered NextMeetup',
    );
});

// What the import map gives a host's module of each renderer's framework: its entry in the bundle, and the adapter whose
// router makes the panel's visits.
const FRAMEWORKS: Record<string, { entry: string; adapter: string }> = {
    react: { entry: 'react-jsx-runtime', adapter: '@inertiajs/react' },
    vue: { entry: 'vue', adapter: '@inertiajs/vue3' },
    svelte: { entry: 'svelte-internal-client', adapter: '@inertiajs/svelte' },
};

test("the host's asset module shares the panel's framework and router", async ({ page, renderer }) => {
    const { entry, adapter } = FRAMEWORKS[renderer];
    const scripts = await dashboardScripts(page, renderer);
    expect(
        entries(scripts, renderer).map((url) => url.pathname),
        "the module's imports load the import map's modules",
    ).toContain(`/vendor/halogen-${renderer}/runtime/${entry}.js`);

    await page.evaluate(async (specifier) => {
        const { router } = await import(specifier);
        window.e2eDocument = 'kept';
        router.visit('/admin/forge/posts');
    }, adapter);
    await page.waitForURL('/admin/forge/posts');
    await expect(page.getByRole('table', { name: 'Posts', exact: true })).toBeVisible();
    expect(
        await page.evaluate(() => window.e2eDocument),
        "the host's router makes the panel's visit, with no document swap",
    ).toBe('kept');
});

test("the host's React is the one that the panel renders with", { tag: '@react' }, async ({ page, renderer }) => {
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
    await dashboardScripts(page, renderer);
    const shared = await page.evaluate(async () => {
        const specifier = 'react';
        const react = await import(specifier);
        const renderers = window.__REACT_DEVTOOLS_GLOBAL_HOOK__?.renderers ?? [];
        return {
            renderers: renderers.length,
            react:
                renderers[0]?.currentDispatcherRef ===
                react.__CLIENT_INTERNALS_DO_NOT_USE_OR_WARN_USERS_THEY_CANNOT_UPGRADE,
        };
    });
    expect(shared.renderers, 'one React DOM renders the panel').toBe(1);
    expect(shared.react).toBe(true);
});
