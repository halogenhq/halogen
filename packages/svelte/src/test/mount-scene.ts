import { isScene, type Scene } from '@halogenhq/conformance';
import { scenePage } from '@halogenhq/conformance/scene';
import { router } from '@inertiajs/svelte';
import { cleanup } from '@testing-library/svelte';
import { tick } from 'svelte';
import { afterEach, beforeEach, vi } from 'vitest';
import SceneView from '../../preview/scene.svelte';
import { sceneView } from '../../preview/scene-view';
import PanelApp from '@/components/panel-app.svelte';
import { toaster } from '@/components/toaster.svelte';
import { page } from '@/test/page.svelte';
import { render } from '@/test/render';

vi.mock('@inertiajs/svelte', async (original) => {
    const { page } = await import('@/test/page.svelte');
    const { default: Deferred } = await import('@/test/deferred.svelte');
    const { default: InfiniteScroll } = await import('@/test/infinite-scroll.svelte');
    const { default: WhenVisible } = await import('@/test/when-visible.svelte');
    return {
        ...(await original<typeof import('@inertiajs/svelte')>()),
        usePage: () => page,
        Deferred,
        InfiniteScroll,
        WhenVisible,
    };
});

beforeEach(() => {
    for (const visit of ['get', 'visit', 'reload', 'replace', 'prefetch'] as const) {
        vi.spyOn(router, visit).mockImplementation(() => {});
    }
});

afterEach(() => void vi.restoreAllMocks());

// The Svelte renderer's binding of `@halogenhq/conformance`: it mounts each scene with the components that the panel's
// pages draw it with (`preview/scene.svelte`), in the panel's app, on a page without a server. A
// notification's scene has its own toaster, which the app's would double.
export async function mount(scene: Scene, container: HTMLElement) {
    const View = await sceneView(scene);
    Object.assign(page, scenePage(scene));
    const drawn = { scene, View };
    if (isScene(scene, 'notification')) render(SceneView, drawn, container);
    else render(PanelApp, { App: SceneView, props: drawn }, container);
    await tick();
    return () => {
        toaster.dismiss();
        cleanup();
    };
}
