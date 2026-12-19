// @vitest-environment jsdom
import { isScene, runActions, runCorpus, runElements, runList, type Scene } from '@halogenhq/conformance';
import type { Widget } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { act, render } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, vi } from 'vitest';
import pkg from '../package.json' with { type: 'json' };
import { scenePage, SceneView, type ScenePage } from '../preview/scene';

/*
 * The React renderer's binding of `@halogenhq/conformance`: it mounts each scene of the schema corpus, of the element
 * cases and of the list's and the action's cases with the components that the panel's pages render it with
 * (`preview/scene.tsx`), on a page of the panel without a server.
 */

// The components read the scene's page through `usePage`.
const page: ScenePage = { url: '/admin', props: {} };

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => page,
    // `<WhenVisible>` loads its prop once it scrolls into view, which a page without a server never does.
    WhenVisible: ({ fallback }: { fallback: ReactNode }) => fallback,
    // The document's title is the app's, which a scene renders none of.
    Head: () => null,
    // A deferred prop shows once the page has it, which a scene gives it from the start.
    Deferred: ({ data, children, fallback }: { data: string; children: ReactNode; fallback: ReactNode }) =>
        page.props[data] === undefined ? fallback : children,
}));

beforeEach(() => {
    for (const visit of ['get', 'visit', 'reload', 'replace', 'prefetch'] as const) {
        vi.spyOn(router, visit).mockImplementation(() => {});
    }
});

afterEach(() => {
    vi.restoreAllMocks();
    vi.unstubAllGlobals();
});

async function mount(scene: Scene, container: HTMLElement) {
    Object.assign(page, scenePage(scene));
    // jsdom lays nothing out, so a chart measured through the setup's ResizeObserver would be drawn at no size: without
    // one, Recharts draws at its container's initial size, axis labels included.
    const widgets: Widget[] = isScene(scene, 'widgets')
        ? scene.widgets
        : isScene(scene, 'dashboard')
          ? scene.dashboard.widgets
          : [];
    if (widgets.some((widget) => widget.component === 'ChartWidget')) vi.stubGlobal('ResizeObserver', undefined);
    let unmount = () => {};
    await act(async () => {
        ({ unmount } = render(<SceneView scene={scene} />, { container }));
    });
    return () => act(unmount);
}

runCorpus({ mount, lucide: pkg.dependencies['lucide-react'] });
runElements({ mount });
runList({ mount });
runActions({ mount });
