import { isScene, type Scene } from '@halogenhq/conformance';
import { scenePage, type ScenePage } from '@halogenhq/conformance/scene';
import { router } from '@inertiajs/react';
import { act, render } from '@testing-library/react';
import { createElement, type ReactNode } from 'react';
import { afterEach, beforeEach, vi } from 'vitest';
import { SceneView } from '../../preview/scene';
import { toaster } from '@/components/toaster';
import { appOptions } from '@/lib/panel-app';

// The components read the scene's page through `usePage`.
const page: ScenePage = { component: 'Halogen/Dashboard', url: '/admin', props: {}, flash: {} };

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => page,
    // `<WhenVisible>` loads its prop once it scrolls into view, which a page without a server never does.
    WhenVisible: ({ fallback }: { fallback: ReactNode }) => fallback,
    // The document's title is the app's, which a scene renders none of.
    Head: () => null,
    // Its next page comes from the server.
    InfiniteScroll: ({ as = 'div', children }: { as?: string; children: ReactNode }) =>
        createElement(as, null, children),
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
});

// The React renderer's binding of `@halogenhq/conformance`: it mounts each scene with the components that the panel's
// pages render it with (`preview/scene.tsx`), in the panel's app, on a page without a server. A
// notification's scene has its own toaster, which the app's would double.
export async function mount(scene: Scene, container: HTMLElement) {
    Object.assign(page, scenePage(scene));
    const view = <SceneView scene={scene} />;
    const shown = isScene(scene, 'notification') ? view : appOptions.withApp(view);
    let unmount = () => {};
    await act(async () => {
        ({ unmount } = render(shown, { container }));
    });
    // React keeps its queue open while an `act` is awaited, and Testing Library its flag only for an async one.
    return () =>
        act(async () => {
            toaster.dismiss();
            unmount();
        });
}
